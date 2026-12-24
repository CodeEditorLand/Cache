//! # Cache::Test::AssetCache::ETag::AssetCacheWeakETagComparesIgnoringTheWeakPrefix: the asset cache weak ETag comparison ignores the weak prefix

#[test]
fn Fn() {
	let _Guard = Lock.lock().expect("cache lock");

	let File = Temp::New("asset-weak-etag.txt", b"abc");

	let Mapped = LoadOrInsert::Fn(&File.Path).expect("the file is mapped");

	assert!(Mapped.ETag.starts_with("W/\""));

	assert!(Mapped.MatchesWeakETag(&Mapped.ETag));

	let StrongForm = Mapped.ETag.strip_prefix("W/").expect("weak prefix");

	assert!(
		Mapped.MatchesWeakETag(StrongForm),
		"weak comparison ignores the W/ prefix on either side"
	);

	let Other =
		crate::AssetMemoryMap::Entry::Struct::WeakETag(0, Mapped.Length);

	assert!(
		!Mapped.MatchesWeakETag(&Other),
		"a different digest never matches"
	);

	AssetInvalidate::Fn(&File.Path);
}

use crate::AssetMemoryMap::{
	Invalidate as AssetInvalidate,
	LoadOrInsert,
};

use super::super::super::Support::Lock::Lock;

use super::super::super::Support::Temp::Struct as Temp;
