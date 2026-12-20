//! # Cache::Test: tests for the two process-wide caches
//!
//! ## Contract
//!
//! - `MUST` hold the shared `Lock` in every test that touches a global cache,
//!   because `AssetMemoryMap` and `PathCanon` are process-wide.
//! - `MUST` remove every temporary file through `Temp`'s `Drop` impl.
//! - Refuses a regression in MIME fallback or extension case, entry reuse,
//!   clear, cache hit, invalidation, negative caching, brotli-inclusive
//!   eviction, LRU ordering, map-owned budget eviction, stat totals, weak ETag
//!   derivation and comparison, slice reads, empty/missing assets, budget
//!   parsing, path clear or diagnostic-logger runtime handling when an
//!   assertion fails (mechanism: `assert!`/`assert_eq!`).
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
		Stat as AssetStat,
	},
	PathCanon::{
		Canonicalize,
		CanonicalizeUncached,
		Clear as PathClear,
		Invalidate as PathInvalidate,
		SpawnDiagnosticLogger,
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

#[test]
fn mime_types_cover_the_table_and_ignore_extension_case() {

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

#[test]
fn asset_cache_borrows_file_and_brotli_slices() {

	let _Guard = Lock.lock().expect("cache lock");

	let File = Temp::New("asset-slice.txt", b"hello world");

	let mut Brotli = File.Path.as_os_str().to_owned();

	Brotli.push(".br");

	std::fs::write(PathBuf::from(&Brotli), b"br-bytes")
		.expect("the brotli sibling is written");

	let Entry = LoadOrInsert::Fn(&File.Path).expect("the file is mapped");

	assert_eq!(Entry.AsSlice(), b"hello world");

	assert_eq!(Entry.Mime, "text/plain; charset=utf-8");

	assert_eq!(Entry.BrotliLength(), Some(8));

	assert_eq!(Entry.AsBrotliSlice(), Some(&b"br-bytes"[..]));

	let FirstTick = Entry.LastUsedTick();

	let Again = LoadOrInsert::Fn(&File.Path).expect("the entry is reused");

	assert!(Again.LastUsedTick() > FirstTick, "a hit advances the use tick");

	AssetInvalidate::Fn(&File.Path);

	AssetClear::Fn();
}

#[test]
fn asset_cache_etag_is_a_weak_mtime_size_digest() {

	let _Guard = Lock.lock().expect("cache lock");

	let File = Temp::New("asset-etag.txt", b"abc");

	let Metadata = std::fs::metadata(&File.Path).expect("metadata");

	let ModifiedMs = Metadata
		.modified()
		.expect("mtime")
		.duration_since(std::time::UNIX_EPOCH)
		.expect("mtime after epoch")
		.as_millis() as u64;

	let Expected = format!("W/\"{:x}-{:x}\"", ModifiedMs, 3u64);

	let First = LoadOrInsert::Fn(&File.Path).expect("the file is mapped");

	assert_eq!(First.ETag, Expected);

	AssetInvalidate::Fn(&File.Path);

	std::fs::write(&File.Path, b"abcdef").expect("the file is rewritten");

	let Second =
		LoadOrInsert::Fn(&File.Path).expect("the rewritten file is mapped");

	assert_ne!(Second.ETag, Expected);

	assert!(Second.ETag.ends_with("-6\""), "{}", Second.ETag);

	AssetInvalidate::Fn(&File.Path);
}

#[test]
fn asset_cache_evicts_the_least_recently_used_entry() {

	let _Guard = Lock.lock().expect("cache lock");

	AssetClear::Fn();

	// SAFETY: every test that reads or writes this variable holds `Lock`.
	unsafe {
		std::env::set_var("LAND_ASSET_CACHE_MAX_BYTES", "20");
	}

	let _Budget = BudgetEnv;

	let First = Temp::New("lru-a.txt", b"0123456789");

	let Second = Temp::New("lru-b.txt", b"abcdefghij");

	let Third = Temp::New("lru-c.txt", b"ABCDEFGHIJ");

	LoadOrInsert::Fn(&First.Path).expect("the first asset is mapped");

	LoadOrInsert::Fn(&Second.Path).expect("the second asset is mapped");

	LoadOrInsert::Fn(&First.Path).expect("the first asset is touched");

	LoadOrInsert::Fn(&Third.Path).expect("the third asset is mapped");

	let Map = crate::AssetMemoryMap::Map::Fn();

	let Map = Map.read().expect("cache lock");

	assert!(Map.contains_key(&First.Path), "the touched entry survives");

	assert!(!Map.contains_key(&Second.Path), "the untouched entry is evicted");

	assert!(Map.contains_key(&Third.Path), "the new entry stays cached");

	drop(Map);

	AssetClear::Fn();
}

#[test]
fn asset_cache_keeps_an_entry_that_alone_exceeds_the_budget() {

	let _Guard = Lock.lock().expect("cache lock");

	AssetClear::Fn();

	// SAFETY: every test that reads or writes this variable holds `Lock`.
	unsafe {
		std::env::set_var("LAND_ASSET_CACHE_MAX_BYTES", "5");
	}

	let _Budget = BudgetEnv;

	let File = Temp::New("oversize.txt", b"0123456789");

	LoadOrInsert::Fn(&File.Path).expect("the file is mapped");

	assert!(
		crate::AssetMemoryMap::Map::Fn()
			.read()
			.expect("cache lock")
			.contains_key(&File.Path),

		"the just-inserted entry is never evicted"
	);

	AssetClear::Fn();
}

#[test]
fn asset_cache_stat_counts_entries_and_brotli_bytes() {

	let _Guard = Lock.lock().expect("cache lock");

	AssetClear::Fn();

	let Plain = Temp::New("stat-plain.txt", b"abcde");

	let Compressed = Temp::New("stat-compressed.txt", b"0123456789");

	let mut Brotli = Compressed.Path.as_os_str().to_owned();

	Brotli.push(".br");

	std::fs::write(PathBuf::from(&Brotli), b"brbr")
		.expect("the brotli sibling is written");

	LoadOrInsert::Fn(&Plain.Path).expect("the plain asset is mapped");

	LoadOrInsert::Fn(&Compressed.Path).expect("the compressed asset is mapped");

	let Snapshot = AssetStat::Fn();

	assert_eq!(Snapshot.Entries, 2);

	assert_eq!(Snapshot.Bytes, 15);

	assert_eq!(Snapshot.BrotliEntries, 1);

	assert_eq!(Snapshot.BrotliBytes, 4);

	AssetInvalidate::Fn(&Plain.Path);

	AssetInvalidate::Fn(&Compressed.Path);

	AssetClear::Fn();
}

#[test]
fn asset_cache_refuses_missing_files_and_maps_empty_ones() {

	let _Guard = Lock.lock().expect("cache lock");

	let Missing = std::env::temp_dir().join(format!(
		"Cache-Asset-Missing-{}-{}",

		std::process::id(),

		u128::from(std::time::UNIX_EPOCH.elapsed().unwrap().as_nanos())
	));

	assert!(LoadOrInsert::Fn(&Missing).is_err());

	let Empty = Temp::New("empty", b"");

	let Entry = LoadOrInsert::Fn(&Empty.Path).expect("an empty file maps");

	assert_eq!(Entry.Length, 0);

	assert!(Entry.AsSlice().is_empty());

	assert_eq!(Entry.Mime, "application/octet-stream");

	AssetInvalidate::Fn(&Empty.Path);
}

#[test]
fn asset_cache_ignores_invalid_or_zero_budget() {

	let _Guard = Lock.lock().expect("cache lock");

	AssetClear::Fn();

	let _Budget = BudgetEnv;

	let First = Temp::New("budget-bad-a.txt", b"0123456789");

	let Second = Temp::New("budget-bad-b.txt", b"abcdefghij");

	// SAFETY: every test that reads or writes this variable holds `Lock`.
	unsafe {
		std::env::set_var("LAND_ASSET_CACHE_MAX_BYTES", "not-a-number");
	}

	LoadOrInsert::Fn(&First.Path).expect("the first asset is mapped");

	// SAFETY: every test that reads or writes this variable holds `Lock`.
	unsafe {
		std::env::set_var("LAND_ASSET_CACHE_MAX_BYTES", "0");
	}

	LoadOrInsert::Fn(&Second.Path).expect("the second asset is mapped");

	let Map = crate::AssetMemoryMap::Map::Fn();

	let Map = Map.read().expect("cache lock");

	assert!(
		Map.contains_key(&First.Path),

		"an invalid budget keeps the default"
	);

	assert!(Map.contains_key(&Second.Path), "a zero budget keeps the default");

	drop(Map);

	AssetClear::Fn();
}

#[test]
fn path_canon_clear_empties_the_cache() {

	let _Guard = Lock.lock().expect("cache lock");

	PathClear::Fn();

	crate::PathCanon::Cache::Static.run_pending_tasks();

	assert_eq!(Stat::Fn().Entries, 0, "clear leaves no entries");

	let File = Temp::New("canon-clear.txt", b"x");

	let First = Canonicalize::Fn(&File.Path).expect("the path resolves");

	assert!(Stat::Fn().Entries >= 1);

	PathClear::Fn();

	assert_eq!(Stat::Fn().Entries, 0, "clear drops the cached path");

	let Second =
		Canonicalize::Fn(&File.Path).expect("the path re-resolves after clear");

	assert_eq!(First, Second);

	PathClear::Fn();
}

#[test]
fn asset_cache_map_insert_owns_budget_eviction() {

	let _Guard = Lock.lock().expect("cache lock");

	AssetClear::Fn();

	let _Budget = BudgetEnv;

	// Both entries fit under the default budget.
	let First = Temp::New("map-owner-a.txt", b"0123456789");

	let Second = Temp::New("map-owner-b.txt", b"abcdefghij");

	let _FirstEntry =
		LoadOrInsert::Fn(&First.Path).expect("the first asset is mapped");

	let SecondEntry =
		LoadOrInsert::Fn(&Second.Path).expect("the second asset is mapped");

	// Tighten the budget and re-insert through Map::Insert. The map itself
	// must evict the older entry under its own write lock.
	// SAFETY: every test that reads or writes this variable holds `Lock`.
	unsafe {
		std::env::set_var("LAND_ASSET_CACHE_MAX_BYTES", "10");
	}

	assert!(
		crate::AssetMemoryMap::Map::Insert(&Second.Path, SecondEntry).is_some(),

		"re-inserting returns the entry it replaced"
	);

	let Map = crate::AssetMemoryMap::Map::Fn();

	let Map = Map.read().expect("cache lock");

	assert!(
		!Map.contains_key(&First.Path),

		"Map::Insert evicts the least-recently-used entry over budget"
	);

	assert!(
		Map.contains_key(&Second.Path),

		"Map::Insert keeps the key it inserted"
	);

	drop(Map);

	AssetClear::Fn();
}

#[test]
fn asset_cache_weak_etag_compares_ignoring_the_weak_prefix() {

	let _Guard = Lock.lock().expect("cache lock");

	let File = Temp::New("asset-weak-etag.txt", b"abc");

	let Mapped = LoadOrInsert::Fn(&File.Path).expect("the file is mapped");

	assert!(Mapped.ETag.starts_with("W/\""));

	assert!(Mapped.MatchesWeakETag(&Mapped.ETag));

	let StrongForm = Mapped.ETag.strip_prefix("W/").expect("weak prefix");

	assert!(
		Mapped.MatchesWeakETag(StrongForm),

		"weak comparison ignores the W/ prefix on either side"
	);

	let Other =
		crate::AssetMemoryMap::Entry::Struct::WeakETag(0, Mapped.Length);

	assert!(
		!Mapped.MatchesWeakETag(&Other),

		"a different digest never matches"
	);

	AssetInvalidate::Fn(&File.Path);
}

#[test]
fn spawn_diagnostic_logger_degrades_without_a_runtime() {

	SpawnDiagnosticLogger::Fn();

	let Runtime = tokio::runtime::Builder::new_current_thread()
		.enable_time()
		.build()
		.expect("a current-thread runtime builds");

	Runtime.block_on(async {
		SpawnDiagnosticLogger::Fn();
	});
}
