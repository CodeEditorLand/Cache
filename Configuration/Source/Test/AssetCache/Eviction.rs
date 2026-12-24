//! # Cache::Test::AssetCache::Eviction: asset-cache budget and eviction tests
//!
//! ## Contract
//!
//! - `Schema index`: declares `AssetCacheEvictionCountsBrotliBytes`,
//!   `AssetCacheEvictsTheLeastRecentlyUsedEntry`,
//!   `AssetCacheIgnoresInvalidOrZeroBudget`,
//!   `AssetCacheKeepsAnEntryThatAloneExceedsTheBudget`,
//!   `AssetCacheMapInsertOwnsBudgetEviction`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

pub mod AssetCacheEvictionCountsBrotliBytes;

pub mod AssetCacheEvictsTheLeastRecentlyUsedEntry;

pub mod AssetCacheIgnoresInvalidOrZeroBudget;

pub mod AssetCacheKeepsAnEntryThatAloneExceedsTheBudget;

pub mod AssetCacheMapInsertOwnsBudgetEviction;
