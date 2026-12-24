//! # Cache::Test::AssetCache::Eviction::AssetCacheEvictsTheLeastRecentlyUsedEntry: the asset cache evicts the least recently used entry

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
