//! # AssetMemoryMap::Entry::LastUsedTick: read the last use tick
//!
//! ## Contract
//!
//! - `Fn(&self) -> u64`: returns the last use tick recorded by `Touch::Fn`.
//!
//! ## Limits
//!
//! - Relaxed atomic load only.

impl AssetMemoryMapEntryRow {

	/// Return the last use tick recorded by `Touch`.
	pub fn LastUsedTick(&self) -> u64 {
		self.LastUsed.load(std::sync::atomic::Ordering::Relaxed)
	}
}

use super::AssetMemoryMapEntryRow;
