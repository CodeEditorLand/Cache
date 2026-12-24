//! # Cache::Test::AssetCache: asset-cache behavior tests
//!
//! ## Contract
//!
//! - `Schema index`: declares `Entry`, `ETag`, `Eviction`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

pub mod Entry;

pub mod ETag;

pub mod Eviction;
