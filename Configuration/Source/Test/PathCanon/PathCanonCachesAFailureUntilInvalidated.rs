//! # Cache::Test::PathCanon::PathCanonCachesAFailureUntilInvalidated: the path cache caches a failure until invalidated

#[test]
fn Fn() {

	let _Guard = Lock.lock().expect("cache lock");

	PathClear::Fn();

	let Missing = std::env::temp_dir().join(format!(
		"Cache-Negative-{}-{}",

		std::process::id(),

		u128::from(std::time::UNIX_EPOCH.elapsed().unwrap().as_nanos())
	));

	assert!(Canonicalize::Fn(&Missing).is_err());

	std::fs::write(&Missing, b"x")
		.expect("the path is created after the failure");

	// The remembered failure keeps the path refused even though it now exists.
	assert!(
		Canonicalize::Fn(&Missing).is_err(),

		"a cached failure is reused on the next lookup"
	);

	// The uncached path sees the new file, proving the refusal came from cache.
	assert!(CanonicalizeUncached::Fn(&Missing).is_ok());

	PathInvalidate::Fn(&Missing);

	assert!(
		Canonicalize::Fn(&Missing).is_ok(),

		"invalidation drops the remembered failure"
	);

	let _ = std::fs::remove_file(&Missing);

	PathClear::Fn();
}

use crate::PathCanon::{
	Canonicalize,
	CanonicalizeUncached,
	Clear as PathClear,
	Invalidate as PathInvalidate,
};

use super::super::Support::Lock::Lock;
