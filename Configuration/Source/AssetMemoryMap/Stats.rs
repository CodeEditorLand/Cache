//! # AssetMemoryMap::Stats: the asset cache snapshot
//!
//! ## What this is
//!
//! Returns the current occupancy of the asset map as a `CacheStats`.
//!
//! ## What it refuses
//!
//! - A fabricated count: the snapshot is read from the map itself, so the
//!   numbers describe what is cached rather than what was intended to be.

use std::ops::ControlFlow;

use crate::AssetMemoryMap::{CacheStats, Map};

/// Captures a diagnostic snapshot of the asset cache.
///
/// Iterates the entire map to collect the entry count, total
/// uncompressed bytes, and brotli-sibling statistics.
///
/// # Returns
///
/// A [`CacheStats::Struct`] containing:
/// - `Entries` — number of cached entries.
/// - `BrotliEntries` — entries that have a pre-compressed brotli sibling.
/// - `Bytes` — total uncompressed bytes across all entries.
/// - `BrotliBytes` — total pre-compressed brotli bytes.
pub fn Fn() -> CacheStats::Struct {
	let mut Bytes = 0usize;

	let mut Entries = 0usize;

	let mut BrotliEntries = 0usize;

	let mut BrotliBytes = 0usize;

	let _ = Map::Fn().scan::<std::path::PathBuf, ()>(.., |_, Reference| {
		Entries += 1;

		Bytes += Reference.Length;

		match Reference.BrotliLength() {
			Some(BLength) => {
				BrotliEntries += 1;

				BrotliBytes += BLength;
			},

			None => {},
		}

		ControlFlow::Continue(())
	});

	CacheStats::Struct { Entries, BrotliEntries, Bytes, BrotliBytes }
}
