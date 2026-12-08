//! # PathCanon::Canonicalize: canonicalise through the cache
//!
//! ## What this is
//!
//! Returns the canonical form of a path, consulting the cache first and filling
//! it on a miss.
//!
//! ## What it refuses
//!
//! - A repeated syscall: a hit returns without touching the filesystem, so
//!   canonicalising the same path repeatedly does not cost a syscall each time.

use std::path::{Path, PathBuf};

use crate::PathCanon::Cache::Static;

/// Canonicalises `Path` via the process-wide cache.
///
/// Returns the cached [`PathBuf`] on hit; runs `dunce::canonicalize`
/// on miss and caches the result for subsequent lookups.
///
/// `dunce::canonicalize` is preferred over `std::fs::canonicalize`
/// because it avoids the `\\\\?\\` UNC prefix on Windows; the underlying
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
