//! # AssetMemoryMap::MIMEFromExtension: the MIME type for a path
//!
//! ## Contract
//!
//! - `Fn(Path: &Path) -> &'static str`: maps the extension of `<Path>` to an
//!   IANA media type, with the charset included for textual formats.
//! - `MUST` match extensions case-insensitively (`.PNG` and `.png` share a row)
//!   and return `application/octet-stream` for an unknown or absent extension.
//! - The extension table is `Hosted::MIME::FromPath`; Cache owns only the
//!   octet-stream fallback, never a local row list.
//!
//! ## Limits
//!
//! - A fixed shared table: any extension outside `Hosted::MIME` shares the
//!   octet-stream fallback.

/// Maps a file extension to its IANA media type string.
///
/// Textual formats include their charset; unknown or absent extensions
/// fall back to `application/octet-stream`.
///
/// # Parameters
///
/// * `Path` - the file path whose extension determines the MIME type.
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
pub fn Fn(Path: &Path) -> &'static str {
	Hosted::MIME::FromPath::Fn(Path).unwrap_or("application/octet-stream")
}

use std::path::Path;
