//! # PathCanon::CanonicalizeUncached: canonicalise without the cache
//!
//! ## What this is
//!
//! Calls `dunce::canonicalize` directly, bypassing the cache.
//!
//! ## What it refuses
//!
//! - A verbatim prefix: `dunce` strips the `\\?\` form Windows produces, so the
//!   returned path is one other tools will accept rather than a path only this
//!   process understands.

use std::path::{Path, PathBuf};

/// Canonicalises `Path` without caching the result.
///
/// Useful for one-shot calls where the resolved path is immediately
/// discarded; avoids polluting the cache with paths that will not
/// repeat.
///
/// # Parameters
///
/// * `Path` — the lexical path to resolve.
///
/// # Returns
///
/// The canonical [`PathBuf`] on success.
///
/// # Errors
///
/// Propagates I/O errors from `dunce::canonicalize`.
///
/// # Examples
///
/// ```rust,no_run
/// use std::path::Path;
///
/// use Cache::PathCanon::CanonicalizeUncached;
///
/// let resolved =
/// 	CanonicalizeUncached::Fn(Path::new("/tmp/some-file")).unwrap();
/// ```
pub fn Fn(Path:&Path) -> std::io::Result<PathBuf> { dunce::canonicalize(Path) }
