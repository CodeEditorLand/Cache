//! # Cache::Test::Support::BudgetEnv::ImplDrop: removes the budget override so later tests see the default

impl Drop for super::BudgetEnvironment {

	/// Removes the budget override so later tests see the default.
	fn drop(&mut self) {
		// SAFETY: every test that reads or writes this variable holds `Lock`.
		unsafe {
			std::env::remove_var("LAND_ASSET_CACHE_MAX_BYTES");
		}
	}
}
