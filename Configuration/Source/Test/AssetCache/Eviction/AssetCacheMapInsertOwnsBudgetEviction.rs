//! # Cache::Test::AssetCache::Eviction::AssetCacheMapInsertOwnsBudgetEviction: the asset cache map insert owns budget eviction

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
		crate::AssetMemoryMap::Map::Insert::Fn(&Second.Path, SecondEntry).is_some(),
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
