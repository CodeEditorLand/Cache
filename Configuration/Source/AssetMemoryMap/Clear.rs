//! # AssetMemoryMap::Clear: drop every asset
//!
//! ## What this is
//!
//! Empties the process-wide asset map.
//!
//! ## What it refuses
//!
//! - A partial clear: the whole map is cleared, so "clear" means empty rather
//!   than "clear what I know about".

use std::ops::ControlFlow;

use crate::AssetMemoryMap::Map;

/// Clears every entry from the asset cache.
///
/// Called on shutdown or on an explicit flush signal from the
/// embedder. After this call the cache is empty; subsequent requests
/// will reload and memory-map files on first access.
///
/// # Examples
///
/// ```rust,no_run
/// use Cache::AssetMemoryMap::Clear;
///
/// Clear::Fn();
/// ```
pub fn Fn() {
	let Map = Map::Fn();

	let mut Keys:Vec<std::path::PathBuf> = Vec::new();

	let _ = Map.scan::<std::path::PathBuf, ()>(.., |Key, _| {
		Keys.push(Key.clone());

		ControlFlow::Continue(())
	});

	for Key in Keys {
		Map.remove(&Key);
	}
}
