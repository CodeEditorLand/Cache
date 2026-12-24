//! # Cache::Test::AssetCache::Eviction::AssetCacheIgnoresInvalidOrZeroBudget: the asset cache ignores an invalid or zero budget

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
