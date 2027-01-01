//! # AssetMemoryMap::Map::Insert: insert and enforce the budget
//!
//! ## Contract
//!
//! - `Fn(Path, Entry) -> Option<Arc<Entry::AssetMemoryMapEntryRow>>`: inserts
//!   `Entry` under `Path`, then evicts least-recently-used entries while total
//!   mapped bytes exceed the budget, never evicting `Path`, and returns the
//!   entry it replaced.
//!
//! ## Limits
//!
//! - Insert and eviction run under one write lock.

/// Inserts `Entry` under `Path` and enforces the mapped-byte budget.
///
/// The insert and the least-recently-used eviction run under the same write
/// lock, so `Path` itself is never evicted by its own insertion. Returns the
/// entry that previously occupied `Path`, if any.
///
/// # Parameters
///
/// * `Path` - the cache key to insert under.
/// * `Entry` - the mapped asset entry to store.
///
/// # Returns
///
/// `Some(Arc<Entry::AssetMemoryMapEntryRow>)` when `Path` already held an
/// entry, `None` otherwise.
pub fn Fn(
	Path: &Path,

	Entry: Arc<Entry::AssetMemoryMapEntryRow>,
) -> Option<Arc<Entry::AssetMemoryMapEntryRow>> {
	let Ok(mut Map) = super::Fn().write() else {
		return None;
	};

	let Previous = Map.insert(Path.to_path_buf(), Entry);

	EvictOverBudget::Fn(&mut Map, Path);

	Previous
}

use std::{path::Path, sync::Arc};

use crate::AssetMemoryMap::Entry;
use super::EvictOverBudget;
