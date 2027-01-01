//! # PathCanon::CanonicalizeUncached: canonicalise without the cache
//!
//! ## Contract
//!
//! - `Fn(Path: &Path) -> std::io::Result<PathBuf>`: calls `dunce::canonicalize`
//!   directly.
//! - `MUST NOT` read or write `PathCanon::Cache`.
//! - Refuses `<Path>` when it does not exist or cannot be resolved (mechanism:
//!   `std::io::Result`).
//!
//! ## Limits
//!
//! - No caching: every call costs a filesystem resolution.
//! - Strips the Windows verbatim prefix through `dunce`; it performs no
//!   normalisation of its own.

/// Canonicalises `Path` without caching the result.
///
/// Useful for one-shot calls where the resolved path is immediately
/// discarded; avoids polluting the cache with paths that will not
/// repeat.
///
/// # Parameters
///
/// * `Path` - the lexical path to resolve.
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
pub fn Fn(Path: &Path) -> std::io::Result<PathBuf> { dunce::canonicalize(Path) }

use std::path::{Path, PathBuf};
