//! # PathCanon::Stat: the canonicalisation cache snapshot
//!
//! ## Contract
//!
//! - `Fn() -> CacheStat::Struct`: settles pending maintenance with
//!   `run_pending_tasks()`, then reads `entry_count()` and `weighted_size()`
//!   from `PathCanon::Cache::Static`.
//! - `MUST` report the cache's own counters, not values tracked beside it.
//!
//! ## Limits
//!
//! - `run_pending_tasks()` runs synchronously before the read, so a snapshot
//!   may briefly block the cache while pending maintenance settles.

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

	Static.run_pending_tasks();

	CacheStat::Struct {
		Entries:Static.entry_count() as usize,

		WeightedSize:Static.weighted_size() as usize,
	}
}
