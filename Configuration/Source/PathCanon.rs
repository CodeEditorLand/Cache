//! # Cache::PathCanon: process-wide canonical-path cache
//!
//! ## Contract
//!
//! - Declares `CacheStat`, `Canonicalize`, `CanonicalizeUncached`, `Clear`,
//!   `Invalidate`, `SpawnDiagnosticLogger`, `Stat` and the crate-private
//!   `Cache`.
//! - `MUST` key the cache by lexical input path, store `dunce::canonicalize`
//!   results (including remembered failures) and expire entries after 60 s
//!   idle.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own the cache.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod CacheStat;

pub mod Canonicalize;

pub mod CanonicalizeUncached;

pub mod Clear;

pub mod Invalidate;

pub mod SpawnDiagnosticLogger;

pub mod Stat;

pub(crate) mod Cache;
