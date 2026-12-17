//! # Cache::Library: Cache Element crate root
//!
//! ## What this is
//!
//! Process-wide caching primitives shared by the Tauri host and other Land
//! embedders: `AssetMemoryMap` (file-backed mmap cache for bundled static
//! assets, with optional `<file>.br` siblings) and `PathCanon` (canonical-path
//! cache with 60 s idle TTL); declares `Template`, `Assembly`, `PathCanon` and
//! the test module, and carries the crate-root lint allows.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a declaration file; consumers keep working
//!   with either cache disabled.
//! Schema index: this file declares its children and holds no definition of its
//! own.

#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables,
	unused_assignments,
	clippy::single_match
)]

#[macro_use]
pub mod Template;

pub mod AssetMemoryMap;

pub mod Assembly;

pub mod PathCanon;

#[cfg(test)]
mod Test;
