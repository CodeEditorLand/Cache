//! # Cache::Test::AssetCache::Entry::AssetCacheBorrowsFileAndBrotliSlices: the asset cache borrows file and brotli slices

use std::path::PathBuf;

use crate::AssetMemoryMap::{
	Clear as AssetClear,
	Invalidate as AssetInvalidate,
	LoadOrInsert,
};

use super::super::super::Support::Lock::Lock;

use super::super::super::Support::Temp::Struct as Temp;

#[test]
fn Fn() {
	let _Guard = Lock.lock().expect("cache lock");

	let File = Temp::New("asset-slice.txt", b"hello world");

	let mut Brotli = File.Path.as_os_str().to_owned();

	Brotli.push(".br");

	std::fs::write(PathBuf::from(&Brotli), b"br-bytes")
		.expect("the brotli sibling is written");

	let Entry = LoadOrInsert::Fn(&File.Path).expect("the file is mapped");

	assert_eq!(Entry.AsSlice(), b"hello world");

	assert_eq!(Entry.Mime, "text/plain; charset=utf-8");

	assert_eq!(Entry.BrotliLength(), Some(8));

	assert_eq!(Entry.AsBrotliSlice(), Some(&b"br-bytes"[..]));

	assert!(
		LoadOrInsert::Fn(&File.Path)
			.expect("the entry is reused")
			.LastUsedTick()
			> Entry.LastUsedTick(),
		"a hit advances the use tick"
	);

	AssetInvalidate::Fn(&File.Path);

	AssetClear::Fn();
}
