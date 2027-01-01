//! # AssetMemoryMap::Invalidate: drop one asset
//!
//! ## Contract
//!
//! - `Fn(Path: &Path) -> Option<Arc<Entry::AssetMemoryMapEntryRow>>`: removes
//!   the entry for `<Path>` and returns it when present.
//! - `MUST` report whether `<Path>` was cached: `Some` when an entry was
//!   removed, `None` otherwise (mechanism: `Option`).
//!
//! ## Limits
//!
//! - Only the exact key `<Path>` is removed; other spellings of the same file
//!   stay cached.

/// Drops a single cached entry, returning it if it existed.
///
/// Only the exact key `Path` is removed; another spelling of the same file
/// stays cached. The caller can inspect or discard the returned entry.
///
/// # Parameters
///
/// * `Path` - the file path whose cached entry should be removed.
///
/// # Returns
///
/// `Some(Arc<Entry::AssetMemoryMapEntryRow>)` if the entry existed, `None`
/// otherwise.
///
/// # Examples
///
/// ```rust,no_run
/// use std::path::Path;
///
/// use Cache::AssetMemoryMap::Invalidate;
///
/// let old = Invalidate::Fn(Path::new("/path/to/chunk.js"));
/// ```
pub fn Fn(Path: &Path) -> Option<Arc<Entry::AssetMemoryMapEntryRow>> {
	Map::Fn().write().ok().and_then(|mut Map| Map.remove(Path))
}

use std::{path::Path, sync::Arc};

use crate::AssetMemoryMap::{Entry, Map};
