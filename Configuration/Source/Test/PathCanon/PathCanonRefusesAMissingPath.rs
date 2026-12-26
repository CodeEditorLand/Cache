//! # Cache::Test::PathCanon::PathCanonRefusesAMissingPath: the path cache refuses a missing path

#[test]
fn Fn() {

	let _Guard = Lock.lock().expect("cache lock");

	let Missing = std::env::temp_dir().join(format!(
		"Cache-Missing-{}-{}",

		std::process::id(),

		u128::from(std::time::UNIX_EPOCH.elapsed().unwrap().as_nanos())
	));

	assert!(Canonicalize::Fn(&Missing).is_err());

	assert!(CanonicalizeUncached::Fn(&Missing).is_err());

	PathClear::Fn();
}

use crate::PathCanon::{
	Canonicalize,
	CanonicalizeUncached,
	Clear as PathClear,
};

use super::super::Support::Lock::Lock;
