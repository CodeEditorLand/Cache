//! # AssetMemoryMap::Entry::AsSlice: borrow the whole mapping
//!
//! ## Contract
//!
//! - `Fn(&self) -> &[u8]`: borrows the entire mapping.
//!
//! ## Limits
//!
//! - The caller must keep the `Arc<Entry::Struct>` alive while the slice is
//!   used.

use super::Struct;

impl Struct {
	/// Borrows the entire mapping as a byte slice. The caller must keep this
	/// [`Struct`] alive (directly or through its `Arc`) for the lifetime of
	/// any borrowed slice.
	pub fn AsSlice(&self) -> &[u8] { &self.Mapping[..] }
}
