//! # AssetMemoryMap::Stat: the asset cache snapshot
//!
//! ## Contract
//!
//! - `Fn() -> CacheStat::AssetCacheStat`: scans `AssetMemoryMap::Map::Fn()` and
//!   sums the entry count, uncompressed bytes, brotli entry count and brotli
//!   bytes.
//! - `MUST` derive every field from the map contents, not from counters kept
//!   beside it.
//!
//! ## Limits
//!
//! - Holds the map's read lock while summing, so a concurrent write waits.

/// Captures a diagnostic snapshot of the asset cache.
///
/// Iterates the entire map to collect the entry count, total
/// uncompressed bytes, and brotli-sibling statistics.
///
/// # Returns
///
/// A [`CacheStat::AssetCacheStat`] container row containing:
/// - `Entries` - number of cached entries.
/// - `BrotliEntries` - entries that have a pre-compressed brotli sibling.
/// - `Bytes` - total uncompressed bytes across all entries.
/// - `BrotliBytes` - total pre-compressed brotli bytes.
pub fn Fn() -> CacheStat::AssetCacheStat {
	let mut Bytes = 0usize;

	let mut Entries = 0usize;

	let mut BrotliEntries = 0usize;

	let mut BrotliBytes = 0usize;

	if let Ok(Map) = Map::Fn().read() {
		for Reference in Map.values() {
			Entries += 1;

			Bytes += Reference.Length;

			match Reference.BrotliLength() {
				Some(BLength) => {
					BrotliEntries += 1;

					BrotliBytes += BLength;
				},

				None => {},
			}
		}
	}

	let mut Row = CacheStat::AssetCacheStat::From_Body(
		String::from("Cache.AssetMemoryMap"),
		CacheStat::AssetMemoryMapCacheStat {
			BrotliBytes,
			BrotliEntries,
			Bytes,
			Entries,
		},
	);

	Row.Status = Common::Notice::NoticeStatus::Enum::Reachable;

	Row.Measure = Common::Notice::ContainerMeasure {
		Unit: Common::Notice::ContainerUnit::One(),

		Count: Common::Notice::ContainerCount::New(Entries as u64),

		Weight: Common::Notice::ContainerWeight::New(Bytes as u64),

		Coverage: Common::Notice::ContainerRatio::Coverage(
			Common::Notice::ContainerCount::New(Entries as u64),
			Common::Notice::ContainerCount::New(Entries as u64),
		),

		Fulfillment: Common::Notice::ContainerRatio::default(),

		Support_Score: Common::Notice::ContainerScore::New(
			0.0,
			Common::Notice::ContainerWeight::New(Bytes as u64),
		),

		Disabled: Common::Notice::ContainerCount::Zero(),
	};

	Row
}

use crate::AssetMemoryMap::{CacheStat, Map};
