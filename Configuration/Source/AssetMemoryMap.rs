//! # Cache::AssetMemoryMap: memory-mapped asset cache
//!
//! ## Contract
//!
//! - Declares the children `CacheStat`, `Clear`, `Entry`, `Invalidate`,
//!   `LoadOrInsert`, `Stat`, `Map` and `MIMEFromExtension`.
//! - `MUST` serve assets as borrowed file-backed `memmap2::Mmap` pages, each
//!   with an optional `<File>.br` sibling.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own the cache.
//! - No eviction policy: entries stay for the process lifetime until
//!   `Invalidate` or `Clear` removes them.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod CacheStat;

pub mod Clear;

pub mod Entry;

pub mod Invalidate;

pub mod LoadOrInsert;

pub mod Stat;

pub mod Map;

pub mod MIMEFromExtension;
