//! # AssetMemoryMap::Map::EntryBytes: bytes one entry holds
//!
//! ## Contract
//!
//! - `Fn(Entry) -> usize`: the main mapping plus any brotli sibling mapping.
//!
//! ## Limits
//!
//! - Counts mapped bytes only.

/// Bytes one entry holds in the cache: the main mapping plus any brotli
/// sibling mapping.
pub(super) fn Fn(Entry:&Entry::Struct) -> usize {

	Entry.Length + Entry.BrotliLength().unwrap_or(0)
}

use crate::AssetMemoryMap::Entry;
