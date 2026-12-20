//! # AssetMemoryMap::Map: the process-wide asset map
//!
//! ## Contract
//!
//! - `Fn() -> &'static RwLock<BBTreeMap<PathBuf, Arc<Entry::Struct>>>`: returns
//!   the single process-wide map behind a read/write lock, created on first
//!   access (an unsync ordered map, so `PathBuf` keys are allowed).
//! - `MUST` initialise exactly once even under concurrent first calls
//!   (mechanism: `OnceLock::get_or_init`).
//!
//! ## Limits
//!
//! - The map never evicts entries itself; `LoadOrInsert` evicts
//!   least-recently-used entries over `LAND_ASSET_CACHE_MAX_BYTES`, and `Clear`
//!   or `Invalidate` removes them explicitly.

use std::{
	path::PathBuf,
	sync::{Arc, OnceLock, RwLock},
};

use bbtree::unsync::BBTreeMap;

use crate::AssetMemoryMap::Entry;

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
