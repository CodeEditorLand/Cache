//! # Cache::Test::AssetCache::Entry::AssetCacheClearDropsEveryEntry: clearing the asset cache drops every entry

use crate::AssetMemoryMap::{
	Clear as AssetClear,
	LoadOrInsert,
};

use super::super::super::Support::Lock::Lock;

use super::super::super::Support::Temp::Struct as Temp;

#[test]
fn Fn() {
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
