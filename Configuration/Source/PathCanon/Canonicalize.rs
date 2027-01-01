//! # PathCanon::Canonicalize: canonicalise through the cache
//!
//! ## Contract
//!
//! - `Fn(Path: &Path) -> std::io::Result<PathBuf>`: returns the cached
//!   canonical form of `<Path>`, or runs `dunce::canonicalize`, inserts the
//!   result or failure and returns it.
//! - `MUST` skip the filesystem call on a cache hit.
//! - Refuses `<Path>` when it does not exist or cannot be resolved (mechanism:
//!   `std::io::Result`).
//!
//! ## Limits
//!
//! - Failures are cached too: a failed resolution is remembered for the same 60
//!   s idle TTL, so a path created after a failed lookup stays refused until
//!   the entry expires or `Invalidate` / `Clear` drops it.
//! - A cached result can be stale until the 60 s idle TTL or an explicit
//!   `Invalidate` or `Clear`.

/// Canonicalises `Path` via the process-wide cache.
///
/// Returns the cached [`PathBuf`] on hit, including a cached failure; runs
/// `dunce::canonicalize` on miss and caches the result or failure for
/// subsequent lookups.
///
/// `dunce::canonicalize` is preferred over `std::fs::canonicalize`
/// because it avoids the `\\?\` UNC prefix on Windows; the underlying
/// syscall on macOS / Linux is identical (`realpath(3)`).
///
/// # Parameters
///
/// * `Path` - the lexical path to canonicalise.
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
pub fn Fn(Path: &Path) -> std::io::Result<PathBuf> {
	match Static.get(Path) {
		Some(Ok(Hit)) => {
			return Ok(Hit);
		},

		Some(Err(Failure)) => {
			return Err(Failure.IntoError());
		},

		None => {},
	}

	let Resolved = match dunce::canonicalize(Path) {
		Ok(Resolved) => Resolved,

		Err(Error) => {
			Static.insert(Path.to_path_buf(), Err(Failure::Capture(&Error)));

			return Err(Error);
		},
	};

	Static.insert(Path.to_path_buf(), Ok(Resolved.clone()));

	Ok(Resolved)
}

use std::path::{Path, PathBuf};

use crate::PathCanon::Cache::{Failure::CacheFailure as Failure, Static};
