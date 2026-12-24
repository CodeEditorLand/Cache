//! # Cache::Test::AssetCache::Entry::AssetCacheRefusesMissingFilesAndMapsEmptyOnes: the asset cache refuses missing files and maps empty ones

#[test]
fn Fn() {
	let _Guard = Lock.lock().expect("cache lock");

	assert!(
		LoadOrInsert::Fn(&std::env::temp_dir().join(format!(
			"Cache-Asset-Missing-{}-{}",
			std::process::id(),
			u128::from(std::time::UNIX_EPOCH.elapsed().unwrap().as_nanos())
		)))
		.is_err()
	);

	let Empty = Temp::New("empty", b"");

	let Entry = LoadOrInsert::Fn(&Empty.Path).expect("an empty file maps");

	assert_eq!(Entry.Length, 0);

	assert!(Entry.AsSlice().is_empty());

	assert_eq!(Entry.Mime, "application/octet-stream");

	AssetInvalidate::Fn(&Empty.Path);
}

use crate::AssetMemoryMap::{
	Invalidate as AssetInvalidate,
	LoadOrInsert,
};

use super::super::super::Support::Lock::Lock;

use super::super::super::Support::Temp::Struct as Temp;
