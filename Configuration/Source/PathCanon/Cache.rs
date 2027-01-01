//! # PathCanon::Cache: the canonicalisation cache
//!
//! ## Contract
//!
//! - `Static: Lazy<Cache<PathBuf, Result<PathBuf, Failure::CacheFailure>>>`:
//!   the single moka cache from input path to canonical path, or to the
//!   remembered failure.
//! - `MUST` be created once on first access (mechanism: `Lazy`) with a capacity
//!   of 8 192 entries and a 60 s `time_to_idle` reset on access.
//! - `Failure::CacheFailure`: the remembered failure shape;
//!   `Failure::Capture::Fn` and `Failure::IntoError::Fn` convert to and from
//!   `std::io::Error`.
//!
//! ## Limits
//!
//! - One process-wide static: there is no second instance to construct.
//! - Entries leave only by the idle TTL, capacity pressure, `Invalidate` or
//!   `Clear`.
//! - A remembered failure keeps only its `ErrorKind` and message; the original
//!   `std::io::Error`'s raw OS code is not preserved.

/// Process-global canonical-path cache, backed by [`moka::sync::Cache`].
///
/// Keyed by lexical [`PathBuf`]; values are the resolved canonical
/// [`PathBuf`] or the remembered failure. Configured with 8 192 max capacity
/// and a 60-second time-to-idle that resets on each access.
///
/// Lazily initialised on first access via [`Lazy`].
pub static Static: Lazy<
	Cache<PathBuf, Result<PathBuf, Failure::CacheFailure>>,
> = Lazy::new(|| {
	Cache::builder()
		.max_capacity(8192)
		.time_to_idle(Duration::from_secs(60))
		.build()
});

pub mod Failure;

use std::{path::PathBuf, time::Duration};

use moka::sync::Cache;
use once_cell::sync::Lazy;
