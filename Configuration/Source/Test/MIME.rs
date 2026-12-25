//! # Cache::Test::MIME: MIME mapping tests
//!
//! ## Contract
//!
//! - `Schema index`: declares `MIMETypesAreMappedAndUnknownFallsBack`,
//!   `MIMETypesCoverTheTableAndIgnoreExtensionCase`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

pub mod MIMETypesAreMappedAndUnknownFallsBack;

pub mod MIMETypesCoverTheTableAndIgnoreExtensionCase;
