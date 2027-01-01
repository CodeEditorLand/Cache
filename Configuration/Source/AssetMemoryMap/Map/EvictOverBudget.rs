//! # AssetMemoryMap::Map::EvictOverBudget: least-recently-used eviction
//!
//! ## Contract
//!
//! - `Fn(Map, Keep)`: evicts least-recently-used entries until total mapped
//!   bytes fit `Budget::Fn()`, never evicting `Keep`.
//!
//! ## Limits
//!
//! - Caller holds the map's write lock.

/// Evict least-recently-used entries until total mapped bytes fit `Budget`,
/// never evicting `Keep`. Caller holds the map's write lock.
pub(super) fn Fn(
	Map: &mut BBTreeMap<PathBuf, Arc<Entry::AssetMemoryMapEntryRow>>,

	Keep: &Path,
) {
	let Budget = Budget::Fn();

	let mut Total: usize =
		Map.values().map(|Entry| EntryBytes::Fn(Entry)).sum();

	if Total <= Budget {
		return;
	}

	let mut Order: Vec<(u64, PathBuf, usize)> = Map
		.iter()
		.filter(|(Key, _)| Key.as_path() != Keep)
		.map(|(Key, Entry)| {
			(Entry.LastUsedTick(), Key.clone(), EntryBytes::Fn(Entry))
		})
		.collect();

	Order.sort_by_key(|(Tick, ..)| *Tick);

	for (_, Key, Bytes) in Order {
		if Total <= Budget {
			break;
		}

		if Map.remove(&Key).is_some() {
			Total = Total.saturating_sub(Bytes);
		}
	}
}

use std::{
	path::{Path, PathBuf},
	sync::Arc,
};

use bbtree::unsync::BBTreeMap;

use crate::AssetMemoryMap::Entry;
use super::{Budget, EntryBytes};
