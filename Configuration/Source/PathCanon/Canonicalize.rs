//! # PathCanon::Canonicalize: canonicalise through the cache
//!
//! ## Contract
//!
//! - `Fn(Path: &Path) -> std::io::Result<PathBuf>`: returns the cached
//!   canonical form of `<Path>`, or runs `dunce::canonicalize`, inserts the
//!   result and returns it.
//! - `MUST` skip the filesystem call on a cache hit.
//! - Refuses `<Path>` when it does not exist or cannot be resolved (mechanism:
//!   `std::io::Result`).
//!
//! ## Limits
//!
//! - Failures are not cached: each miss on a missing path runs the syscall
//!   again.
//! - A cached result can be stale until the 60 s idle TTL or an explicit
//!   `Invalidate` or `Clear`.

use std::path::{Path, PathBuf};

use crate::PathCanon::Cache::Static;

/// Canonicalises `Path` via the process-wide cache.
///
/// Returns the cached [`PathBuf`] on hit; runs `dunce::canonicalize`
/// on miss and caches the result for subsequent lookups.
///
/// `dunce::canonicalize` is preferred over `std::fs::canonicalize`
/// because it avoids the `\\?\` UNC prefix on Windows; the underlying
/// syscall on macOS / Linux is identical (`realpath(3)`).
///
/// # Parameters
///
/// * `Path` — the lexical path to canonicalise.
///
/// # Returns
///
/// The canonical [`PathBuf`], either from cache or freshly resolved.
///
/// # Errors
///
/// Propagates I/O errors from `dunce::canonicalize` when the path does
/// not exist or cannot be resolved.
///
/// # Examples
///
/// ```rust,no_run
/// use std::path::Path;
///
/// use Cache::PathCanon::Canonicalize;
///
/// let canonical = Canonicalize::Fn(Path::new("/tmp/some-file")).unwrap();
/// ```
pub fn Fn(Path:&Path) -> std::io::Result<PathBuf> {
	match Static.get(Path) {
		Some(Hit) => {
			return Ok(Hit);
		},

		None => {},
	}

	let Resolved = dunce::canonicalize(Path)?;

	Static.insert(Path.to_path_buf(), Resolved.clone());

	Ok(Resolved)
}
