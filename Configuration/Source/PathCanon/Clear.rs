//! # PathCanon::Clear: drop every cached path
//!
//! ## Contract
//!
//! - `Fn() -> ()`: invalidates every entry in `PathCanon::Cache::Static`.
//! - `MUST` leave the cache empty, so the next lookup misses and resolves
//!   again.
//!
//! ## Limits
//!
//! - Moka invalidation is not a synchronous memory reclaim: entries become
//!   invalid at once and are dropped as the cache processes them.

/// Invalidates every entry in the path-canon cache.
///
/// Subsequent lookups miss and resolve again; moka drops the invalidated
/// entries as it processes them.
///
/// # Examples
///
/// ```rust,no_run
/// use Cache::PathCanon::Clear;
///
/// Clear::Fn();
/// ```
pub fn Fn() { Static.invalidate_all(); }

use crate::PathCanon::Cache::Static;
