//! # Cache::AssetMemoryMap: memory-mapped asset cache
//!
//! ## What this is
//!
//! `DashMap`-backed `memmap2::Mmap` cache for bundled static assets served via
//! `vscode-file://`, `tauri://` and `land://` (borrowed file-backed pages, no
//! `Vec<u8>` copy); each entry picks up an optional `<file>.br` sibling served
//! with `Content-Encoding: br`; reads are wait-free, first-load races lock one
//! shard, no eviction (~80 MB bound).
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a declaration file; the children
//!   (`CacheStat`, `Clear`, `Entry`, `Invalidate`, `LoadOrInsert`, `Stat`,
//!   `Map`, `MIMEFromExtension`) own the cache.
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
