//! # AssetMemoryMap::Map: the process-wide asset map
//!
//! ## What this is
//!
//! The single `DashMap` from path to mapped asset entry, created once behind a
//! `Lazy` static.
//!
//! ## What it refuses
//!
//! - A second map: there is one process-wide instance, so two callers cannot
//!   hold different views of the same asset.

use std::{path::PathBuf, sync::Arc};

use dashmap::DashMap;

use crate::AssetMemoryMap::Entry;

/// Returns or lazily initialises the process-global asset cache map.
///
/// The map is a [`DashMap`] keyed by [`PathBuf`] with
/// [`Arc`]<[`Entry::Struct`]> values, created once on first access via
/// [`OnceLock`]. This ensures the map is initialised exactly once,
/// even under concurrent access.
///
/// # Returns
///
/// A reference to the static [`DashMap`] instance.
///
/// # Examples
///
/// ```rust,no_run
/// use std::path::PathBuf;
///
/// use Cache::AssetMemoryMap::Map;
///
/// let map = Map::Fn();
/// let entry = map.get(&PathBuf::from("key"));
/// assert!(entry.is_none());
/// ```
pub fn Fn() -> &'static DashMap<PathBuf, Arc<Entry::Struct>> {
	use std::sync::OnceLock;

	static MAP:OnceLock<DashMap<PathBuf, Arc<Entry::Struct>>> = OnceLock::new();

	MAP.get_or_init(DashMap::new)
}
