//! # Cache::Test::AssetCache::Entry::AssetCacheStatCountsEntriesAndBrotliBytes: the asset cache stat counts entries and brotli bytes

use std::path::PathBuf;

use crate::AssetMemoryMap::{
	Clear as AssetClear,
	Invalidate as AssetInvalidate,
	LoadOrInsert,
	Stat as AssetStat,
};

use super::super::super::Support::Lock::Lock;

use super::super::super::Support::Temp::Struct as Temp;

#[test]
fn Fn() {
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
