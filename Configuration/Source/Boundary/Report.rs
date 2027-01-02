//! # Cache::Boundary::Report: the product-plane boundary report
//!
//! ## Contract
//!
//! - `Fn(CacheRoot) -> Result<Summary::BoundarySummaryType, String>`: delegates
//!   to `Common::Boundary::Report_With(CacheRoot, true)` (silent-null scan
//!   enabled).
//!
//! ## Limits
//!
//! - `Scan_Text` and `Deps_Of` scan text; `Facades_Of` parses Rust with `syn`.

/// Builds the boundary report for `CacheRoot`.
pub fn Fn(CacheRoot: &Path) -> Result<Summary::BoundarySummaryType, String> {
	Common::Boundary::Report_With(CacheRoot, true)
}

use std::path::Path;

use super::Summary;
