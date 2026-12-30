//! # Cache::Test::MIME::MIMETypesAreMappedAndUnknownFallsBack: MIME types are mapped and unknown extensions fall back

#[test]
fn Fn() {

	assert_eq!(
		MIMEFromExtension::Fn(Path::new("index.html")),

		"text/html; charset=utf-8"
	);

	assert_eq!(
		MIMEFromExtension::Fn(Path::new("app.js")),

		"application/javascript; charset=utf-8"
	);

	assert_eq!(
		MIMEFromExtension::Fn(Path::new("style.css")),

		"text/css; charset=utf-8"
	);

	assert_eq!(MIMEFromExtension::Fn(Path::new("font.woff2")), "font/woff2");

	assert_eq!(
		MIMEFromExtension::Fn(Path::new("module.wasm")),

		"application/wasm"
	);

	assert_eq!(
		MIMEFromExtension::Fn(Path::new("unknown.unknownext")),

		"application/octet-stream"
	);

	assert_eq!(
		MIMEFromExtension::Fn(Path::new("no-extension")),

		"application/octet-stream"
	);
}

use std::path::Path;

use crate::AssetMemoryMap::MIMEFromExtension;
