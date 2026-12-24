//! # Cache::Test::AssetCache::ETag: asset-cache ETag tests
//!
//! ## Contract
//!
//! - `Schema index`: declares `AssetCacheETagIsAWeakMtimeSizeDigest`,
//!   `AssetCacheWeakETagComparesIgnoringTheWeakPrefix`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

pub mod AssetCacheETagIsAWeakMtimeSizeDigest;

pub mod AssetCacheWeakETagComparesIgnoringTheWeakPrefix;
