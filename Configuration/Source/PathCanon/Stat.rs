//! # PathCanon::Stat: the canonicalisation cache snapshot
//!
//! ## Contract
//!
//! - `Fn() -> CacheStat::PathCacheStat`: settles pending maintenance with
//!   `run_pending_tasks()`, then reads `entry_count()` and `weighted_size()`
//!   from `PathCanon::Cache::Static`.
//! - `MUST` report the cache's own counters, not values tracked beside it.
//!
//! ## Limits
//!
//! - `run_pending_tasks()` runs synchronously before the read, so a snapshot
//!   may briefly block the cache while pending maintenance settles.

/// Captures a diagnostic snapshot of the canonical-path cache.
///
/// Reads the cache's own entry count and weighted-size estimate.
///
/// # Returns
///
/// A [`CacheStat::PathCacheStat`] container row containing:
/// - `Entries` - number of entries currently held in the cache.
/// - `WeightedSize` - total weighted size (byte-estimate) of cached entries.
pub fn Fn() -> CacheStat::PathCacheStat {
	Static.run_pending_tasks();

	let Entries = Static.entry_count() as usize;

	let WeightedSize = Static.weighted_size() as usize;

	let mut Row = CacheStat::PathCacheStat::From_Body(
		String::from("Cache.PathCanon"),
		CacheStat::PathCanonCacheStatRow { Entries, WeightedSize },
	);

	Row.Status = Common::Notice::NoticeStatus::Enum::Reachable;

	Row.Measure = Common::Notice::ContainerMeasure {
		Unit: Common::Notice::ContainerUnit::One(),

		Count: Common::Notice::ContainerCount::New(Entries as u64),

		Weight: Common::Notice::ContainerWeight::New(WeightedSize as u64),

		Coverage: Common::Notice::ContainerRatio::Coverage(
			Common::Notice::ContainerCount::New(Entries as u64),
			Common::Notice::ContainerCount::New(Entries as u64),
		),

		Fulfillment: Common::Notice::ContainerRatio::default(),

		Support_Score: Common::Notice::ContainerScore::New(
			0.0,
			Common::Notice::ContainerWeight::New(WeightedSize as u64),
		),

		Disabled: Common::Notice::ContainerCount::Zero(),
	};

	Row
}

use crate::PathCanon::{Cache::Static, CacheStat};
