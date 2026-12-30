//! # Cache::Test::MIME::MIMETypesCoverTheTableAndIgnoreExtensionCase: MIME types cover the table and ignore extension case

#[test]
fn Fn() {

	assert_eq!(
		MIMEFromExtension::Fn(Path::new("module.mjs")),

		"application/javascript; charset=utf-8"
	);

	assert_eq!(
		MIMEFromExtension::Fn(Path::new("module.cjs")),

		"application/javascript; charset=utf-8"
	);

	assert_eq!(
		MIMEFromExtension::Fn(Path::new("bundle.map")),

		"application/json; charset=utf-8"
	);

	assert_eq!(MIMEFromExtension::Fn(Path::new("photo.jpeg")), "image/jpeg");

	assert_eq!(
		MIMEFromExtension::Fn(Path::new("index.htm")),

		"text/html; charset=utf-8"
	);

	assert_eq!(MIMEFromExtension::Fn(Path::new("IMAGE.PNG")), "image/png");

	assert_eq!(
		MIMEFromExtension::Fn(Path::new("Page.HTML")),

		"text/html; charset=utf-8"
	);

	assert_eq!(MIMEFromExtension::Fn(Path::new("font.WOFF2")), "font/woff2");

	assert_eq!(
		MIMEFromExtension::Fn(Path::new("README.MD")),

		"text/markdown; charset=utf-8"
	);
}

use std::path::Path;

use crate::AssetMemoryMap::MIMEFromExtension;
