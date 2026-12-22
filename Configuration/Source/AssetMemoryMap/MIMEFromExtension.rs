//! # AssetMemoryMap::MIMEFromExtension: the MIME type for a path
//!
//! ## Contract
//!
//! - `Fn(Path: &Path) -> &'static str`: maps the extension of `<Path>` to an
//!   IANA media type, with the charset included for textual formats.
//! - `MUST` match extensions case-insensitively (`.PNG` and `.png` share a row)
//!   and return `application/octet-stream` for an unknown or absent extension
//!   (mechanism: `Compositional::Lookup!` `Fallback`).
//!
//! ## Limits
//!
//! - A fixed table: any extension outside it shares the octet-stream fallback.

use std::path::Path;

/// Maps a file extension to its IANA media type string.
///
/// Textual formats include their charset; unknown or absent extensions
/// fall back to `application/octet-stream`.
///
/// # Parameters
///
/// * `Path` — the file path whose extension determines the MIME type.
///
/// # Returns
///
/// A `&'static str` with the IANA media type (and charset where
/// applicable), or `application/octet-stream` for unknown extensions.
///
/// # Examples
///
/// ```rust,no_run
/// use std::path::Path;
///
/// use Cache::AssetMemoryMap::MIMEFromExtension;
///
/// let mime = MIMEFromExtension::Fn(Path::new("index.html"));
/// assert_eq!(mime, "text/html; charset=utf-8");
/// ```
pub fn Fn(Path:&Path) -> &'static str {

	let Extension = C!(Path |> Extension |> Or("")).to_ascii_lowercase();

	Compositional::Lookup! {
		Match: Extension.as_str(),

		Rows: {
			"js" | "mjs" | "cjs" => "application/javascript; charset=utf-8",

			"css" => "text/css; charset=utf-8",

			"html" | "htm" => "text/html; charset=utf-8",

			"json" | "map" => "application/json; charset=utf-8",

			"svg" => "image/svg+xml",

			"png" => "image/png",

			"jpg" | "jpeg" => "image/jpeg",

			"gif" => "image/gif",

			"webp" => "image/webp",

			"woff" => "font/woff",

			"woff2" => "font/woff2",

			"ttf" => "font/ttf",

			"otf" => "font/otf",

			"wasm" => "application/wasm",

			"ico" => "image/x-icon",

			"txt" => "text/plain; charset=utf-8",

			"md" => "text/markdown; charset=utf-8",
		},

		Fallback: "application/octet-stream",
	}
}
