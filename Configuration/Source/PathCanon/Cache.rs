//! # PathCanon::Cache: the canonicalisation cache
//!
//! ## Contract
//!
//! - `Static: Lazy<Cache<PathBuf, PathBuf>>`: the single moka cache from input
//!   path to canonical path.
//! - `MUST` be created once on first access (mechanism: `Lazy`) with a capacity
//!   of 8 192 entries and a 60 s `time_to_idle` reset on access.
//!
//! ## Limits
//!
//! - One process-wide static: there is no second instance to construct.
//! - Entries leave only by the idle TTL, capacity pressure, `Invalidate` or
//!   `Clear`.

use std::{path::PathBuf, time::Duration};

use moka::sync::Cache;
use once_cell::sync::Lazy;

/// Process-global canonical-path cache, backed by [`moka::sync::Cache`].
///
/// Keyed by lexical [`PathBuf`]; values are the resolved canonical
/// [`PathBuf`]. Configured with 8 192 max capacity and a 60-second
/// time-to-idle that resets on each access.
///
/// Lazily initialised on first access via [`Lazy`].
pub static Static:Lazy<Cache<PathBuf, PathBuf>> = Lazy::new(|| {
	Cache::builder()
		.max_capacity(8192)
		.time_to_idle(Duration::from_secs(60))
		.build()
});
