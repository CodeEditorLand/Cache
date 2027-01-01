# Cache - Process-Wide Caching Element

[`Cache`][Cache] 📦 is the `Rust` Element that provides the process-wide caching
primitives of the [**Land**][Land] 🏞️ Code Editor: `AssetMemoryMap` for
memory-mapped static assets and `PathCanon` for bounded canonical-path
resolution. It is a library crate with no binary, consumed by
[`Mountain`][Mountain] ⛰️ and available to any [`Land`][Land] 🏞️ embedder.

Refer to [Architecture.md][CacheArch] for the responsibility, boundaries,
components, interfaces and flows. Refer to [DeepDive.md][CacheDeep] for the
implementation paths, invariants and tests.

---

## Table of Contents 📑

1. [Overview](#overview)
2. [Shape](#shape)
3. [Source Map](#source-map)
4. [Boundaries](#boundaries)
5. [Documentation](#documentation)
6. [Related Documentation](#related-documentation)

---

## Overview 📋

[**Cache**][Cache] 📦 remembers work the editor has already done so it is not
repeated. Both caches are additive acceleration layers: disabling either one
leaves behaviour correct, only slower.

- `AssetMemoryMap` maps static files into memory with `memmap2` and returns
  borrowed slices of file-backed pages. Each entry carries the mapped bytes, the
  MIME type, the file size, an optional pre-compressed `.br` sibling mapping, a
  weak ETag and a use tick. [`Mountain`][Mountain] ⛰️'s `vscode-file://` scheme
  handler looks up assets through `LoadOrInsert::Fn` and serves the Brotli
  sibling when the request offers `br`. Mapped bytes are bounded by
  `LAND_ASSET_CACHE_MAX_BYTES` (default 256 MiB), and least-recently-used
  entries are evicted on insertion.
- `PathCanon` stores up to 8 192 path resolutions. Each entry lives for 60
  seconds after its last use. It caches both successful canonical paths and
  remembered failures, so a path created after a failed lookup stays refused
  until the entry expires or is invalidated. `CanonicalizeUncached::Fn` bypasses
  the cache when a fresh answer is required.

[`Cache`][Cache] 📦 is one of the 17 Land Elements. It is a process-wide
library, not a service: it owns no filesystem writes, no network socket and no
telemetry. [`Rest`][Rest] ⛱️ owns the compiled VS Code tree; there is no Output
Element.

---

## Shape 🧭

| Property         | Value                                                                                                                                      |
| ---------------- | ------------------------------------------------------------------------------------------------------------------------------------------ |
| Language         | `Rust` (edition 2024)                                                                                                                      |
| Library target   | [`Cache`][Cache] 📦, rooted at `Configuration/Source/Library.rs`                                                                           |
| Layout           | `Configuration/Source/` for code, `Test/` for integration tests                                                                            |
| Caching backends | `BBTreeMap` + `memmap2` for assets; `moka` for paths                                                                                       |
| Asset cache      | `Map::Fn` returns `&'static RwLock<BBTreeMap<PathBuf, Arc<Entry::AssetMemoryMapEntryRow>>>`; `Map::Insert` enforces the mapped-byte budget |
| Path cache       | `moka::sync::Cache<PathBuf, Result<PathBuf, Failure::CacheFailure>>`; 8 192 capacity, 60-second idle expiry                                |
| Assembly         | `Configuration/Source/Assembly.rs`: materials `AssetMemoryMap` and `PathCanon`, requires `clock`, provides `asset-map` and `path-canon`    |
| Boundary         | `Configuration/Source/Boundary.rs`: product-plane gate delegated to `Common::Boundary`                                                     |
| Build            | `Configuration/Build.rs` emits the package version and build identity through `Identity`                                                   |
| Telemetry        | none; diagnostic lines go through `log` under the `asset-cache` and `path-canon` targets                                                   |
| Tests            | `Test/Assembly.rs`, `Test/Boundary.rs` and the `cfg(test)` `Test` module                                                                   |

Key behaviours in the source:

- **Budgeted asset cache.** `Map::Insert::Fn` inserts an entry and runs
  `EvictOverBudget::Fn` under one write lock. The budget is read from
  `LAND_ASSET_CACHE_MAX_BYTES` on every call. A positive parse wins; otherwise
  `DefaultBudget::Const` (256 MiB) applies. Eviction is least-recently-used by
  use tick across the whole map and counts the main mapping plus any Brotli
  sibling. It never evicts the path just inserted and keeps an entry that alone
  exceeds the budget.
- **Lazy asset loading.** `LoadOrInsert::Fn` touches the use tick on a hit and
  returns the same `Arc`. On a miss it opens the file, reads metadata, derives
  the weak ETag `W/"<mtime-ms-hex>-<size-hex>"`, maps the file and attempts to
  map `<path>.br`. It then computes the MIME type and inserts the entry. A
  missing `.br` sibling is ignored. The file must not be truncated under the
  mapping for its lifetime.
- **Weak validators and MIME.** `Entry::WeakETag` derives the weak validator and
  `Entry::MatchesWeakETag` compares it with RFC 9110 weak comparison, ignoring
  an optional `W/` prefix on either side. `MIMEFromExtension::Fn` is a fixed
  case-insensitive table with a charset for textual formats and
  `application/octet-stream` as the fallback.
- **Occupancy and reset.** `Stat::Fn` returns `CacheStat` snapshots: `Entries`,
  `BrotliEntries`, `Bytes` and `BrotliBytes` for assets, and `Entries` and
  `WeightedSize` for paths. `Invalidate` drops one exact key; `Clear` drops
  every entry. Asset `Clear` collects keys under the write lock and is not
  atomic against concurrent loads. Path `Clear` invalidates every entry without
  synchronously reclaiming memory.
- **Canonical path cache.** `Canonicalize::Fn` returns a cached success,
  rebuilds a cached failure, or runs `dunce::canonicalize` and stores the result
  or the captured failure. `Failure::CacheFailure` keeps only the error kind and
  message; `Capture` and `IntoError` convert to and from `std::io::Error`.
  `CanonicalizeUncached::Fn` calls `dunce::canonicalize` directly.
- **Diagnostic logger.** `SpawnDiagnosticLogger::Fn` logs path-cache statistics
  at `debug` under the `path-canon` target every 30 seconds when a `Tokio`
  runtime is active. Outside a runtime it logs a warning and returns.
- **Assembly and boundary.** `Test/Assembly.rs` runs
  `Compositional::Element_Assembly_Test!(Cache, "Cache")`; `Test/Boundary.rs`
  runs `Common::Boundary_Tests!(Cache)`. The boundary gate refuses as
  `cache_boundary refused: <detail>` and scans text rather than a `Rust` AST.

Land builds each Element as a single Variant through
`Maintain Build --Variant <name>`. [`Cache`][Cache] 📦's unit tests run with
`cargo test -p Cache`. Its assembly and boundary tests run with
`cargo test -p Cache --test Assembly` and `cargo test -p Cache --test Boundary`.

---

## Source Map 🗺️

| Area              | Path                                                                                                         | Role                                                                                                                                           |
| ----------------- | ------------------------------------------------------------------------------------------------------------ | ---------------------------------------------------------------------------------------------------------------------------------------------- |
| Crate root        | `Configuration/Source/Library.rs`                                                                            | Declares `Template`, `AssetMemoryMap`, `Assembly`, `Boundary`, `PathCanon` and the `cfg(test)` `Test` module                                   |
| Asset cache       | `Configuration/Source/AssetMemoryMap.rs` and `Configuration/Source/AssetMemoryMap/`                          | `Map`, `Entry`, `LoadOrInsert`, `CacheStat`, `Stat`, `Invalidate`, `Clear` and `MIMEFromExtension`                                             |
| Asset map         | `Configuration/Source/AssetMemoryMap/Map.rs` and `Configuration/Source/AssetMemoryMap/Map/`                  | `Budget`, `DefaultBudget`, `EntryBytes`, `EvictOverBudget` and `Insert`                                                                        |
| Asset entry       | `Configuration/Source/AssetMemoryMap/Entry.rs` and `Configuration/Source/AssetMemoryMap/Entry/`              | `AsSlice`, `AsBrotliSlice`, `BrotliLength`, `LastUsedTick`, `MatchesWeakETag`, `Touch` and `WeakETag`                                          |
| Path cache        | `Configuration/Source/PathCanon.rs` and `Configuration/Source/PathCanon/`                                    | [`Cache`][Cache] 📦, `Canonicalize`, `CanonicalizeUncached`, `CacheStat`, `Stat`, `Invalidate`, `Clear`, `SpawnDiagnosticLogger` and `Failure` |
| Path failure      | `Configuration/Source/PathCanon/Cache/Failure.rs` and `Configuration/Source/PathCanon/Cache/Failure/`        | `Capture` and `IntoError`                                                                                                                      |
| Assembly          | `Configuration/Source/Assembly.rs`                                                                           | `Compositional::Element_Assembly!` declaration                                                                                                 |
| Boundary          | `Configuration/Source/Boundary.rs` and `Configuration/Source/Boundary/`                                      | `Check`, `Constants`, `Report`, `Scan` and `Summary`                                                                                           |
| Unit tests        | `Configuration/Source/Test.rs` and `Configuration/Source/Test/`                                              | `AssetCache`, `Diagnostic`, `MIME`, `PathCanon` and `Support` test categories                                                                  |
| Integration tests | `Test/Assembly.rs`, `Test/Boundary.rs`                                                                       | Assembly declaration and product-plane boundary tests                                                                                          |
| Build             | `Configuration/Build.rs`                                                                                     | Emits the package version and build identity through `Identity`                                                                                |
| Local lexeme      | `Configuration/Source/Template.rs`                                                                           | Local `C` lexeme                                                                                                                               |
| Index card        | `Source/Template.rs`                                                                                         | Element index card source                                                                                                                      |
| Documentation     | `Documentation/GitHub/Architecture.md`, `Documentation/GitHub/DeepDive.md`, `Documentation/GitHub/README.md` | Architecture, deep dive and this index                                                                                                         |

The generated Rust API documentation is under `Documentation/Rust/doc/`.

---

## Boundaries 🚫

- **Process memory only.** [`Cache`][Cache] 📦 writes no files. `AssetMemoryMap`
  maps existing files and returns borrowed slices; `PathCanon` resolves paths
  with `dunce::canonicalize`. Neither cache creates `.br` siblings;
  [`Cache`][Cache] 📦 consumes existing `.br` files only.
- **Additive, not authoritative.** Both caches are acceleration layers. A cache
  miss, a disabled cache or an invalidated entry falls through to direct
  filesystem work; callers remain responsible for policy.
- **Product plane.** [`Cache`][Cache] 📦 depends only on shared product crates
  and its declared external crates. `Configuration/Source/Boundary.rs` delegates
  the forbidden dependency and token tables to `Common::Boundary`.
  [`Cache`][Cache] 📦 has no generated tree and does not read Water ledgers;
  [`Water`][Water] 💧 is one of the 17 Elements, a retired VS Code parity
  research archive excluded from the root Cargo workspace.
- **No network or telemetry.** [`Cache`][Cache] 📦 opens no socket and emits no
  OTLP or analytics telemetry. Its diagnostic output is `log` lines under the
  `asset-cache` and `path-canon` targets.
- **No route or policy ownership.** [`Cache`][Cache] 📦 does not decide whether
  a path is allowed; [`Mountain`][Mountain] ⛰️'s path-security gates call
  `Canonicalize::Fn` and compare the resolved paths. [`Cache`][Cache] 📦 does
  not own the workbench, the extension host or the compiled VS Code tree.
- **No shell scripts.** The Element's build and tests are driven by Cargo and
  the Land workspace tooling; it ships no shell scripts of its own.
- **Runtime state.** [`Cache`][Cache] 📦 holds mapped pages and path entries in
  process memory. `AssetMemoryMap` entries leave by `Invalidate`, `Clear`, or
  least-recently-used eviction on insertion. `PathCanon` entries leave by the
  60-second idle TTL, capacity pressure, `Invalidate` or `Clear`.

---

## Documentation 📚

- [Architecture.md][CacheArch] - responsibility, boundaries, components,
  interfaces and data flow
- [DeepDive.md][CacheDeep] - implementation paths, invariants and tests
- [Rust API documentation][CacheRustDoc] - generated crate docs

---

## Related Documentation 📖

- [Cache Architecture][CacheArch]
- [Cache Deep Dive][CacheDeep]
- [Mountain Architecture][MountainArch] ⛰️ - primary consumer
- [Wind Architecture][WindArch] 🍃 - indirect consumer through
  [`Mountain`][Mountain] ⛰️
- [Common Architecture][CommonArch] 🧑🏻‍🏭 - shared boundary and types
- [Air Architecture][AirArch] 🪁 - background daemon
- [Echo Architecture][EchoArch] 📣 - work-stealing task scheduler
- [Land Architecture][LandArch] - system architecture
- [BuildPipeline][LandBuild] - build pipeline

---

**Project Maintainers:** Source Open
([Source/Open@Editor.Land](mailto:Source/Open@Editor.Land)) | [GitHub
Repository][Cache] |
[Report an Issue](https://github.com/CodeEditorLand/Cache/issues)

---

[CacheRustDoc]:
	https://github.com/CodeEditorLand/Cache/tree/Current/Documentation/Rust

## Reference Links 🔗

[Air]:
	https://github.com/CodeEditorLand/Air/blob/Current/Documentation/GitHub/README.md
[AirArch]:
	https://github.com/CodeEditorLand/Air/blob/Current/Documentation/GitHub/Architecture.md
[Cache]:
	https://github.com/CodeEditorLand/Cache/blob/Current/Documentation/GitHub/README.md
[CacheArch]:
	https://github.com/CodeEditorLand/Cache/blob/Current/Documentation/GitHub/Architecture.md
[CacheDeep]:
	https://github.com/CodeEditorLand/Cache/blob/Current/Documentation/GitHub/DeepDive.md
[Cocoon]:
	https://github.com/CodeEditorLand/Cocoon/blob/Current/Documentation/GitHub/README.md
[Common]:
	https://github.com/CodeEditorLand/Common/blob/Current/Documentation/GitHub/README.md
[CommonArch]:
	https://github.com/CodeEditorLand/Common/blob/Current/Documentation/GitHub/Architecture.md
[Echo]:
	https://github.com/CodeEditorLand/Echo/blob/Current/Documentation/GitHub/README.md
[EchoArch]:
	https://github.com/CodeEditorLand/Echo/blob/Current/Documentation/GitHub/Architecture.md
[Editor]: https://github.com/DependencyCodeEditorLand/Editor
[Exchange]:
	https://github.com/CodeEditorLand/Exchange/blob/Current/Documentation/GitHub/README.md
[Grove]:
	https://github.com/CodeEditorLand/Grove/blob/Current/Documentation/GitHub/README.md
[Land]: https://github.com/CodeEditorLand/Land
[LandArch]:
	https://github.com/CodeEditorLand/Land/blob/Current/Documentation/GitHub/Architecture.md
[LandBuild]:
	https://github.com/CodeEditorLand/Land/blob/Current/Documentation/GitHub/BuildPipeline.md
[Maintain]:
	https://github.com/CodeEditorLand/Maintain/blob/Current/Documentation/GitHub/README.md
[Mist]:
	https://github.com/CodeEditorLand/Mist/blob/Current/Documentation/GitHub/README.md
[Mountain]:
	https://github.com/CodeEditorLand/Mountain/blob/Current/Documentation/GitHub/README.md
[MountainArch]:
	https://github.com/CodeEditorLand/Mountain/blob/Current/Documentation/GitHub/Architecture.md
[Rest]:
	https://github.com/CodeEditorLand/Rest/blob/Current/Documentation/GitHub/README.md
[SideCar]:
	https://github.com/CodeEditorLand/SideCar/blob/Current/Documentation/GitHub/README.md
[Sky]:
	https://github.com/CodeEditorLand/Sky/blob/Current/Documentation/GitHub/README.md
[Vine]:
	https://github.com/CodeEditorLand/Vine/blob/Current/Documentation/GitHub/README.md
[Water]: https://github.com/CodeEditorLand/Water
[Wind]:
	https://github.com/CodeEditorLand/Wind/blob/Current/Documentation/GitHub/README.md
[WindArch]:
	https://github.com/CodeEditorLand/Wind/blob/Current/Documentation/GitHub/Architecture.md
[Worker]:
	https://github.com/CodeEditorLand/Worker/blob/Current/Documentation/GitHub/README.md
