//! # AssetMemoryMap::Map::Budget: the mapped-byte budget
//!
//! ## Contract
//!
//! - `Fn() -> usize`: `LAND_ASSET_CACHE_MAX_BYTES` when it parses to a positive
//!   number, else `DefaultBudget::Const`.
//!
//! ## Limits
//!
//! - Reads the environment on every call.

/// The mapped-byte budget: `LAND_ASSET_CACHE_MAX_BYTES` when it parses to a
/// positive number, else `DefaultBudget::Const`.
pub(super) fn Fn() -> usize {

	Hosted::Environment::Typed::ReadLandAssetCacheMaximumBytes()
		.and_then(|Value| usize::try_from(Value).ok())
		.filter(|Value| *Value > 0)
		.unwrap_or(DefaultBudget::Const)
}

use super::DefaultBudget;
