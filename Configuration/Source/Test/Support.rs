//! # Cache::Test::Support: shared cache test fixtures
//!
//! ## Contract
//!
//! - `Schema index`: declares `BudgetEnv`, `Lock`, `Temp`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

pub mod BudgetEnv;

pub mod Lock;

pub mod Temp;
