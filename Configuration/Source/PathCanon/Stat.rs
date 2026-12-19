//! # PathCanon::Stat: the canonicalisation cache snapshot
//!
//! ## Contract
//!
//! - `Fn() -> CacheStat::Struct`: reads `entry_count()` and `weighted_size()`
//!   from `PathCanon::Cache::Static`.
//! - `MUST` report the cache's own counters, not values tracked beside it.
//!
//! ## Limits
//!
//! - Moka counters lag pending maintenance; call `run_pending_tasks()` before
//!   reading when an exact count is needed.

use crate::PathCanon::{Cache::Static, CacheStat};

/// Captures a diagnostic snapshot of the canonical-path cache.
///
/// Reads the cache's own entry count and weighted-size estimate.
///
/// # Returns
///
/// A [`CacheStat::Struct`] containing:
/// - `Entries` — number of entries currently held in the cache.
/// - `WeightedSize` — total weighted size (byte-estimate) of cached entries.
pub fn Fn() -> CacheStat::Struct {
	CacheStat::Struct {
		Entries:Static.entry_count() as usize,

		WeightedSize:Static.weighted_size() as usize,
	}
}
