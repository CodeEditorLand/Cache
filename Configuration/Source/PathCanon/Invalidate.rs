//! # PathCanon::Invalidate: drop one cached path
//!
//! ## Contract
//!
//! - `Fn(Path: &Path) -> ()`: invalidates the cache entry keyed by the lexical
//!   `<Path>`.
//! - `MUST NOT` touch entries for other input paths.
//!
//! ## Limits
//!
//! - Only the exact lexical key is dropped; a different spelling of the same
//!   file stays cached.

/// Force-evicts a single path from the canonical-path cache.
///
/// Only the exact lexical key `Path` is dropped; another spelling of the
/// same file stays cached until the idle TTL or `Clear`.
///
/// # Parameters
///
/// * `Path` - the lexical path whose cached canonicalisation should be removed.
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
pub fn Fn(Path: &Path) { Static.invalidate(Path); }

use std::path::Path;

use crate::PathCanon::Cache::Static;
