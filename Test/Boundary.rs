//! # Cache::Test::Boundary: product-plane boundary gate tests
//!
//! ## Contract
//!
//! - `Scan_Text_Ignores_Comments_And_Names_Code_Hits`: proves `//` comments are
//!   not facts and code hits are line-numbered.
//! - `Scan_Text_Keeps_Code_After_A_Comment_Marker_In_A_String`: proves `//`
//!   inside a string or char literal does not hide later code tokens.
//! - `Deps_Of_Reports_Only_Forbidden_Product_Dependencies`: proves the manifest
//!   scan reports forbidden crates in the three dependency sections and ignores
//!   product crates.
//! - `Deps_Of_Reports_Subtables_Dotted_Keys_And_Target_Sections`: proves
//!   `[dependencies.Water]`, `Water.workspace = true` and target-specific
//!   tables are reported.
//! - `Facades_Of_Reports_Pub_Use_Lines`: proves `pub use` lines are reported
//!   and `//` comments are not.
//! - `Report_Scans_Root_Source_For_Research_Files`: proves a `Keys.rs` under
//!   the crate-root `Source` directory is reported and fails the gate.
//! - `Current_Tree_Reports_Boundary_State`: proves the live Cache tree has no
//!   forbidden references, research files, forbidden dependencies, local
//!   ledgers or facades, `Silent == 0`, `Plane_Declared`, and `Check` passes
//!   with the exact counts.
//!
//! ## Limits
//!
//! - Scans text, not a Rust AST; `//` comments outside string and char literals
//!   are stripped.
//! - Cache has no generated tree, so the gate does not read Water ledgers.

#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables,
	unused_mut
)]

use std::path::Path;

use Cache::Boundary::{self, Deps_Of, Facades_Of, Scan_Text};

#[test]
fn Scan_Text_Ignores_Comments_And_Names_Code_Hits() {
	let Text = "// Policy.json in a comment\nlet a = \"Schema.json\";\nlet b = load(\"Keys.json\");\nlet c = \"Protocol.json\";\n";

	assert_eq!(
		Scan_Text(Text),
		vec![(2, "Schema.json"), (3, "Keys.json"), (4, "Protocol.json"),]
	);
}

#[test]
fn Scan_Text_Keeps_Code_After_A_Comment_Marker_In_A_String() {
	let Text = "let url = \"https://example.test/\"; let key = \"Keys.json\";\nlet path = \"Policy.json\"; // Policy.json in a comment\nlet quote = '\"'; let schema = \"Schema.json\";\n";

	assert_eq!(
		Scan_Text(Text),
		vec![(1, "Keys.json"), (2, "Policy.json"), (3, "Schema.json"),]
	);
}

#[test]
fn Deps_Of_Reports_Only_Forbidden_Product_Dependencies() {
	let Manifest = "[package]\nname = \"Cache\"\n\n[dependencies]\nCommon = { workspace = true }\nWater = { workspace = true }\n\n[build-dependencies]\nConnective = { workspace = true }\n\n[dev-dependencies]\nSchema = { workspace = true }\n";

	assert_eq!(
		Deps_Of(Manifest),
		vec![
			"[dependencies]:Water".to_string(),
			"[dev-dependencies]:Schema".to_string(),
		]
	);
}

#[test]
fn Deps_Of_Reports_Subtables_Dotted_Keys_And_Target_Sections() {

	let Manifest = "[package]\nname = \"Cache\"\n\n[dependencies]\nStore = { workspace = true }\nWater.workspace = true\n\n[dependencies.Schema]\nversion = \"1\"\n\n[target.'cfg(unix)'.dev-dependencies]\nPolicy = { workspace = true }\n\n[dev-dependencies.Oracle]\npath = \"../Oracle\"\n";

	assert_eq!(
		Deps_Of(Manifest),

		vec![
			"[dependencies]:Water".to_string(),

			"[dependencies.Schema]:Schema".to_string(),

			"[target.'cfg(unix)'.dev-dependencies]:Policy".to_string(),

			"[dev-dependencies.Oracle]:Oracle".to_string(),
		]
	);
}

#[test]
fn Facades_Of_Reports_Pub_Use_Lines() {

	let Text = "pub use crate::X;\n\tpub use Other::Y as Z;\nuse crate::Q;\n// pub use in comment\n";

	let Hits = Facades_Of(Text);

	assert_eq!(Hits.len(), 2, "{Hits:?}");

	assert_eq!(Hits[0].0, 1);

	assert_eq!(Hits[1].0, 2);
}

#[test]
fn Report_Scans_Root_Source_For_Research_Files() {

	let Root = std::env::temp_dir().join(format!(
		"Cache-Boundary-{}-{}",

		std::process::id(),

		u128::from(std::time::UNIX_EPOCH.elapsed().unwrap().as_nanos())
	));

	std::fs::create_dir_all(Root.join("Configuration/Source"))
		.expect("configuration source dir");

	std::fs::create_dir_all(Root.join("Source")).expect("root source dir");

	std::fs::write(
		Root.join("Cargo.toml"),

		"[package]\nname = \"Cache\"\nversion = \"0.1.0\"\n",
	)
	.expect("manifest");

	std::fs::write(Root.join("README.md"), "Product plane\n").expect("readme");

	std::fs::write(
		Root.join("Configuration/Source/Library.rs"),

		"pub fn Fn() {}\n",
	)
	.expect("library source");

	std::fs::write(Root.join("Source/Keys.rs"), "pub const K:&str = \"\";\n")
		.expect("keys");

	let Summary = Boundary::Report(&Root).expect("report");

	assert_eq!(Summary.Files_Scanned, 1);

	assert!(
		Summary
			.Research_Files
			.iter()
			.any(|Item| Item.ends_with("Source/Keys.rs")),

		"{:?}",

		Summary.Research_Files
	);

	assert!(!Summary.Passed(), "research files fail the gate");

	assert!(Boundary::Check(&Root).is_err());

	std::fs::remove_dir_all(&Root).expect("temporary tree is removed");
}

#[test]
fn Current_Tree_Reports_Boundary_State() {

	let Root = Path::new(env!("CARGO_MANIFEST_DIR"));

	let Summary = Boundary::Report(Root).expect("report");

	assert!(Summary.Files_Scanned > 10, "{}", Summary.Detail());

	assert!(Summary.Forbidden_Refs.is_empty(), "{:?}", Summary.Forbidden_Refs);

	assert!(Summary.Research_Files.is_empty(), "{:?}", Summary.Research_Files);

	assert!(Summary.Research_Deps.is_empty(), "{:?}", Summary.Research_Deps);

	assert!(Summary.Local_Ledgers.is_empty(), "{:?}", Summary.Local_Ledgers);

	assert!(Summary.Facades.is_empty(), "{:?}", Summary.Facades);

	assert_eq!(Summary.Silent, 0, "silent nulls");

	assert!(Summary.Plane_Declared, "README must declare the Product plane");

	assert!(Summary.Passed(), "{}", Summary.Detail());

	let Detail = Boundary::Check(Root).expect("boundary gate passes");

	assert!(Detail.contains("forbidden refs 0 files 0 deps 0"), "{Detail}");

	assert!(Detail.contains("facades 0"), "{Detail}");

	assert!(Detail.contains("silent 0"), "{Detail}");

	assert!(Detail.contains("plane true"), "{Detail}");
}
