//! # Cache::Test::Support::Lock: one lock for every test that reads or writes a global cache

use std::sync::Mutex;

/// One lock for every test that reads or writes a global cache.
pub(crate) static Lock:Mutex<()> = Mutex::new(());
