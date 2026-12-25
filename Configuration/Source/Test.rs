//! # Cache::Test: tests for the two process-wide caches
//!
//! ## Contract
//!
//! - `MUST` hold the shared `Support::Lock` in every test that touches a global
//!   cache, because `AssetMemoryMap` and `PathCanon` are process-wide.
//! - `MUST` remove every temporary file through `Support::Temp`'s `Drop` impl.
//! - Refuses a regression in MIME fallback or extension case, entry reuse,
//!   clear, cache hit, invalidation, negative caching, brotli-inclusive
//!   eviction, LRU ordering, map-owned budget eviction, stat totals, weak ETag
//!   derivation and comparison, slice reads, empty/missing assets, budget
//!   parsing, path clear or diagnostic-logger runtime handling when an
//!   assertion fails (mechanism: `assert!`/`assert_eq!`).
//!
//! ## Limits
//!
//! - The pure `MIMEFromExtension` test takes no lock and creates no file.
//! - Tests run in one process against the real global caches; the lock orders
//!   the cache-touching tests, nothing more.
//!
//! Schema index: this file declares the semantic category routers `AssetCache`,
//! `Diagnostic`, `MIME` and `PathCanon`, plus `Support`, and holds no test of
//! its own.

mod AssetCache;

mod Diagnostic;

mod MIME;

mod PathCanon;

mod Support;
