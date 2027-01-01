//! # AssetMemoryMap::Map: the process-wide asset map
//!
//! ## Contract
//!
//! - `Fn() -> &'static RwLock<BBTreeMap<PathBuf,
//!   Arc<Entry::AssetMemoryMapEntryRow>>>`: returns the single process-wide map
//!   behind a read/write lock, created on first access (an unsync ordered map,
//!   so `PathBuf` keys are allowed).
//! - `MUST` initialise exactly once even under concurrent first calls
//!   (mechanism: `OnceLock::get_or_init`).
//! - `Insert::Fn(Path: &Path, Entry: Arc<Entry::AssetMemoryMapEntryRow>) ->
//!   Option<Arc<Entry::AssetMemoryMapEntryRow>>`: inserts `Entry` under `Path`,
//!   then evicts least-recently-used entries while total mapped bytes (main
//!   mapping plus brotli sibling) exceed `LAND_ASSET_CACHE_MAX_BYTES` (default
//!   256 MiB, `DefaultBudget::Const`), never evicting `Path`, and returns the
//!   entry it replaced.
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

/// Returns or lazily initialises the process-global asset cache map.
///
/// The map is an ordered [`BBTreeMap`] keyed by [`PathBuf`] with
/// [`Arc`]<[`Entry::AssetMemoryMapEntryRow`]> values, created once on first
/// access via [`std::sync::OnceLock`] and guarded by a [`RwLock`].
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
pub fn Fn()
-> &'static RwLock<BBTreeMap<PathBuf, Arc<Entry::AssetMemoryMapEntryRow>>> {
	static Cache: OnceLock<
		RwLock<BBTreeMap<PathBuf, Arc<Entry::AssetMemoryMapEntryRow>>>,
	> = OnceLock::new();

	Cache.get_or_init(|| RwLock::new(BBTreeMap::new()))
}

pub mod Budget;

pub mod DefaultBudget;

pub mod EntryBytes;

pub mod EvictOverBudget;

pub mod Insert;

use std::{
	path::{Path, PathBuf},
	sync::{Arc, OnceLock, RwLock},
};

use bbtree::unsync::BBTreeMap;

use crate::AssetMemoryMap::Entry;
