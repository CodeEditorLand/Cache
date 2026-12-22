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
//!   under the write lock and removed afterwards.

use crate::AssetMemoryMap::Map;

/// Removes every entry present in the asset cache.
///
/// Subsequent requests reload removed files on first access.
///
/// # Examples
///
/// ```rust,no_run
/// use Cache::AssetMemoryMap::Clear;
///
/// Clear::Fn();
/// ```
pub fn Fn() {

	let Ok(mut Map) = Map::Fn().write() else {
		return;
	};

	let Keys:Vec<std::path::PathBuf> = Map.keys().cloned().collect();

	for Key in Keys {
		let _ = Map.remove(&Key);
	}
}
