//! # AssetMemoryMap::Entry::Touch: record a use tick
//!
//! ## Contract
//!
//! - `Fn(&self, Tick)`: records a use at `Tick` for eviction ordering.
//!
//! ## Limits
//!
//! - Relaxed atomic store only.

impl AssetMemoryMapEntryRow {
	/// Record a use at `Tick` for eviction ordering.
	pub fn Touch(&self, Tick: u64) {
		self.LastUsed.store(Tick, std::sync::atomic::Ordering::Relaxed);
	}
}

use super::AssetMemoryMapEntryRow;
