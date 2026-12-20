//! # AssetMemoryMap::Stat: the asset cache snapshot
//!
//! ## Contract
//!
//! - `Fn() -> CacheStat::Struct`: scans `AssetMemoryMap::Map::Fn()` and sums
//!   the entry count, uncompressed bytes, brotli entry count and brotli bytes.
//! - `MUST` derive every field from the map contents, not from counters kept
//!   beside it.
//!
//! ## Limits
//!
//! - Holds the map's read lock while summing, so a concurrent write waits.

use crate::AssetMemoryMap::{CacheStat, Map};

/// Captures a diagnostic snapshot of the asset cache.
///
/// Iterates the entire map to collect the entry count, total
/// uncompressed bytes, and brotli-sibling statistics.
///
/// # Returns
///
/// A [`CacheStat::Struct`] containing:
/// - `Entries` — number of cached entries.
/// - `BrotliEntries` — entries that have a pre-compressed brotli sibling.
/// - `Bytes` — total uncompressed bytes across all entries.
/// - `BrotliBytes` — total pre-compressed brotli bytes.
pub fn Fn() -> CacheStat::Struct {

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

	CacheStat::Struct { BrotliBytes, BrotliEntries, Bytes, Entries }
}
