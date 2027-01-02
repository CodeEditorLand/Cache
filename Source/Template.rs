//! # Template: the Element index card for Cache
//!
//! ## Contract
//!
//! - `Emoji: &str`: the emoji the index card leads with (`📦`).
//! - `Template(Model: &Model) -> impl View + use<'_>`: renders `<Emoji>
//!   [**<Name>**](<URL>)` with Topcoat's `view!`.
//! - `MUST` take the name and URL from
//!   `TemplateCore::Model::TemplateCoreModelRow`, never from literals in this
//!   file.
//! - `MUST` keep the literal pieces HTML-inert; interpolated values are escaped
//!   by Topcoat.
//!
//! ## Limits
//!
//! - Renders markup only: `Maintain Template` collects this file through
//!   `Grammar::Template!`; it does not write `Land/Element/README.md` itself.

/// The emoji this Element's index card leads with.
pub const Emoji: &str = "📦";

/// Render this Element's index card through the shared `TemplateCore::Card::Fn`.
pub fn Template(Model: &Model) -> impl View + use<'_> {
	::TemplateCore::Card::Fn(Emoji, Model)
}

use topcoat::view::View;
use ::TemplateCore::Model::TemplateCoreModelRow as Model;
