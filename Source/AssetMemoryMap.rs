//! # AssetMemoryMap
//!
//! Memory-mapped asset cache for the bundled workbench (and any other
//! static-disk asset served via `vscode-file://`, `tauri://`, or
//! `land://` scheme handlers).
//!
//! ## Why MemoryMap and not `Vec<u8>`
//!
//! The bundled workbench under
//! `Element/Sky/Target/Static/Application/` ships ~80 MB of `.js`,
//! `.css`, `.svg`, and font assets. Per-request `fs::read` pays a
//! `read(2)` + alloc + memcpy of the full file; a
//! `LRU<String, Vec<u8>>` cache duplicates the kernel page cache.
//! `memmap2::Mmap` hands the webview a borrowed slice of file-backed
//! pages the OS can evict under pressure.
//!
//! ## Brotli sibling
//!
//! Each entry transparently picks up an optional `<file>.br` produced
//! by `Maintain/Build/Brotli/Pre-Bake.ts`. Scheme handlers serve the
//! pre-compressed bytes with `Content-Encoding: br` when the client
//! offers it.
//!
//! ## Concurrency / eviction
//!
//! `DashMap` shards are wait-free for read; first-load races on one
//! shard lock. No eviction today — the bundle is bounded by ~80 MB.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod CacheStats;

pub mod Clear;

pub mod Entry;

pub mod Invalidate;

pub mod LoadOrInsert;

pub mod Stats;

pub mod Map;

pub mod MimeFromExtension;
