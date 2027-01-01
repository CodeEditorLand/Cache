//! # Cache::Test::Support::Temp: a unique temporary file holding `Body`, removed on drop

/// A unique temporary file holding `Body`, removed on drop.
pub(crate) struct SupportTemp {
	/// Path of the temporary file.
	pub(crate) Path: PathBuf,
}

pub mod ImplDrop;

pub mod New;

use std::path::PathBuf;
