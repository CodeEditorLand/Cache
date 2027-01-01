//! # Cache::Test::Support::Temp::ImplDrop: removes the temporary file and any brotli sibling

impl Drop for super::SupportTemp {

	/// Removes the temporary file and any brotli sibling.
	fn drop(&mut self) {
		let _ = std::fs::remove_file(&self.Path);

		let mut Brotli = self.Path.as_os_str().to_owned();

		Brotli.push(".br");

		let _ = std::fs::remove_file(PathBuf::from(Brotli));
	}
}

use std::path::PathBuf;
