//! # Cache::Test::AssetCache::Entry: asset-cache entry tests
//!
//! ## Contract
//!
//! - `Schema index`: declares `AssetCacheBorrowsFileAndBrotliSlices`,
//!   `AssetCacheClearDropsEveryEntry`,
//!   `AssetCacheMapsAFileAndReusesTheEntry`,
//!   `AssetCacheRefusesMissingFilesAndMapsEmptyOnes`,
//!   `AssetCacheStatCountsEntriesAndBrotliBytes`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

pub mod AssetCacheBorrowsFileAndBrotliSlices;

pub mod AssetCacheClearDropsEveryEntry;

pub mod AssetCacheMapsAFileAndReusesTheEntry;

pub mod AssetCacheRefusesMissingFilesAndMapsEmptyOnes;

pub mod AssetCacheStatCountsEntriesAndBrotliBytes;
