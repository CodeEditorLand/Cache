//! # AssetMemoryMap::LoadOrInsert: fetch an asset, mapping it on a miss
//!
//! ## Contract
//!
//! - `Fn(Path: &Path) -> std::io::Result<Arc<Entry::Struct>>`: returns the
//!   cached entry for `<Path>` (touching its use tick), or opens, maps and
//!   inserts it on a miss, then evicts least-recently-used entries while the
//!   cache's total mapped bytes (main mapping plus brotli sibling) exceed
//!   `LAND_ASSET_CACHE_MAX_BYTES` (default 256 MiB), never evicting the entry
//!   just inserted.
//! - `MUST` return the same `Arc` for repeated calls on one cached path.
//! - Refuses `<Path>` when the file cannot be opened, its metadata read or it
//!   cannot be mapped (mechanism: `std::io::Result`).
//!
//! ## Limits
//!
//! - A missing `<Path>.br` sibling is ignored (`None`), never an error.
//! - Concurrent misses may map the file twice; the last insert wins and both
//!   callers receive a valid entry.
//! - Eviction is least-recently-used by tick across the whole map and runs
//!   under the map's write lock after an insert. The byte budget counts both
//!   the main mapping and any brotli sibling mapping.
//! - `MUST NOT` guard against the file being truncated under the mapping: the
//!   caller agrees the file is read-only for the mapping lifetime.

use std::{
	path::{Path, PathBuf},
	sync::Arc,
};

use memmap2::Mmap;

use crate::AssetMemoryMap::{Entry, MIMEFromExtension, Map};

/// Default mapped-byte budget when `LAND_ASSET_CACHE_MAX_BYTES` is unset.
const DefaultBudget:usize = 256 * 1024 * 1024;

/// The mapped-byte budget: `LAND_ASSET_CACHE_MAX_BYTES` when it parses to a
/// positive number, else `DefaultBudget`.
fn Budget() -> usize {
	std::env::var("LAND_ASSET_CACHE_MAX_BYTES")
		.ok()
		.and_then(|Value| Value.parse::<usize>().ok())
		.filter(|Value| *Value > 0)
		.unwrap_or(DefaultBudget)
}

/// Next monotonic use tick.
fn Tick() -> u64 {
	static Counter:std::sync::atomic::AtomicU64 =
		std::sync::atomic::AtomicU64::new(1);

	Counter.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
}

/// Bytes one entry holds in the cache: the main mapping plus any brotli
/// sibling mapping.
fn EntryBytes(Entry:&Entry::Struct) -> usize {
	Entry.Length + Entry.BrotliLength().unwrap_or(0)
}

/// Evict least-recently-used entries until total mapped bytes fit `Budget`,
/// never evicting `Keep`.
fn EvictOverBudget(Keep:&Path) {
	let Ok(mut Map) = Map::Fn().write() else {
		return;
	};

	let Budget = Budget();

	let mut Total:usize = Map.values().map(|Entry| EntryBytes(Entry)).sum();

	if Total <= Budget {
		return;
	}

	let mut Order:Vec<(u64, PathBuf, usize)> = Map
		.iter()
		.filter(|(Key, _)| Key.as_path() != Keep)
		.map(|(Key, Entry)| {
			(Entry.LastUsedTick(), Key.clone(), EntryBytes(Entry))
		})
		.collect();

	Order.sort_by_key(|(Tick, ..)| *Tick);

	for (_, Key, Bytes) in Order {
		if Total <= Budget {
			break;
		}

		if Map.remove(&Key).is_some() {
			Total = Total.saturating_sub(Bytes);
		}
	}
}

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
	if let Some(Existing) =
		Map::Fn().read().ok().and_then(|Map| Map.get(Path).cloned())
	{
		Existing.Touch(Tick());

		return Ok(Existing);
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

	let MarkerEntry = Arc::new(Entry::Struct {
		Brotli,
		ETag,
		LastUsed:std::sync::atomic::AtomicU64::new(Tick()),
		Length,
		Mapping,
		Mime,
	});

	log::debug!(
		target:"asset-cache",

		"mmap insert path={} bytes={} brotli={}",

		Path.display(),

		Length,

		MarkerEntry.Brotli.is_some()
	);

	if let Ok(mut Map) = Map::Fn().write() {
		let _ = Map.insert(Path.to_path_buf(), MarkerEntry.clone());
	}

	EvictOverBudget(Path);

	Ok(MarkerEntry)
}
