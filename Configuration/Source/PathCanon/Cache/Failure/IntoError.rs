//! # PathCanon::Cache::Failure::IntoError: rebuild an I/O error
//!
//! ## Contract
//!
//! - `Fn(self) -> std::io::Error`: rebuilds an `std::io::Error` from this
//!   remembered failure.
//!
//! ## Limits
//!
//! - Reconstructs from the kind and message only.

impl CacheFailure {

	/// Rebuilds an `std::io::Error` from this remembered failure.
	pub fn IntoError(self) -> std::io::Error {
		std::io::Error::new(self.Kind, self.Message)
	}
}

use super::CacheFailure;
