//! # Cache::PathCanon: process-wide canonical-path cache
//!
//! ## What this is
//!
//! Process-wide canonical-path cache keyed by lexical input path: values are
//! `dunce::canonicalize` results, hits skip the syscall, misses run and cache
//! it, with `time_to_idle = 60s` reset on access; collapses repeats from
//! fs-scope gates (extension manifests, workbench JS imports, git-extension
//! scope checks, `vscode-file://` requests), saving ~150 ms on boot.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a declaration file; the children
//!   (`CacheStat`, `Canonicalize`, `CanonicalizeUncached`, `Clear`,
//!   `Invalidate`, `SpawnDiagnosticLogger`, `Stat`, `Cache`) own the cache.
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
