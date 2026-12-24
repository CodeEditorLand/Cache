//! # Cache::Test::Mime: MIME mapping tests
//!
//! ## Contract
//!
//! - `Schema index`: declares `MimeTypesAreMappedAndUnknownFallsBack`,
//!   `MimeTypesCoverTheTableAndIgnoreExtensionCase`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

pub mod MimeTypesAreMappedAndUnknownFallsBack;

pub mod MimeTypesCoverTheTableAndIgnoreExtensionCase;
