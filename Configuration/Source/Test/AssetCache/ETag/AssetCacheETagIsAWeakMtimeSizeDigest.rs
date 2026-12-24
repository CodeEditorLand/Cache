//! # Cache::Test::AssetCache::ETag::AssetCacheETagIsAWeakMtimeSizeDigest: the asset cache ETag is a weak mtime-size digest

use crate::AssetMemoryMap::{
	Invalidate as AssetInvalidate,
	LoadOrInsert,
};

use super::super::super::Support::Lock::Lock;

use super::super::super::Support::Temp::Struct as Temp;

#[test]
fn Fn() {
	let _Guard = Lock.lock().expect("cache lock");

	let File = Temp::New("asset-etag.txt", b"abc");

	let Expected = format!(
		"W/\"{:x}-{:x}\"",
		(std::fs::metadata(&File.Path)
			.expect("metadata")
			.modified()
			.expect("mtime")
			.duration_since(std::time::UNIX_EPOCH)
			.expect("mtime after epoch")
			.as_millis() as u64),
		3u64
	);

	assert_eq!(
		LoadOrInsert::Fn(&File.Path).expect("the file is mapped").ETag,
		Expected
	);

	AssetInvalidate::Fn(&File.Path);

	std::fs::write(&File.Path, b"abcdef").expect("the file is rewritten");

	let Second =
		LoadOrInsert::Fn(&File.Path).expect("the rewritten file is mapped");

	assert_ne!(Second.ETag, Expected);

	assert!(Second.ETag.ends_with("-6\""), "{}", Second.ETag);

	AssetInvalidate::Fn(&File.Path);
}
