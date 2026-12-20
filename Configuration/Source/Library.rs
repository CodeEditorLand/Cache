//! # Cache::Library: Cache Element crate root
//!
//! ## Contract
//!
//! - Declares `Template`, `AssetMemoryMap`, `Assembly` and `PathCanon`, plus
//!   the `cfg(test)` `Test` module.
//! - `MUST` carry the crate-root lint allows for PascalCase identifiers and the
//!   single-match style.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; consumers keep working with
//!   either cache disabled.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables,
	unused_assignments,
	unused_mut,
	clippy::single_match,
	clippy::collapsible_match,
	clippy::match_like_matches_macro,
	clippy::needless_match,
	clippy::question_mark,
	clippy::tabs_in_doc_comments,
	clippy::unnecessary_lazy_evaluations
)]

#[macro_use]
pub mod Template;

pub mod AssetMemoryMap;

pub mod Assembly;

/// The product-plane boundary gate.
pub mod Boundary;

pub mod PathCanon;

#[cfg(test)]
mod Test;
