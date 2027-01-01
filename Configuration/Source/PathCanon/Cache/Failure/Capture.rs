//! # PathCanon::Cache::Failure::Capture: capture an I/O error
//!
//! ## Contract
//!
//! - `Fn(Error) -> Struct`: captures an I/O error as a clonable cache value.
//!
//! ## Limits
//!
//! - Keeps only the error kind and message.

impl CacheFailure {
	/// Captures an I/O error as a clonable cache value.
	pub fn Capture(Error: &std::io::Error) -> Self {
		Self { Kind: Error.kind(), Message: Error.to_string() }
	}
}

use super::CacheFailure;
