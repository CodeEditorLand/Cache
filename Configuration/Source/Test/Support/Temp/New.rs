//! # Cache::Test::Support::Temp::New: creates a unique temporary file and writes its body

impl super::SupportTemp {

	/// Creates a unique temporary file with `<Suffix>` in its name holding
	/// `<Body>`, and writes the body to disk.
	pub(crate) fn New(Suffix:&str, Body:&[u8]) -> Self {
		static Counter:AtomicUsize = AtomicUsize::new(0);

		let Index = Counter.fetch_add(1, Ordering::SeqCst);

		let Path = std::env::temp_dir().join(format!(
			"Cache-Test-{}-{}-{}",

			std::process::id(),

			Index,

			Suffix
		));

		std::fs::write(&Path, Body).expect("the temporary file is written");

		Self { Path }
	}
}

use std::sync::atomic::{AtomicUsize, Ordering};
