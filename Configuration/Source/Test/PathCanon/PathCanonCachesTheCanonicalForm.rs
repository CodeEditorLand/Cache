//! # Cache::Test::PathCanon::PathCanonCachesTheCanonicalForm: the path cache caches the canonical form

#[test]
fn Fn() {
	let _Guard = Lock.lock().expect("cache lock");

	let File = Temp::New("canon.txt", b"x");

	let First = Canonicalize::Fn(&File.Path).expect("the path resolves");

	assert_eq!(
		First,
		Canonicalize::Fn(&File.Path).expect("the path resolves again")
	);

	assert_eq!(
		First,
		CanonicalizeUncached::Fn(&File.Path).expect("uncached resolves too")
	);

	crate::PathCanon::Cache::Static.run_pending_tasks();

	assert!(Stat::Fn().Entries >= 1);

	PathInvalidate::Fn(&File.Path);

	assert_eq!(
		First,
		Canonicalize::Fn(&File.Path).expect("the path re-resolves")
	);
}

use crate::PathCanon::{
	Canonicalize,
	CanonicalizeUncached,
	Invalidate as PathInvalidate,
	Stat,
};

use super::super::Support::Lock::Lock;

use super::super::Support::Temp::Struct as Temp;
