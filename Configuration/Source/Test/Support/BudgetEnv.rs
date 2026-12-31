//! # Cache::Test::Support::BudgetEnv: restores the asset-cache budget environment variable on drop

/// Restores the asset-cache budget environment variable on drop.
pub(crate) struct BudgetEnvironment;

pub mod ImplDrop;
