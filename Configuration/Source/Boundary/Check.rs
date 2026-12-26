//! # Cache::Boundary::Check: the hard boundary gate
//!
//! ## Contract
//!
//! - `Fn(CacheRoot) -> Result<String, String>`: delegates to
//!   `Common::Boundary::Check_Named(CacheRoot, "cache", true)`; returns the
//!   exact counts when green and refuses as `cache_boundary refused: <detail>`.
//!
//! ## Limits
//!
//! - Runs the silent-null scan; text-only.

/// Hard boundary gate: returns the exact counts when green, refuses otherwise.
pub fn Fn(CacheRoot:&Path) -> Result<String, String> {

	Common::Boundary::Check_Named(CacheRoot, "cache", true)
}

use std::path::Path;
