//! # AssetMemoryMap::Map: the process-wide asset map
//!
//! ## Contract
//!
//! - `Fn() -> &'static RwLock<BBTreeMap<PathBuf, Arc<Entry::Struct>>>`: returns
//!   the single process-wide map behind a read/write lock, created on first
//!   access (an unsync ordered map, so `PathBuf` keys are allowed).
//! - `MUST` initialise exactly once even under concurrent first calls
//!   (mechanism: `OnceLock::get_or_init`).
//! - `Insert(Path: &Path, Entry: Arc<Entry::Struct>) ->
//!   Option<Arc<Entry::Struct>>`: inserts `Entry` under `Path`, then evicts
//!   least-recently-used entries while total mapped bytes (main mapping plus
//!   brotli sibling) exceed `LAND_ASSET_CACHE_MAX_BYTES` (default 256 MiB),
//!   never evicting `Path`, and returns the entry it replaced.
//! - `MUST` run insertion and eviction under one write lock so the map owns the
//!   byte budget rather than trusting every caller to evict afterwards.
//!
//! ## Limits
//!
//! - Eviction runs only from `Insert`; `Clear` and `Invalidate` still remove
//!   entries explicitly. A caller that takes the lock and mutates the map
//!   directly opts out of the budget.
//! - Eviction is least-recently-used by tick across the whole map; the byte
//!   budget counts both the main mapping and any brotli sibling mapping.

use std::{
	path::{Path, PathBuf},
	sync::{Arc, OnceLock, RwLock},
};

use bbtree::unsync::BBTreeMap;

use crate::AssetMemoryMap::Entry;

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

/// Bytes one entry holds in the cache: the main mapping plus any brotli
/// sibling mapping.
fn EntryBytes(Entry:&Entry::Struct) -> usize {

	Entry.Length + Entry.BrotliLength().unwrap_or(0)
}

/// Evict least-recently-used entries until total mapped bytes fit `Budget`,
/// never evicting `Keep`. Caller holds the map's write lock.
fn EvictOverBudget(
	Map:&mut BBTreeMap<PathBuf, Arc<Entry::Struct>>,

	Keep:&Path,
) {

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

/// Returns or lazily initialises the process-global asset cache map.
///
/// The map is an ordered [`BBTreeMap`] keyed by [`PathBuf`] with
/// [`Arc`]<[`Entry::Struct`]> values, created once on first access via
/// [`std::sync::OnceLock`] and guarded by a [`RwLock`].
///
/// # Returns
///
/// A reference to the static map lock.
///
/// # Examples
///
/// ```rust,no_run
/// use std::path::PathBuf;
///
/// use Cache::AssetMemoryMap::Map;
///
/// let map = Map::Fn();
/// let entry = map.read().unwrap().get(&PathBuf::from("key")).cloned();
/// assert!(entry.is_none());
/// ```
pub fn Fn() -> &'static RwLock<BBTreeMap<PathBuf, Arc<Entry::Struct>>> {

	static Cache:OnceLock<RwLock<BBTreeMap<PathBuf, Arc<Entry::Struct>>>> =
		OnceLock::new();

	Cache.get_or_init(|| RwLock::new(BBTreeMap::new()))
}

/// Inserts `Entry` under `Path` and enforces the mapped-byte budget.
///
/// The insert and the least-recently-used eviction run under the same write
/// lock, so `Path` itself is never evicted by its own insertion. Returns the
/// entry that previously occupied `Path`, if any.
///
/// # Parameters
///
/// * `Path` - the cache key to insert under.
/// * `Entry` - the mapped asset entry to store.
///
/// # Returns
///
/// `Some(Arc<Entry::Struct>)` when `Path` already held an entry, `None`
/// otherwise.
pub fn Insert(
	Path:&Path,

	Entry:Arc<Entry::Struct>,
) -> Option<Arc<Entry::Struct>> {

	let Ok(mut Map) = Fn().write() else {
		return None;
	};

	let Previous = Map.insert(Path.to_path_buf(), Entry);

	EvictOverBudget(&mut Map, Path);

	Previous
}
