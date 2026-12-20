//! # Cache::Test: tests for the two process-wide caches
//!
//! ## Contract
//!
//! - `MUST` hold the shared `Lock` in every test that touches a global cache,
//!   because `AssetMemoryMap` and `PathCanon` are process-wide.
//! - `MUST` remove every temporary file through `Temp`'s `Drop` impl.
//! - Refuses a regression in MIME fallback, entry reuse, clear, cache hit,
//!   invalidation, negative caching, brotli-inclusive eviction or missing-path
//!   errors when an assertion fails (mechanism: `assert!`/`assert_eq!`).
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
	/// Removes the temporary file and any brotli sibling.
	fn drop(&mut self) {
		let _ = std::fs::remove_file(&self.Path);

		let mut Brotli = self.Path.as_os_str().to_owned();

		Brotli.push(".br");

		let _ = std::fs::remove_file(PathBuf::from(Brotli));
	}
}

/// Restores the asset-cache budget environment variable on drop.
struct BudgetEnv;

impl Drop for BudgetEnv {
	/// Removes the budget override so later tests see the default.
	fn drop(&mut self) {
		// SAFETY: every test that reads or writes this variable holds `Lock`.
		unsafe {
			std::env::remove_var("LAND_ASSET_CACHE_MAX_BYTES");
		}
	}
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

#[test]
fn path_canon_caches_a_failure_until_invalidated() {
	let _Guard = Lock.lock().expect("cache lock");

	PathClear::Fn();

	let Missing = std::env::temp_dir().join(format!(
		"Cache-Negative-{}-{}",
		std::process::id(),
		u128::from(std::time::UNIX_EPOCH.elapsed().unwrap().as_nanos())
	));

	assert!(Canonicalize::Fn(&Missing).is_err());

	std::fs::write(&Missing, b"x")
		.expect("the path is created after the failure");

	// The remembered failure keeps the path refused even though it now exists.
	assert!(
		Canonicalize::Fn(&Missing).is_err(),
		"a cached failure is reused on the next lookup"
	);

	// The uncached path sees the new file, proving the refusal came from cache.
	assert!(CanonicalizeUncached::Fn(&Missing).is_ok());

	PathInvalidate::Fn(&Missing);

	assert!(
		Canonicalize::Fn(&Missing).is_ok(),
		"invalidation drops the remembered failure"
	);

	let _ = std::fs::remove_file(&Missing);

	PathClear::Fn();
}

#[test]
fn asset_cache_eviction_counts_brotli_bytes() {
	let _Guard = Lock.lock().expect("cache lock");

	AssetClear::Fn();

	// SAFETY: every test that reads or writes this variable holds `Lock`.
	unsafe {
		std::env::set_var("LAND_ASSET_CACHE_MAX_BYTES", "20");
	}

	let _Budget = BudgetEnv;

	// First holds 10 main bytes + 10 brotli bytes = 20, exactly the budget.
	let First = Temp::New("budget-a.txt", b"0123456789");

	let mut Brotli = First.Path.as_os_str().to_owned();

	Brotli.push(".br");

	std::fs::write(PathBuf::from(&Brotli), b"0123456789")
		.expect("the brotli sibling is written");

	// Second adds 10 main bytes; counting brotli pushes the total to 30.
	let Second = Temp::New("budget-b.txt", b"abcdefghij");

	LoadOrInsert::Fn(&First.Path).expect("the first asset is mapped");

	LoadOrInsert::Fn(&Second.Path).expect("the second asset is mapped");

	let Map = crate::AssetMemoryMap::Map::Fn();

	let Map = Map.read().expect("cache lock");

	assert!(
		!Map.contains_key(&First.Path),
		"the least-recently-used entry is evicted once brotli bytes count"
	);

	assert!(Map.contains_key(&Second.Path), "the new entry stays cached");

	drop(Map);

	AssetClear::Fn();
}
