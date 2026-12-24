//! # Cache::Test::PathCanon::PathCanonClearEmptiesTheCache: clearing the path cache empties it

use crate::PathCanon::{
	Canonicalize,
	Clear as PathClear,
	Stat,
};

use super::super::Support::Lock::Lock;

use super::super::Support::Temp::Struct as Temp;

#[test]
fn Fn() {
	let _Guard = Lock.lock().expect("cache lock");

	PathClear::Fn();

	crate::PathCanon::Cache::Static.run_pending_tasks();

	assert_eq!(Stat::Fn().Entries, 0, "clear leaves no entries");

	let File = Temp::New("canon-clear.txt", b"x");

	let First = Canonicalize::Fn(&File.Path).expect("the path resolves");

	assert!(Stat::Fn().Entries >= 1);

	PathClear::Fn();

	assert_eq!(Stat::Fn().Entries, 0, "clear drops the cached path");

	assert_eq!(
		First,
		Canonicalize::Fn(&File.Path).expect("the path re-resolves after clear")
	);

	PathClear::Fn();
}
