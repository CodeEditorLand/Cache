//! # Cache::Assembly: the Cache Element's Composite assembly
//!
//! ## Contract
//!
//! - Declares the `Composite::Material::Assembly::MaterialAssembly` for Cache
//!   through `Compositional::Element_Assembly!`: materials `AssetMemoryMap` and
//!   `PathCanon`, required provider `clock`, provided keys `asset-map` and
//!   `path-canon`.
//! - `MUST` name every material with a `Division`, an `Operation` and its input
//!   and output fields.
//! - Refuses a material whose `Operation` is outside its `Division`, an unnamed
//!   material or a duplicate key when the assembly graph folds (mechanism:
//!   `Compositional::Element_Assembly!` validation).
//!
//! ## Limits
//!
//! - Holds no definition of its own: this file only names the declaration the
//!   backplane folds and validates.

Compositional::Element_Assembly! {
	Name: "Cache",

	Materials: [
		("AssetMemoryMap", Archive, "Store", "path", "bytes"),

		("PathCanon", Archive, "Index", "path", "path")
	],

	Requires: ["clock"],

	Provides: ["asset-map", "path-canon"],
}
