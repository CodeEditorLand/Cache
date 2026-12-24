//! # Cache::Test::PathCanon: path canonicalization cache tests
//!
//! ## Contract
//!
//! - `Schema index`: declares `PathCanonCachesAFailureUntilInvalidated`,
//!   `PathCanonCachesTheCanonicalForm`, `PathCanonClearEmptiesTheCache`,
//!   `PathCanonRefusesAMissingPath`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

pub mod PathCanonCachesAFailureUntilInvalidated;

pub mod PathCanonCachesTheCanonicalForm;

pub mod PathCanonClearEmptiesTheCache;

pub mod PathCanonRefusesAMissingPath;
