//! # PathCanon::Cache: the canonicalisation cache
//!
//! ## Contract
//!
//! - `Static: Lazy<Cache<PathBuf, Result<PathBuf, Failure>>>`: the single moka
//!   cache from input path to canonical path, or to the remembered failure.
//! - `MUST` be created once on first access (mechanism: `Lazy`) with a capacity
//!   of 8 192 entries and a 60 s `time_to_idle` reset on access.
//!
//! ## Limits
//!
//! - One process-wide static: there is no second instance to construct.
//! - Entries leave only by the idle TTL, capacity pressure, `Invalidate` or
//!   `Clear`.
//! - A remembered failure keeps only its `ErrorKind` and message; the original
//!   `std::io::Error`'s raw OS code is not preserved.

use std::{io::ErrorKind, path::PathBuf, time::Duration};

use moka::sync::Cache;

use once_cell::sync::Lazy;

/// A failed canonicalisation remembered by the cache.
///
/// `std::io::Error` is not `Clone`, so the cache keeps the stable parts needed
/// to reconstruct an equivalent error for every later hit.
#[derive(Clone, Debug)]
pub struct Failure {

	/// The error category reported by `dunce::canonicalize`.
	pub Kind:ErrorKind,

	/// The error message reported by `dunce::canonicalize`.
	pub Message:String,
}

impl Failure {

	/// Captures an I/O error as a clonable cache value.
	pub fn Capture(Error:&std::io::Error) -> Self {
		Self { Kind:Error.kind(), Message:Error.to_string() }
	}

	/// Rebuilds an `std::io::Error` from this remembered failure.
	pub fn IntoError(self) -> std::io::Error {
		std::io::Error::new(self.Kind, self.Message)
	}
}

/// Process-global canonical-path cache, backed by [`moka::sync::Cache`].
///
/// Keyed by lexical [`PathBuf`]; values are the resolved canonical
/// [`PathBuf`] or the remembered failure. Configured with 8 192 max capacity
/// and a 60-second time-to-idle that resets on each access.
///
/// Lazily initialised on first access via [`Lazy`].
pub static Static:Lazy<Cache<PathBuf, Result<PathBuf, Failure>>> =
	Lazy::new(|| {
		Cache::builder()
			.max_capacity(8192)
			.time_to_idle(Duration::from_secs(60))
			.build()
	});
