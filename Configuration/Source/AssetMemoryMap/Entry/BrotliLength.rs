//! # AssetMemoryMap::Entry::BrotliLength: brotli sibling byte length
//!
//! ## Contract
//!
//! - `Fn(&self) -> Option<usize>`: returns the byte length of the
//!   brotli-precompressed sibling, if any.
//!
//! ## Limits
//!
//! - Returns `None` when no sibling was mapped.

impl AssetMemoryMapEntryRow {

	/// Returns the byte length of the brotli-precompressed sibling, if any.
	///
	/// Useful for setting the `Content-Length` header when serving the
	/// precompressed payload.
	pub fn BrotliLength(&self) -> Option<usize> {
		self.Brotli.as_ref().map(|M| M.len())
	}
}

use super::AssetMemoryMapEntryRow;
