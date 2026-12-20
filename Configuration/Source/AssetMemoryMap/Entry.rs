//! # AssetMemoryMap::Entry: one mapped asset
//!
//! ## Contract
//!
//! - `AsSlice(&self) -> &[u8]`: borrows the whole mapping.
//! - `AsBrotliSlice(&self) -> Option<&[u8]>`: borrows the brotli sibling when
//!   present.
//! - `BrotliLength(&self) -> Option<usize>`: byte length of the brotli sibling.
//! - `Touch(<Tick>)` / `LastUsedTick() -> u64`: record and read the monotonic
//!   use tick the eviction policy orders by.
//! - `WeakETag(ModifiedMs: u64, Length: usize) -> String`: derives the weak
//!   validator `W/"<mtime-ms-hex>-<size-hex>"` from file metadata.
//! - `MatchesWeakETag(&self, Candidate: &str) -> bool`: RFC 9110 weak
//!   comparison, ignoring an optional `W/` prefix on either side.
//! - `MUST` keep the metadata (`Mime`, `Length`, `ETag`) computed once at load
//!   time.
//!
//! ## Limits
//!
//! - `MUST NOT` copy the file: the slices borrow the `Mmap`, so the caller MUST
//!   keep the `Arc<Entry::Struct>` alive while any slice is used.
//! - `ETag` is a weak validator from mtime and size at map time; freshness
//!   beyond that is not guaranteed and `MatchesWeakETag` never upgrades it to a
//!   strong comparison.

use memmap2::Mmap;

/// Single memory-mapped asset cache entry.
///
/// Holds the file-backed [`Mmap`](memmap2::Mmap) plus metadata
/// (MIME type, content length, optional brotli sibling, ETag) computed
/// once at load time. The caller must keep this [`Struct`] alive (directly
/// or through its `Arc`) for the lifetime of any borrowed slice.
///
/// # Fields
///
/// * `Mapping` — the memory-mapped file contents.
/// * `Mime` — cached MIME type derived from the file extension.
/// * `Length` — file size at memory-map time.
/// * `Brotli` — optional pre-compressed brotli sibling mapping.
/// * `ETag` — weak validator from file mtime + size.
pub struct Struct {

	/// The `Mmap` mapping itself. Keep the entry alive as long as any
	/// borrowed slice is used.
	pub Mapping:Mmap,

	/// Cached MIME type from the file extension. Avoids recomputing the
	/// lookup on the hot path.
	pub Mime:&'static str,

	/// File size at map time. Used for `Content-Length`.
	pub Length:usize,

	/// Optional pre-brotli-compressed sibling (path with `.br`
	/// suffix). `None` if no sibling existed at load time.
	pub Brotli:Option<Mmap>,

	/// Weak validator derived from file mtime + size at map time
	/// (`W/"<mtime-ms-hex>-<size-hex>"`). Usable directly as an `ETag`
	/// response header value for `If-None-Match` revalidation.
	pub ETag:String,

	/// Monotonic use tick for eviction ordering; bumped on every cache hit.
	pub LastUsed:std::sync::atomic::AtomicU64,
}

impl Struct {

	/// Derives the weak `ETag` for a file of `Length` bytes last modified at
	/// `ModifiedMs` milliseconds since the Unix epoch.
	pub fn WeakETag(ModifiedMs:u64, Length:usize) -> String {
		format!("W/\"{:x}-{:x}\"", ModifiedMs, Length)
	}

	/// Compares `Candidate` against this entry's weak `ETag` using RFC 9110
	/// weak comparison: an optional `W/` prefix on either side is ignored and
	/// the quoted opaque tags must match byte-for-byte.
	pub fn MatchesWeakETag(&self, Candidate:&str) -> bool {
		fn Opaque(Tag:&str) -> &str { Tag.strip_prefix("W/").unwrap_or(Tag) }

		Opaque(&self.ETag) == Opaque(Candidate)
	}

	/// Borrows the entire mapping as a byte slice. The caller must keep this
	/// [`Struct`] alive (directly or through its `Arc`) for the lifetime of
	/// any borrowed slice.
	pub fn AsSlice(&self) -> &[u8] { &self.Mapping[..] }

	/// Borrows the brotli-precompressed sibling mapping, if present.
	pub fn AsBrotliSlice(&self) -> Option<&[u8]> {
		self.Brotli.as_ref().map(|M| &M[..])
	}

	/// Returns the byte length of the brotli-precompressed sibling, if any.
	///
	/// Useful for setting the `Content-Length` header when serving the
	/// precompressed payload.
	pub fn BrotliLength(&self) -> Option<usize> {
		self.Brotli.as_ref().map(|M| M.len())
	}

	/// Record a use at `Tick` for eviction ordering.
	pub fn Touch(&self, Tick:u64) {
		self.LastUsed.store(Tick, std::sync::atomic::Ordering::Relaxed);
	}

	/// Return the last use tick recorded by `Touch`.
	pub fn LastUsedTick(&self) -> u64 {
		self.LastUsed.load(std::sync::atomic::Ordering::Relaxed)
	}
}
