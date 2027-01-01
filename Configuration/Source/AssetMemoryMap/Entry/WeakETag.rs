//! # AssetMemoryMap::Entry::WeakETag: derive the weak validator
//!
//! ## Contract
//!
//! - `Fn(ModifiedMs, Length) -> String`: derives the weak validator
//!   `W/"<mtime-ms-hex>-<size-hex>"` from file metadata.
//!
//! ## Limits
//!
//! - A weak validator; it never upgrades to a strong comparison.

impl AssetMemoryMapEntryRow {
	/// Derives the weak `ETag` for a file of `Length` bytes last modified at
	/// `ModifiedMs` milliseconds since the Unix epoch.
	pub fn WeakETag(ModifiedMs: u64, Length: usize) -> String {
		format!("W/\"{:x}-{:x}\"", ModifiedMs, Length)
	}
}

use super::AssetMemoryMapEntryRow;
