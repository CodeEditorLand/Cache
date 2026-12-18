//! # Cache::Assembly: the Cache Element's Composite assembly
//!
//! ## What this is
//!
//! The `Composite::Assembly` for Cache: the materials it implements, the
//! provider keys it requires and the keys it provides.
//!
//! ## Why it exists
//!
//! Every Element is an assembly over Materials. Naming them here lets the
//! backplane fold Cache into the same graph as every other Element.
//!
//! ## What it refuses
//!
//! - A material whose Operation is outside its Division.
//! - An assembly with an unnamed material or a duplicate key.

Connective::Element_Assembly! {
	Name: "Cache",

	Materials: [
		("AssetMemoryMap", Archive, "Store", "path", "bytes"),

		("PathCanon", Archive, "Index", "path", "path")
	],

	Requires: ["clock"],

	Provides: ["asset-map", "path-canon"],
}
