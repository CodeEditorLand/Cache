//! # Cache::Test::AssetCache::Entry::AssetCacheStatCountsEntriesAndBrotliBytes: the asset cache stat counts entries and brotli bytes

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

	assert!(Snapshot.Validate().is_ok());

	assert_eq!(Snapshot.NoticeID, "Cache.AssetMemoryMap");

	assert_eq!(Snapshot.Body.Entries, 2);

	assert_eq!(Snapshot.Body.Bytes, 15);

	assert_eq!(Snapshot.Body.BrotliEntries, 1);

	assert_eq!(Snapshot.Body.BrotliBytes, 4);

	assert_eq!(Snapshot.Measure.Count.Value(), 2);

	assert_eq!(Snapshot.Measure.Weight.Value(), 15);

	AssetInvalidate::Fn(&Plain.Path);

	AssetInvalidate::Fn(&Compressed.Path);

	AssetClear::Fn();
}

use std::path::PathBuf;

use crate::AssetMemoryMap::{
	Clear as AssetClear,
	Invalidate as AssetInvalidate,
	LoadOrInsert,
	Stat as AssetStat,
};

use super::super::super::Support::{Lock::Lock, Temp::SupportTemp as Temp};
