//! # AssetMemoryMap::Entry::AsBrotliSlice: borrow the brotli sibling
//!
//! ## Contract
//!
//! - `Fn(&self) -> Option<&[u8]>`: borrows the brotli-precompressed sibling
//!   mapping, if present.
//!
//! ## Limits
//!
//! - Returns `None` when no sibling was mapped.

impl AssetMemoryMapEntryRow {

	/// Borrows the brotli-precompressed sibling mapping, if present.
	pub fn AsBrotliSlice(&self) -> Option<&[u8]> {
		self.Brotli.as_ref().map(|M| &M[..])
	}
}

use super::AssetMemoryMapEntryRow;
