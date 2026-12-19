//! # AssetMemoryMap::LoadOrInsert: fetch an asset, mapping it on a miss
//!
//! ## Contract
//!
//! - `Fn(Path: &Path) -> std::io::Result<Arc<Entry::Struct>>`: returns the
//!   cached entry for `<Path>`, or opens, maps and inserts it on a miss.
//! - `MUST` return the same `Arc` for repeated calls on one cached path.
//! - Refuses `<Path>` when the file cannot be opened, its metadata read or it
//!   cannot be mapped (mechanism: `std::io::Result`).
//!
//! ## Limits
//!
//! - A missing `<Path>.br` sibling is ignored (`None`), never an error.
//! - Concurrent misses may map the file twice; the last insert wins and both
//!   callers receive a valid entry.
//! - `MUST NOT` guard against the file being truncated under the mapping: the
//!   caller agrees the file is read-only for the mapping lifetime.

use std::{
	path::{Path, PathBuf},
	sync::Arc,
};

use memmap2::Mmap;

use crate::AssetMemoryMap::{Entry, MIMEFromExtension, Map};

/// Loads the file at `Path` into the asset cache, or returns the
/// existing cached entry.
///
/// On a cache miss, opens the file, memory-maps it, computes metadata
/// (MIME type, ETag, content length), and attempts to locate an
/// optional brotli-precompressed sibling (`<path>.br`). The resulting
/// [`Entry::Struct`] is inserted into the process-wide map and returned
/// as an [`Arc`].
///
/// # Parameters
///
/// * `Path` — the file path to load into the cache.
///
/// # Returns
///
/// `Ok(Arc<Entry::Struct>)` — the cached entry, either existing or
/// freshly loaded.
///
/// # Errors
///
/// Returns `Err` if the file cannot be opened, its metadata cannot be read
/// or it cannot be memory-mapped; missing brotli siblings are silently
/// ignored (best-effort optimisation).
///
/// # Safety
///
/// Although this function is safe to call, it maps the file with
/// `memmap2::Mmap::map` and relies on the file not being truncated
/// underneath the mapping for its lifetime. The bundle directory is
/// read-only at runtime; mutations happen at build time and require a
/// binary restart.
///
/// # Examples
///
/// ```rust,no_run
/// use std::path::Path;
///
/// use Cache::AssetMemoryMap::LoadOrInsert;
///
/// let entry = LoadOrInsert::Fn(Path::new("/path/to/asset.js")).unwrap();
/// ```
pub fn Fn(Path:&Path) -> std::io::Result<Arc<Entry::Struct>> {
	match Map::Fn().read(Path, |_, Existing| Existing.clone()) {
		Some(Existing) => {
			return Ok(Existing);
		},

		None => {},
	}

	let File = std::fs::File::open(Path)?;

	let Metadata = File.metadata()?;

	let Length = Metadata.len() as usize;

	let ModifiedMs = Metadata
		.modified()
		.ok()
		.and_then(|Time| Time.duration_since(std::time::UNIX_EPOCH).ok())
		.map(|Duration| Duration.as_millis() as u64)
		.unwrap_or(0);

	let ETag = format!("W/\"{:x}-{:x}\"", ModifiedMs, Length);

	// SAFETY: caller agrees the file is not truncated underneath us
	// for the lifetime of the MemoryMap. The bundle directory is
	// read-only at runtime; mutations happen at build time and require
	// a binary restart.
	let Mapping = unsafe { Mmap::map(&File)? };

	let BrotliPath = {
		let mut B = Path.as_os_str().to_owned();

		B.push(".br");

		PathBuf::from(B)
	};

	let Brotli = std::fs::File::open(&BrotliPath)
		.ok()
		.and_then(|F| unsafe { Mmap::map(&F).ok() });

	let Mime = MIMEFromExtension::Fn(Path);

	let MarkerEntry =
		Arc::new(Entry::Struct { Brotli, ETag, Length, Mapping, Mime });

	log::debug!(
		target:"asset-cache",

		"mmap insert path={} bytes={} brotli={}",

		Path.display(),

		Length,

		MarkerEntry.Brotli.is_some()
	);

	let _ = Map::Fn().insert(Path.to_path_buf(), MarkerEntry.clone());

	Ok(MarkerEntry)
}
