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
//! - Scans text, not a Rust AST.

/// Builds the boundary report for `CacheRoot`.
pub fn Fn(CacheRoot: &Path) -> Result<Summary::BoundarySummaryType, String> {
	Common::Boundary::Report_With(CacheRoot, true)
}

use std::path::Path;

use super::Summary;
