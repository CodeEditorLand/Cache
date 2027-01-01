//! # PathCanon::Cache::Failure: remembered canonicalisation failure
//!
//! ## Contract
//!
//! - `CacheFailure`: a failed canonicalisation remembered by the cache (`Kind`,
//!   `Message`).
//! - `Capture::Fn` captures an I/O error; `IntoError::Fn` rebuilds one.
//! - Classification: error payload (slot payload / Atom), not a Container row;
//!   the Container measurement rows for cache occupancy are
//!   `PathCanon::CacheStat::PathCacheStat`.
//!
//! ## Limits
//!
//! - Keeps only `ErrorKind` and message; the raw OS code is not preserved.

pub mod Capture;

pub mod IntoError;

/// A failed canonicalisation remembered by the cache.
///
/// `std::io::Error` is not `Clone`, so the cache keeps the stable parts needed
/// to reconstruct an equivalent error for every later hit.
#[derive(Clone, Debug)]
pub struct CacheFailure {
	/// The error category reported by `dunce::canonicalize`.
	pub Kind: ErrorKind,

	/// The error message reported by `dunce::canonicalize`.
	pub Message: String,
}

use std::io::ErrorKind;
