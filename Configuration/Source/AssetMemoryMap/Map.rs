//! # AssetMemoryMap::Map: the process-wide asset map
//!
//! ## Contract
//!
//! - `Fn() -> &'static BBTreeMap<PathBuf, Arc<Entry::Struct>>`: returns the
//!   single concurrent map, created on first access.
//! - `MUST` initialise exactly once even under concurrent first calls
//!   (mechanism: `OnceLock::get_or_init`).
//!
//! ## Limits
//!
//! - Process lifetime: the map never evicts entries itself; `Clear` or
//!   `Invalidate` removes them.

use std::{path::PathBuf, sync::Arc};

use bbtree::BBTreeMap;

use crate::AssetMemoryMap::Entry;

/// Returns or lazily initialises the process-global asset cache map.
///
/// The map is a concurrent [`BBTreeMap`] keyed by [`PathBuf`] with
/// [`Arc`]<[`Entry::Struct`]> values, created once on first access via
/// [`std::sync::OnceLock`]. This ensures the map is initialised exactly
/// once, even under concurrent access.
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
