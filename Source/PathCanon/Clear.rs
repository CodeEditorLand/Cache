//! # PathCanon::Clear: drop every cached path
//!
//! ## What this is
//!
//! Invalidates the whole canonicalisation cache.
//!
//! ## What it refuses
//!
//! - A partial clear: every entry goes, so the cache cannot keep an entry the
//!   caller believed was cleared.

use crate::PathCanon::Cache::Static;

/// Clears every entry from the path-canon cache.
///
/// Typically called on shutdown or in response to a diagnostic signal.
/// After this call the cache is empty; subsequent lookups will miss and
/// re-populate entries.
///
/// # Examples
///
/// ```rust,no_run
/// use Cache::PathCanon::Clear;
///
/// Clear::Fn();
/// ```
pub fn Fn() { Static.invalidate_all(); }
