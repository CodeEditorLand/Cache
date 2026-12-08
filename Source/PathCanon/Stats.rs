//! # PathCanon::Stats: the canonicalisation cache snapshot
//!
//! ## What this is
//!
//! Returns the current occupancy of the path cache as a `CacheStats`.
//!
//! ## What it refuses
//!
//! - A fabricated count: the snapshot is read from the cache itself, so it
//!   reports what is held rather than what was inserted.

use crate::PathCanon::{Cache::Static, CacheStats};

/// Captures a diagnostic snapshot of the canonical-path cache.
///
/// Iterates the process-wide cache to collect the current entry count
/// and weighted-size estimate.
///
/// # Returns
///
/// A [`CacheStats::Struct`] containing:
/// - `Entries` — number of entries currently held in the cache.
/// - `WeightedSize` — total weighted size (byte-estimate) of cached entries.
pub fn Fn() -> CacheStats::Struct {
	CacheStats::Struct {
		Entries:Static.entry_count() as usize,

		WeightedSize:Static.weighted_size() as usize,
	}
}
