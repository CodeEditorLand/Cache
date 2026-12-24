//! # Cache::Test::AssetCache::Entry::AssetCacheMapsAFileAndReusesTheEntry: the asset cache maps a file and reuses the entry

#[test]
fn Fn() {
	let _Guard = Lock.lock().expect("cache lock");

	let File = Temp::New("asset.js", b"console.log(1);\n");

	let First = LoadOrInsert::Fn(&File.Path).expect("the file is mapped");

	assert_eq!(First.Length, 16);

	assert_eq!(First.Mime, "application/javascript; charset=utf-8");

	assert!(First.ETag.starts_with("W/\""));

	assert!(First.Brotli.is_none());

	assert!(std::sync::Arc::ptr_eq(
		&First,
		&LoadOrInsert::Fn(&File.Path).expect("the entry is reused")
	));

	assert!(AssetInvalidate::Fn(&File.Path).is_some());

	assert!(AssetInvalidate::Fn(&File.Path).is_none());
}

use crate::AssetMemoryMap::{
	Invalidate as AssetInvalidate,
	LoadOrInsert,
};

use super::super::super::Support::Lock::Lock;

use super::super::super::Support::Temp::Struct as Temp;
