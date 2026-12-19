//! # AssetMemoryMap::Clear: drop every asset
//!
//! ## Contract
//!
//! - `Fn() -> ()`: removes every key present in `AssetMemoryMap::Map::Fn()`.
//! - `MUST` leave the map empty for every entry that existed when the scan ran.
//!
//! ## Limits
//!
//! - `MUST NOT` be assumed atomic against concurrent loads: keys are collected
//!   by a `scan` and removed afterwards, so an entry inserted during the clear
//!   can survive.

use std::ops::ControlFlow;

use crate::AssetMemoryMap::Map;

/// Removes every entry present in the asset cache when the scan runs.
///
/// Keys are collected from the map and then removed, so an entry inserted
/// concurrently during the clear can survive. Subsequent requests reload
/// removed files on first access.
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
