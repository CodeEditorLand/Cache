//! # AssetMemoryMap::Map::DefaultBudget: default mapped-byte budget
//!
//! ## Contract
//!
//! - `Const: usize = 256 * 1024 * 1024`: default mapped-byte budget when
//!   `LAND_ASSET_CACHE_MAX_BYTES` is unset.
//!
//! ## Limits
//!
//! - A constant only.

/// Default mapped-byte budget when `LAND_ASSET_CACHE_MAX_BYTES` is unset.
pub(super) const Const: usize = 256 * 1024 * 1024;
