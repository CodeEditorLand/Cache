//! # Cache::Template: Cache's local lexeme
//!
//! ## Contract
//!
//! - `L! { local C }`: binds Cache's local `C` lexeme to the shared Factory
//!   lexicon.
//! - `MUST NOT` declare crate-specific shapes.
//!
//! ## Limits
//!
//! - Unknown lexemes fall through to the shared Factory lexicon; this file adds
//!   no matching rules.

L! {
	local C
}

use Lexeme::L;
