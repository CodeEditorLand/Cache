//! # Cache::Test::AssetCache::Eviction::AssetCacheEvictionCountsBrotliBytes: asset cache eviction counts brotli bytes

use std::path::PathBuf;

use crate::AssetMemoryMap::{
	Clear as AssetClear,
	LoadOrInsert,
};

use super::super::super::Support::BudgetEnv::Struct as BudgetEnv;

use super::super::super::Support::Lock::Lock;

use super::super::super::Support::Temp::Struct as Temp;

#[test]
fn Fn() {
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
