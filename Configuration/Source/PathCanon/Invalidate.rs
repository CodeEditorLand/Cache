//! # PathCanon::Invalidate: drop one cached path
//!
//! ## What this is
//!
//! Invalidates the entry for a single input path.
//!
//! ## What it refuses
//!
//! - A stale path: invalidation is per input path, so a path whose target moved
//!   can be dropped without clearing the rest of the cache.

use std::path::Path;

use crate::PathCanon::Cache::Static;

/// Force-evicts a single path from the canonical-path cache.
///
/// Called from `notify` watchers when a path rename is observed inside
/// the workspace, or by the dev-mode hot-reload signal.
///
/// # Parameters
///
/// * `Path` — the lexical path whose cached canonicalisation should be removed.
///
/// # Examples
///
/// ```rust,no_run
/// use std::path::Path;
///
/// use Cache::PathCanon::Invalidate;
///
/// Invalidate::Fn(Path::new("/tmp/old-path"));
/// ```
pub fn Fn(Path:&Path) { Static.invalidate(Path); }
