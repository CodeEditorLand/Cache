//! # Cache::Test: tests for the two process-wide caches
//!
//! ## Contract
//!
//! - `MUST` hold the shared `Lock` in every test that touches a global cache,
//!   because `AssetMemoryMap` and `PathCanon` are process-wide.
//! - `MUST` remove every temporary file through `Temp`'s `Drop` impl.
//! - Refuses a regression in MIME fallback, entry reuse, clear, cache hit,
//!   invalidation or missing-path errors when an assertion fails (mechanism:
//!   `assert!`/`assert_eq!`).
//!
//! ## Limits
//!
//! - The pure `MIMEFromExtension` test takes no lock and creates no file.
//! - Tests run in one process against the real global caches; the lock orders
//!   the cache-touching tests, nothing more.

use std::{
	path::{Path, PathBuf},
	sync::{
		Mutex,
		atomic::{AtomicUsize, Ordering},
	},
};

use crate::{
	AssetMemoryMap::{
		Clear as AssetClear,
		Invalidate as AssetInvalidate,
		LoadOrInsert,
		MIMEFromExtension,
	},
	PathCanon::{
		Canonicalize,
		CanonicalizeUncached,
		Clear as PathClear,
		Invalidate as PathInvalidate,
		Stat,
	},
};

/// One lock for every test that reads or writes a global cache.
static Lock:Mutex<()> = Mutex::new(());

/// A unique temporary file holding `Body`, removed on drop.
struct Temp {
	/// Path of the temporary file.
	Path:PathBuf,
}

impl Temp {
	/// Creates a unique temporary file with `<Suffix>` in its name holding
	/// `<Body>`, and writes the body to disk.
	fn New(Suffix:&str, Body:&[u8]) -> Self {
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

impl Drop for Temp {
	/// Removes the temporary file.
	fn drop(&mut self) { let _ = std::fs::remove_file(&self.Path); }
}

#[test]
fn mime_types_are_mapped_and_unknown_falls_back() {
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

#[test]
fn asset_cache_maps_a_file_and_reuses_the_entry() {
	let _Guard = Lock.lock().expect("cache lock");

	let File = Temp::New("asset.js", b"console.log(1);\n");

	let First = LoadOrInsert::Fn(&File.Path).expect("the file is mapped");

	assert_eq!(First.Length, 16);

	assert_eq!(First.Mime, "application/javascript; charset=utf-8");

	assert!(First.ETag.starts_with("W/\""));

	assert!(First.Brotli.is_none());

	let Second = LoadOrInsert::Fn(&File.Path).expect("the entry is reused");

	assert!(std::sync::Arc::ptr_eq(&First, &Second));

	let Removed = AssetInvalidate::Fn(&File.Path);

	assert!(Removed.is_some());

	assert!(AssetInvalidate::Fn(&File.Path).is_none());
}

#[test]
fn asset_cache_clear_drops_every_entry() {
	let _Guard = Lock.lock().expect("cache lock");

	let File = Temp::New("asset.css", b"body{}");

	LoadOrInsert::Fn(&File.Path).expect("the file is mapped");

	AssetClear::Fn();

	assert!(
		!crate::AssetMemoryMap::Map::Fn()
			.read()
			.expect("cache lock")
			.contains_key(&File.Path),
		"clear removes the entry"
	);
}

#[test]
fn path_canon_caches_the_canonical_form() {
	let _Guard = Lock.lock().expect("cache lock");

	let File = Temp::New("canon.txt", b"x");

	let First = Canonicalize::Fn(&File.Path).expect("the path resolves");

	let Second = Canonicalize::Fn(&File.Path).expect("the path resolves again");

	assert_eq!(First, Second);

	assert_eq!(
		First,
		CanonicalizeUncached::Fn(&File.Path).expect("uncached resolves too")
	);

	crate::PathCanon::Cache::Static.run_pending_tasks();

	assert!(Stat::Fn().Entries >= 1);

	PathInvalidate::Fn(&File.Path);

	let Third = Canonicalize::Fn(&File.Path).expect("the path re-resolves");

	assert_eq!(First, Third);
}

#[test]
fn path_canon_refuses_a_missing_path() {
	let _Guard = Lock.lock().expect("cache lock");

	let Missing = std::env::temp_dir().join(format!(
		"Cache-Missing-{}-{}",
		std::process::id(),
		u128::from(std::time::UNIX_EPOCH.elapsed().unwrap().as_nanos())
	));

	assert!(Canonicalize::Fn(&Missing).is_err());

	assert!(CanonicalizeUncached::Fn(&Missing).is_err());

	PathClear::Fn();
}
