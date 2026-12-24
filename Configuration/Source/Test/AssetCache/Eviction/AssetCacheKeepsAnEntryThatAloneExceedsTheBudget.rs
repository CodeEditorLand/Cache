//! # Cache::Test::AssetCache::Eviction::AssetCacheKeepsAnEntryThatAloneExceedsTheBudget: the asset cache keeps an entry that alone exceeds the budget

#[test]
fn Fn() {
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

use crate::AssetMemoryMap::{
	Clear as AssetClear,
	LoadOrInsert,
};

use super::super::super::Support::BudgetEnv::Struct as BudgetEnv;

use super::super::super::Support::Lock::Lock;

use super::super::super::Support::Temp::Struct as Temp;
