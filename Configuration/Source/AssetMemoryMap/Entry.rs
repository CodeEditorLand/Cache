//! # AssetMemoryMap::Entry: one mapped asset
//!
//! ## Contract
//!
//! - `AsSlice::Fn(&self) -> &[u8]`: borrows the whole mapping.
//! - `AsBrotliSlice::Fn(&self) -> Option<&[u8]>`: borrows the brotli sibling
//!   when present.
//! - `BrotliLength::Fn(&self) -> Option<usize>`: byte length of the brotli
//!   sibling.
//! - `Touch::Fn(<Tick>)` / `LastUsedTick::Fn() -> u64`: record and read the
//!   monotonic use tick the eviction policy orders by.
//! - `WeakETag::Fn(ModifiedMs: u64, Length: usize) -> String`: derives the weak
//!   validator `W/"<mtime-ms-hex>-<size-hex>"` from file metadata.
//! - `MatchesWeakETag::Fn(&self, Candidate: &str) -> bool`: RFC 9110 weak
//!   comparison, ignoring an optional `W/` prefix on either side.
//! - `MUST` keep the metadata (`MIME`, `Length`, `ETag`) computed once at load
//!   time.
//! - Classification: operational cache resource (owns `Mmap` and `AtomicU64`),
//!   not a Container row; the Container measurement rows for cache occupancy
//!   are `AssetMemoryMap::CacheStat::AssetCacheStat`.
//!
//! ## Limits
//!
//! - `MUST NOT` copy the file: the slices borrow the `Mmap`, so the caller MUST
//!   keep the `Arc<Entry::AssetMemoryMapEntryRow>` alive while any slice is
//!   used.
//! - `ETag` is a weak validator from mtime and size at map time; freshness
//!   beyond that is not guaranteed and `MatchesWeakETag` never upgrades it to a
//!   strong comparison.

/// Single memory-mapped asset cache entry.
///
/// Holds the file-backed [`Mmap`](memmap2::Mmap) plus metadata
/// (MIME type, content length, optional brotli sibling, ETag) computed
/// once at load time. The caller must keep this [`AssetMemoryMapEntryRow`]
/// alive (directly or through its `Arc`) for the lifetime of any borrowed
/// slice.
///
/// # Fields
///
/// * `Mapping` - the memory-mapped file contents.
/// * `MIME` - cached MIME type derived from the file extension.
/// * `Length` - file size at memory-map time.
/// * `Brotli` - optional pre-compressed brotli sibling mapping.
/// * `ETag` - weak validator from file mtime + size.
pub struct AssetMemoryMapEntryRow {
	/// The `Mmap` mapping itself. Keep the entry alive as long as any
	/// borrowed slice is used.
	pub Mapping: Mmap,

	/// Cached MIME type from the file extension. Avoids recomputing the
	/// lookup on the hot path.
	pub MIME: &'static str,

	/// File size at map time. Used for `Content-Length`.
	pub Length: usize,

	/// Optional pre-brotli-compressed sibling (path with `.br`
	/// suffix). `None` if no sibling existed at load time.
	pub Brotli: Option<Mmap>,

	/// Weak validator derived from file mtime + size at map time
	/// (`W/"<mtime-ms-hex>-<size-hex>"`). Usable directly as an `ETag`
	/// response header value for `If-None-Match` revalidation.
	pub ETag: String,

	/// Monotonic use tick for eviction ordering; bumped on every cache hit.
	pub LastUsed: std::sync::atomic::AtomicU64,
}

pub mod AsBrotliSlice;

pub mod AsSlice;

pub mod BrotliLength;

pub mod LastUsedTick;

pub mod MatchesWeakETag;

pub mod Touch;

pub mod WeakETag;

use memmap2::Mmap;
