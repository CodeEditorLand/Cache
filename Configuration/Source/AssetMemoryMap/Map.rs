//! # AssetMemoryMap::Map: the process-wide asset map
//!
//! ## What this is
//!
//! The single concurrent `BBTreeMap` from path to mapped asset entry, created
//! once behind a `OnceLock`.
//!
//! ## What it refuses
//!
//! - A second map: there is one process-wide instance, so two callers cannot
//!   hold different views of the same asset.

use std::{path::PathBuf, sync::Arc};

use bbtree::BBTreeMap;

use crate::AssetMemoryMap::Entry;

/// Returns or lazily initialises the process-global asset cache map.
///
/// The map is a concurrent [`BBTreeMap`] keyed by [`PathBuf`] with
/// [`Arc`]<[`Entry::Struct`]> values, created once on first access via
/// [`OnceLock`]. This ensures the map is initialised exactly once,
/// even under concurrent access.
///
/// # Returns
///
/// A reference to the static [`BBTreeMap`] instance.
///
/// # Examples
///
/// ```rust,no_run
/// use std::path::PathBuf;
///
/// use Cache::AssetMemoryMap::Map;
///
/// let map = Map::Fn();
/// let entry = map.read(&PathBuf::from("key"), |_, Value| Value.clone());
/// assert!(entry.is_none());
/// ```
pub fn Fn() -> &'static BBTreeMap<PathBuf, Arc<Entry::Struct>> {
	use std::sync::OnceLock;

	static Cache:OnceLock<BBTreeMap<PathBuf, Arc<Entry::Struct>>> =
		OnceLock::new();

	Cache.get_or_init(BBTreeMap::new)
}
