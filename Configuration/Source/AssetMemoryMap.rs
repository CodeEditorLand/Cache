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
//! - Eviction is least-recently-used by use tick when the total mapped bytes
//!   exceed `LAND_ASSET_CACHE_MAX_BYTES` (default 256 MiB); `Clear` and
//!   `Invalidate` still drop entries explicitly.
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
