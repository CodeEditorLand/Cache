<table>
	<tr>
		<td>
			<a href="https://github.com/CodeEditorLand/Cache" target="_blank">
				<picture>
					<source media="(prefers-color-scheme: dark)" srcset="https://img.shields.io/github/last-commit/CodeEditorLand/Cache?label=Update&color=black&labelColor=black&logoColor=white&logoWidth=0" />
					<source media="(prefers-color-scheme: light)" srcset="https://img.shields.io/github/last-commit/CodeEditorLand/Cache?label=Update&color=white&labelColor=white&logoColor=black&logoWidth=0" />
					<img src="https://img.shields.io/github/last-commit/CodeEditorLand/Cache?label=Update&color=black&labelColor=black&logoColor=white&logoWidth=0" alt="Update" title="Update" />
				</picture>
			</a>
			<br />
			<a href="https://github.com/CodeEditorLand/Cache" target="_blank">
				<picture>
					<source media="(prefers-color-scheme: dark)" srcset="https://img.shields.io/github/issues/CodeEditorLand/Cache?label=Issue&color=black&labelColor=black&logoColor=white&logoWidth=0" />
					<source media="(prefers-color-scheme: light)" srcset="https://img.shields.io/github/issues/CodeEditorLand/Cache?label=Issue&color=white&labelColor=white&logoColor=black&logoWidth=0" />
					<img src="https://img.shields.io/github/issues/CodeEditorLand/Cache?label=Issue&color=black&labelColor=black&logoColor=white&logoWidth=0" alt="Issue" title="Issue" />
				</picture>
			</a>
		</td>
		<td>
			<a href="https://github.com/CodeEditorLand/Cache" target="_blank">
				<picture>
					<source media="(prefers-color-scheme: dark)" srcset="https://img.shields.io/github/stars/CodeEditorLand/Cache?style=flat&label=Star&logo=github&color=black&labelColor=black&logoColor=white&logoWidth=0" />
					<source media="(prefers-color-scheme: light)" srcset="https://img.shields.io/github/stars/CodeEditorLand/Cache?style=flat&label=Star&logo=github&color=white&labelColor=white&logoColor=black&logoWidth=0" />
					<img src="https://img.shields.io/github/stars/CodeEditorLand/Cache?style=flat&label=Star&logo=github&color=black&labelColor=black&logoColor=white&logoWidth=0" alt="Star" title="Star" />
				</picture>
			</a>
			<br />
			<a href="https://github.com/CodeEditorLand/Cache" target="_blank">
				<picture>
					<source media="(prefers-color-scheme: dark)" srcset="https://img.shields.io/github/downloads/CodeEditorLand/Cache/total?label=Download&color=black&labelColor=black&logoColor=white&logoWidth=0" />
					<source media="(prefers-color-scheme: light)" srcset="https://img.shields.io/github/downloads/CodeEditorLand/Cache/total?label=Download&color=white&labelColor=white&logoColor=black&logoWidth=0" />
					<img src="https://img.shields.io/github/downloads/CodeEditorLand/Cache/total?label=Download&color=black&labelColor=black&logoColor=white&logoWidth=0" alt="Download" title="Download" />
				</picture>
			</a>
		</td>
	</tr>
</table>

# [**Cache**][Cache] 📦

**Plane / Owner** - Product plane, owner [`Cache`][Cache] 📦: a process-wide
library crate consumed by [`Mountain`][Mountain] ⛰️ and any [`Land`][Land] 🏞️
embedder; never reads `Research/Keys`, driver crates or `Research/` artifacts;
boundary audited by `Cache::Boundary` (`Configuration/Source/Boundary.rs`) and
the workspace `Boundary` gate (`MaintainBoundary` / `ElementBoundary`).

Process-Wide Caching Primitives for Land 🏞️

> **Every time the editor serves a static JavaScript file from the workbench
> bundle, it reads the file from disk, copies the bytes into a new buffer, and
> hands it to the webview. Repeat this hundreds of times per session and the
> overhead adds up. Meanwhile, operations that check whether a file path is
> "safe" run the same path resolution over and over - each one hitting the
> filesystem. A naive in-memory copy of every file would just duplicate what the
> operating system already keeps in its own page cache.**

_"[`Cache`][Cache] 📦 maps files directly into memory and hands the caller a
borrowed slice of file-backed pages. Canonical paths get resolved once and
remembered. Both caches are optional - everything still works if you turn them
off, it's just slower."_

[![License: CC0-1.0](https://img.shields.io/badge/License-CC0_1.0-lightgrey.svg)](https://github.com/CodeEditorLand/Cache/tree/Current/LICENSE)
[<img src="https://editor.land/Image/Rust.svg" width="14" alt="Rust" />](https://www.rust-lang.org/)
[![Crates.io](https://img.shields.io/crates/v/Cache.svg)](https://crates.io/crates/Cache)
[<img src="https://editor.land/Image/Rust.svg" width="14" alt="Rust" />](https://www.rust-lang.org/)
[![Rust Version](https://img.shields.io/badge/Rust-1.85+-orange.svg)](https://www.rust-lang.org/)
[![Edition](https://img.shields.io/badge/Edition-2024-blue.svg)](https://doc.rust-lang.org/edition-guide/rust-2024/index.html)

**[Rust API Documentation](https://rust.documentation.cache.editor.land/)** 📖

---

## Table of Contents 📑

1. [Overview](#overview)
2. [Key Features](#key-features)
3. [Core Architecture Principles](#core-architecture-principles)
4. [System Architecture](#system-architecture)
5. [Key Components](#key-components)
6. [Project Structure](#project-structure)
7. [In the Land Project](#in-the-land-project)
8. [Plane and ownership](#plane-and-ownership)
9. [Getting Started](#getting-started)
10. [Security](#security)
11. [Compatibility](#compatibility)
12. [API Reference](#api-reference)
13. [Related Documentation](#related-documentation)
14. [License](#license)
15. [Changelog](#changelog)
16. [Funding & Acknowledgements](#funding--acknowledgements)

---

## Overview 📋

[**Cache**][Cache] 📦 speeds up the editor by remembering work it has already
done, so it doesn't repeat it. It provides two independent caches that anyone in
the Land application can use.

The first cache handles **static assets** - the JavaScript, CSS, and font files
that make up the editor's user interface. Normally, every time the webview
requests one of these files, the application reads it from disk, allocates a new
buffer, and copies the bytes in. Under the hood, the operating system is already
keeping those file pages in memory. [`Cache`][Cache] 📦 uses `memmap2` to hand
the caller a direct view into those OS-managed pages, skipping the
read-copy-allocate cycle entirely. If a pre-compressed `.br` (Brotli) sibling
exists next to a file, it is mapped alongside the original so the editor can
serve smaller responses without compressing on the fly. Mapped bytes are held
under a configurable budget (`LAND_ASSET_CACHE_MAX_BYTES`, default 256 MiB), and
least-recently-used entries are evicted when an insertion pushes the total over
budget.

The second cache handles **file paths**. The editor frequently needs to resolve
a relative or symlinked path to its absolute, canonical form - especially when
deciding whether a file operation is allowed. A single path might be resolved
dozens of times during startup as extensions load, imports resolve, and security
checks run. [`Cache`][Cache] 📦 remembers each resolution in a fast in-memory
store (`moka`), so subsequent lookups for the same path return instantly from a
hash table rather than hitting the filesystem again. Entries that haven't been
accessed in 60 seconds are automatically removed, so stale results don't linger.
Failures are remembered for the same idle TTL: a path created after a failed
lookup stays refused until the entry expires or is invalidated.

Both caches are purely additive. If you bypass either one - or both - every
operation still produces the correct result. Things just take a little longer.

[`Cache`][Cache] 📦 makes the editor faster in daily use. Assets arrive from
memory, and pre-compressed files need no extra work.

Repeated path checks skip the filesystem, and both caches handle concurrent
access. The editor can serve and verify files at the same time.

**[`Cache`][Cache] 📦 is engineered to:**

1. **Skip repeated disk reads for assets** - When the webview asks for a static
   file that's already been loaded, hand it a direct memory reference instead of
   reading the file again and copying the bytes into a new buffer.

2. **Remember path resolutions** - The first time a path is canonicalised, run
   the filesystem check. After that, return the remembered answer from a hash
   table until 60 seconds have passed without anyone asking for it. Remembered
   failures are replayed the same way.

3. **Keep hot data hot, let cold data expire** - Paths that get accessed
   constantly stay cached. Paths checked once during startup naturally expire
   after 60 seconds of inactivity. If someone renames a file, the old cached
   path ages out after a minute without use. Asset entries stay until the
   mapped-byte budget forces least-recently-used eviction, or until they are
   invalidated or cleared.

4. **Detect and serve compressed files automatically** - When a pre-compressed
   `.br` sibling is present alongside an asset, [`Cache`][Cache] 📦 maps it
   alongside the original. Scheme handlers can then serve the smaller compressed
   version when the browser says it supports Brotli, without running a
   compressor on every request.

---

## Key Features ⚙️

- **Memory-Mapped Asset Cache.**

    Static files are mapped into memory instead of read and copied. Each entry
    keeps the mapped bytes, the MIME type, the file size, an optional
    pre-compressed mapping, a weak `ETag` validator and a use tick.
    [`Mountain`][Mountain] ⛰️'s `vscode-file://` scheme handler looks up files
    here and receives the mapped bytes, MIME type, weak `ETag` and optional
    Brotli sibling without touching the disk again. The cache keeps mapped bytes
    under a configurable budget (`LAND_ASSET_CACHE_MAX_BYTES`, default 256 MiB)
    and evicts least-recently-used entries when that budget is exceeded.
    Eviction counts both the main mapping and any Brotli sibling; the entry just
    inserted is never evicted, so an entry that alone exceeds the budget is
    kept.

- **Automatic Brotli Handling.**

    When a file is first loaded, [`Cache`][Cache] 📦 checks whether a
    `<path>.br` sibling exists next to it. If one is found, it is mapped
    alongside the original. When the webview sends `Accept-Encoding: br`, the
    scheme handler serves the pre-compressed bytes directly. [`Cache`][Cache] 📦
    only consumes existing `.br` files; it does not create them.

- **Canonical Path Cache.**

    The path cache stores up to 8 192 path resolutions. Each entry lives for 60
    seconds after its last use. Frequently accessed paths stay cached for the
    whole session; one-off lookups expire naturally. Both successes and failures
    are remembered, so a path created after a failed lookup stays refused until
    the entry expires or is invalidated. A cached lookup can be bypassed with
    `CanonicalizeUncached::Fn` when a fresh answer is required.

- **Concurrent Reads.**

    The asset cache keeps its map behind a read/write lock. Many threads can
    read at once, while updates take the write lock. The path cache uses
    `moka`'s concurrent cache for parallel lookups. Both caches are safe to use
    from any number of threads.

- **Cache Inspection and Reset.**

    Both caches expose occupancy snapshots: entry counts, byte totals and Brotli
    coverage for assets, and entry count plus weighted size for paths. These are
    occupancy totals, not hit/miss counters. `WeightedSize` is moka's byte
    estimate, not a measured allocation size. Both caches can be cleared
    entirely or invalidated one entry at a time, which helps when files change
    during development.

- **Optional Diagnostic Logger.**

    A background task can log path-cache statistics at `debug` under the
    `path-canon` target every 30 seconds. The first line arrives after the first
    interval, and the task runs until the Tokio runtime shuts down. Called
    outside an active Tokio runtime, it logs a warning and degrades to a no-op
    instead of panicking.

> [!NOTE]
>
> [`Cache`][Cache] 📦 only consumes existing `.br` siblings; it never creates or
> recompresses them. A missing `.br` file is ignored, never an error.

---

## Core Architecture Principles 🏗️

**These four principles define how both caches behave** - each one is
implemented by the components named in its row, so the table doubles as a map
from intent to code.

| Principle                | Description                                                                                                                                                                                                                                                     | Key Components                                                                                                                                                        |
| ------------------------ | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| **Zero-Copy Serving**    | Serve static assets as borrowed `&[u8]` slices of `memmap2::Mmap` regions. No cache-side per-request allocation, no kernel page cache duplication, no GC pressure.                                                                                              | `AssetMemoryMap::Entry::AssetMemoryMapEntryRow`, `AssetMemoryMap::Entry::AsSlice`, `AssetMemoryMap::Entry::AsBrotliSlice`, `memmap2::Mmap`, `AssetMemoryMap::Map::Fn` |
| **Additive Performance** | Both caches are transparent acceleration layers. Consumers continue to function identically - just slower - with either or both caches bypassed.                                                                                                                | `AssetMemoryMap::LoadOrInsert`, `PathCanon::Canonicalize`, `PathCanon::CanonicalizeUncached`                                                                          |
| **Bounded Staleness**    | `time_to_idle` semantics bound the freshness of cached path resolutions and remembered failures. Hot paths reset the timer; cold paths evict naturally. Asset entries are evicted least-recently-used when the mapped-byte budget is exceeded on `Map::Insert`. | `moka::sync::Cache<PathBuf, Result<PathBuf, Failure::CacheFailure>>`, `time_to_idle = Duration::from_secs(60)`, `LAND_ASSET_CACHE_MAX_BYTES`                          |
| **Thread Safety**        | `RwLock` for asset access. `moka` for concurrent path reads. `OnceLock` / `Lazy` for one-time global initialisation.                                                                                                                                            | `RwLock<BBTreeMap<PathBuf, Arc<Entry::AssetMemoryMapEntryRow>>>`, `Lazy<moka::sync::Cache<PathBuf, Result<PathBuf, Failure::CacheFailure>>>`, `OnceLock`              |

---

## System Architecture 🏗️

**The diagram below shows how the two caches route data** - it traces every
request from a hot-path consumer through the cache that serves it back to the
disk source it was loaded from.

```mermaid
graph LR
    classDef cache    fill:#fffde0,stroke:#f0b429,stroke-width:2px,color:#4a3500;
    classDef consumer fill:#f0d0ff,stroke:#9b59b6,stroke-width:2px,color:#2c0050;
    classDef source   fill:#cce8ff,stroke:#2980b9,stroke-width:1px,color:#003050;
    classDef infra    fill:#d4f5d4,stroke:#27ae60,stroke-width:1px,stroke-dasharray:5 5,color:#0a3a0a;

    subgraph CACHE["Cache 📦 - Process-Wide Primitives"]
        direction TB
        subgraph ASSET["AssetMemoryMap/"]
            Map["Map::Fn - OnceLock + RwLock over BBTreeMap 📊"]:::cache
            Entry["Entry::AssetMemoryMapEntryRow - Mmap, MIME, Brotli, weak ETag, use tick 📄"]:::cache
            LoadOrInsert["LoadOrInsert - lazy Mmap creation + .br sibling 🔄"]:::cache
            Insert["Map::Insert - budget + LRU eviction ♻️"]:::cache
            Stat["Stat - occupancy snapshot 📈"]:::cache
            Invalidate["Invalidate - per-entry removal 🗑️"]:::cache
            Clear["Clear - full cache reset ♻️"]:::cache
            Map --> Entry
            Map --> LoadOrInsert
            Map --> Insert
            Map --> Stat
            Map --> Invalidate
            Map --> Clear
        end
        subgraph PATH["PathCanon/"]
            PCache["Cache - moka PathBuf -> canonical or Failure 🗂️"]:::cache
            Canonicalize["Canonicalize - cached dunce::canonicalize 🔍"]:::cache
            Uncached["CanonicalizeUncached - bypass cache ⚡"]:::cache
            Failure["Failure::CacheFailure - remembered error ❌"]:::cache
            PStat["Stat - entries, weighted size 📊"]:::cache
            DiagLog["SpawnDiagnosticLogger - 30s stats 📡"]:::cache
            PCache --> Canonicalize
            PCache --> Failure
            PCache --> PStat
            PCache --> DiagLog
        end
    end

    subgraph CONSUMERS["Hot-Path Consumers"]
        MountainScheme["Mountain vscode-file:// scheme handler"]:::consumer
        FSSecurity["Mountain path-security gates\nextension manifests, git scopes, imports"]:::consumer
        WebView["WebView static asset serving\nContent-Encoding: br"]:::consumer
    end

    subgraph SOURCES["Upstream Sources"]
        Workbench["Bundled workbench assets"]:::source
        BrotliSibling["Optional .br siblings\nmapped when present"]:::source
    end

    MountainScheme -->|load or insert| LoadOrInsert
    Entry -->|borrowed slice| WebView
    FSSecurity -->|canonicalize| Canonicalize
    Workbench -->|read on first load| LoadOrInsert
    BrotliSibling -->|.br sibling| LoadOrInsert
```

**Connection paths:**

| Path                                  | Mechanism                               | Use Case                                              |
| ------------------------------------- | --------------------------------------- | ----------------------------------------------------- |
| Scheme handler → `AssetMemoryMap`     | `LoadOrInsert::Fn` / `Map::Fn().read()` | Serve `vscode-file://` assets                         |
| Entry `&[u8]` → scheme handler        | Borrowed `Mmap` slice                   | Static JS/CSS/fonts served without re-reading disk    |
| FS security gate → `PathCanon`        | `Canonicalize::Fn` → `Static.get`       | Extension manifest paths, scope checks, chunk imports |
| `PathCanon` → `dunce::canonicalize`   | Fallback on cache miss                  | First-time resolution; failures are remembered        |
| Disk → `AssetMemoryMap::LoadOrInsert` | `memmap2::Mmap` + sibling check         | Initial load + optional Brotli sibling discovery      |
| `Map::Insert` → `EvictOverBudget`     | Budget check + LRU eviction             | Enforce `LAND_ASSET_CACHE_MAX_BYTES` on insertion     |

---

## Key Components 🧩

| Component             | Path                                                          | Description                                                                                                                                                                 |
| --------------------- | ------------------------------------------------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Library Entry         | `Configuration/Source/Library.rs`                             | Crate root; declares `Template`, `AssetMemoryMap`, `Assembly`, `Boundary`, `PathCanon` and the `cfg(test)` `Test` module                                                    |
| Element Assembly      | `Configuration/Source/Assembly.rs`                            | `Compositional::Element_Assembly!`: materials `AssetMemoryMap`/`PathCanon`, requires `clock`, provides `asset-map`/`path-canon`                                             |
| Boundary Gate         | `Configuration/Source/Boundary.rs`                            | Product-plane boundary gate; delegates to `Common::Boundary` and refuses as `cache_boundary refused: <detail>`                                                              |
| Boundary Check        | `Configuration/Source/Boundary/Check.rs`                      | Hard gate; delegates to `Common::Boundary::Check_Named(CacheRoot, "cache", true)`                                                                                           |
| Boundary Report       | `Configuration/Source/Boundary/Report.rs`                     | Tree scan with the silent-null scan enabled                                                                                                                                 |
| Boundary Scan         | `Configuration/Source/Boundary/Scan.rs`                       | Declares `Scan_Text`, `Deps_Of` and `Facades_Of`                                                                                                                            |
| Boundary Constants    | `Configuration/Source/Boundary/Constants/Forbidden_Deps.rs`   | View of `Common::Boundary::FORBIDDEN_DEPS`                                                                                                                                  |
| Boundary Constants    | `Configuration/Source/Boundary/Constants/Forbidden_Tokens.rs` | View of `Common::Boundary::FORBIDDEN_TOKENS`                                                                                                                                |
| Boundary Summary      | `Configuration/Source/Boundary/Summary.rs`                    | Type alias for `Common::Boundary::Summary`                                                                                                                                  |
| Template              | `Configuration/Source/Template.rs`                            | Local `C` lexeme inherited from the shared Factory lexicon                                                                                                                  |
| Tests                 | `Configuration/Source/Test.rs`                                | `cfg(test)` router: `AssetCache`, `Diagnostic`, `MIME`, `PathCanon` and `Support`; global-cache tests share one lock                                                        |
| Asset Memory Map      | `Configuration/Source/AssetMemoryMap.rs`                      | Module root: `memmap2`-backed asset cache with optional Brotli siblings                                                                                                     |
| Map                   | `Configuration/Source/AssetMemoryMap/Map.rs`                  | Process-global `OnceLock` + `RwLock<BBTreeMap<PathBuf, Arc<Entry::AssetMemoryMapEntryRow>>>`; declares `Budget`, `DefaultBudget`, `EntryBytes`, `EvictOverBudget`, `Insert` |
| Budget                | `Configuration/Source/AssetMemoryMap/Map/Budget.rs`           | Reads `LAND_ASSET_CACHE_MAX_BYTES` on every call; a positive parse wins, otherwise the default                                                                              |
| Default Budget        | `Configuration/Source/AssetMemoryMap/Map/DefaultBudget.rs`    | Default mapped-byte budget, `256 * 1024 * 1024` (256 MiB)                                                                                                                   |
| Entry Bytes           | `Configuration/Source/AssetMemoryMap/Map/EntryBytes.rs`       | Main mapping plus any Brotli sibling mapping                                                                                                                                |
| Evict Over Budget     | `Configuration/Source/AssetMemoryMap/Map/EvictOverBudget.rs`  | Least-recently-used eviction until total mapped bytes fit the budget, never evicting `Keep`                                                                                 |
| Insert                | `Configuration/Source/AssetMemoryMap/Map/Insert.rs`           | Inserts an entry and runs eviction under one write lock; returns the replaced entry                                                                                         |
| Entry                 | `Configuration/Source/AssetMemoryMap/Entry.rs`                | Per-asset `Struct`: `Mapping`, `MIME`, `Length`, optional `Brotli`, weak `ETag`, `LastUsed` tick; declares the entry methods                                                |
| Entry Methods         | `Configuration/Source/AssetMemoryMap/Entry/`                  | `AsSlice`, `AsBrotliSlice`, `BrotliLength`, `LastUsedTick`, `MatchesWeakETag`, `Touch`, `WeakETag`                                                                          |
| Load or Insert        | `Configuration/Source/AssetMemoryMap/LoadOrInsert.rs`         | Cached lookup or open, metadata, weak ETag, `Mmap`, optional `.br` discovery, MIME and insert; declares `Tick`                                                              |
| Tick                  | `Configuration/Source/AssetMemoryMap/LoadOrInsert/Tick.rs`    | Process-local monotonic use tick starting at 1                                                                                                                              |
| Cache Stat (Asset)    | `Configuration/Source/AssetMemoryMap/CacheStat.rs`            | Occupancy snapshot: `Entries`, `BrotliEntries`, `Bytes`, `BrotliBytes`                                                                                                      |
| Stat (Asset)          | `Configuration/Source/AssetMemoryMap/Stat.rs`                 | Scans the map under the read lock to produce a `CacheStat`                                                                                                                  |
| Invalidate (Asset)    | `Configuration/Source/AssetMemoryMap/Invalidate.rs`           | Removes one exact key and returns the entry when present                                                                                                                    |
| Clear (Asset)         | `Configuration/Source/AssetMemoryMap/Clear.rs`                | Removes every key present in the asset map; not atomic against concurrent loads                                                                                             |
| MIME from Extension   | `Configuration/Source/AssetMemoryMap/MIMEFromExtension.rs`    | `Compositional::Lookup!` extension-to-MIME table, case-insensitive; unknown falls back to `application/octet-stream`                                                        |
| Path Canon            | `Configuration/Source/PathCanon.rs`                           | Module root: `moka`-based canonical-path cache                                                                                                                              |
| Cache                 | `Configuration/Source/PathCanon/Cache.rs`                     | `pub(crate)` `Static: Lazy<moka::sync::Cache<PathBuf, Result<PathBuf, Failure::CacheFailure>>>` with 8 192 cap and 60-second idle expiry; declares `Failure`                |
| Failure               | `Configuration/Source/PathCanon/Cache/Failure.rs`             | Remembered failure shape (`Kind`, `Message`); declares `Capture` and `IntoError`                                                                                            |
| Failure Capture       | `Configuration/Source/PathCanon/Cache/Failure/Capture.rs`     | Captures an `std::io::Error` as a clonable cache value                                                                                                                      |
| Failure Into Error    | `Configuration/Source/PathCanon/Cache/Failure/IntoError.rs`   | Rebuilds an equivalent `std::io::Error` from the remembered failure                                                                                                         |
| Canonicalize          | `Configuration/Source/PathCanon/Canonicalize.rs`              | Cached `dunce::canonicalize`; stores both successes and failures                                                                                                            |
| Canonicalize Uncached | `Configuration/Source/PathCanon/CanonicalizeUncached.rs`      | Bypass-cache `dunce::canonicalize` for a forced fresh resolution                                                                                                            |
| Cache Stat (Path)     | `Configuration/Source/PathCanon/CacheStat.rs`                 | Occupancy snapshot: `Entries`, `WeightedSize`                                                                                                                               |
| Stat (Path)           | `Configuration/Source/PathCanon/Stat.rs`                      | Runs `run_pending_tasks` then reads `entry_count` and `weighted_size`                                                                                                       |
| Invalidate (Path)     | `Configuration/Source/PathCanon/Invalidate.rs`                | Invalidates one exact lexical key                                                                                                                                           |
| Clear (Path)          | `Configuration/Source/PathCanon/Clear.rs`                     | Invalidates every entry; moka reclaims invalidated entries asynchronously                                                                                                   |
| Diagnostic Logger     | `Configuration/Source/PathCanon/SpawnDiagnosticLogger.rs`     | 30-second `debug` stats task under `path-canon`; warns and no-ops without a Tokio runtime                                                                                   |
| Build                 | `Configuration/Build.rs`                                      | Build script; emits the package version and build identity through `Identity`                                                                                               |
| Index Card            | `Source/Template.rs`                                          | Element index card source (`📦`); rendered by `Maintain Template`                                                                                                           |

> [!IMPORTANT]
>
> A mapped asset is borrowed, not copied: keep the
> `Arc<Entry::AssetMemoryMapEntryRow>` alive while any slice is used, and do not
> truncate the file underneath its mapping. `Entry.ETag` is a weak validator
> derived from mtime and size at map time; `MatchesWeakETag` never upgrades it
> to a strong comparison.

---

## Project Structure 🗺️

```text
Element/Cache/
├── Cargo.toml
├── Configuration/
│   ├── Build.rs                          # Build script; emits version and build identity
│   └── Source/
│       ├── Library.rs                    # Crate root, module declarations
│       ├── Assembly.rs                   # Compositional::Element_Assembly! declaration
│       ├── Boundary.rs                   # Product-plane boundary gate
│       ├── Boundary/
│       │   ├── Check.rs                  # Hard gate; refuses as cache_boundary refused
│       │   ├── Constants/
│       │   │   ├── Forbidden_Deps.rs     # View of Common::Boundary::FORBIDDEN_DEPS
│       │   │   └── Forbidden_Tokens.rs   # View of Common::Boundary::FORBIDDEN_TOKENS
│       │   ├── Report.rs                 # Boundary report with silent-null scan
│       │   ├── Scan.rs                   # Scan_Text, Deps_Of and Facades_Of
│       │   └── Summary.rs                # Type alias for Common::Boundary::Summary
│       ├── Template.rs                   # Local C lexeme
│       ├── Test.rs                       # cfg(test) test router
│       ├── Test/
│       │   ├── AssetCache/               # Asset cache, eviction and ETag tests
│       │   ├── Diagnostic/               # Diagnostic logger test
│       │   ├── MIME/                     # MIME table tests
│       │   ├── PathCanon/                # Path cache tests
│       │   └── Support/                  # Shared lock, temp file and budget guard
│       ├── AssetMemoryMap.rs             # Asset cache module root
│       │   ├── Map.rs                    # Process-global map
│       │   ├── Map/
│       │   │   ├── Budget.rs             # LAND_ASSET_CACHE_MAX_BYTES reader
│       │   │   ├── DefaultBudget.rs      # 256 MiB default
│       │   │   ├── EntryBytes.rs         # Main + Brotli bytes
│       │   │   ├── EvictOverBudget.rs    # LRU eviction
│       │   │   └── Insert.rs             # Insert + eviction under one write lock
│       │   ├── Entry.rs                  # Mapped asset struct
│       │   ├── Entry/
│       │   │   ├── AsSlice.rs            # Borrow the whole mapping
│       │   │   ├── AsBrotliSlice.rs      # Borrow the Brotli sibling
│       │   │   ├── BrotliLength.rs       # Brotli sibling byte length
│       │   │   ├── LastUsedTick.rs       # Read the last use tick
│       │   │   ├── MatchesWeakETag.rs    # RFC 9110 weak comparison
│       │   │   ├── Touch.rs              # Record a use tick
│       │   │   └── WeakETag.rs           # Derive the weak validator
│       │   ├── LoadOrInsert.rs           # Lazy load + optional .br discovery
│       │   ├── LoadOrInsert/
│       │   │   └── Tick.rs               # Monotonic use tick
│       │   ├── CacheStat.rs              # Occupancy snapshot
│       │   ├── Stat.rs                   # Map scan producing CacheStat
│       │   ├── Invalidate.rs             # Per-entry removal
│       │   ├── Clear.rs                  # Full cache reset
│       │   └── MIMEFromExtension.rs      # Extension-to-MIME resolver
│       └── PathCanon.rs                  # Path canonicalisation cache module root
│           ├── Cache.rs                  # pub(crate) moka static (8192 cap, 60s TTI)
│           ├── Cache/
│           │   ├── Failure.rs            # Remembered failure shape
│           │   └── Failure/
│           │       ├── Capture.rs        # std::io::Error -> Failure
│           │       └── IntoError.rs      # Failure -> std::io::Error
│           ├── Canonicalize.rs           # Cached dunce::canonicalize
│           ├── CanonicalizeUncached.rs   # Uncached dunce::canonicalize
│           ├── CacheStat.rs              # Occupancy snapshot
│           ├── Stat.rs                   # Entries and weighted size
│           ├── Invalidate.rs             # Per-path eviction
│           ├── Clear.rs                  # Full cache reset
│           └── SpawnDiagnosticLogger.rs  # 30s stats logger under path-canon
├── Source/
│   └── Template.rs                       # Element index card source
├── Test/
│   ├── Assembly.rs                       # Compositional::Element_Assembly_Test!
│   └── Boundary.rs                       # Common::Boundary_Tests!
├── Documentation/
│   ├── GitHub/
│   │   ├── Architecture.md
│   │   ├── DeepDive.md
│   │   └── README.md
│   └── Rust/doc/                         # Cargo doc output
└── README.md
```

---

## In the Land Project 🔌

[`Cache`][Cache] 📦 speeds up the editor by remembering results that would
otherwise be recomputed. It never changes what happens - only how fast.

- **[`Mountain`][Mountain] ⛰️'s `vscode-file://` scheme handler**
  (`Element/Mountain/Configuration/Source/Binary/Build/Builder/Scheme/VSCodeFileSchemeHandlerInner.rs`)
  looks up static files with `AssetMemoryMap::LoadOrInsert::Fn` instead of
  reading them from disk. It checks `Entry.ETag` for `If-None-Match` and serves
  the pre-compressed sibling through `Entry.AsBrotliSlice` when the request
  offers Brotli.
- **[`Mountain`][Mountain] ⛰️'s path-security gates**
  (`Element/Mountain/Configuration/Source/Environment/Core/Utility/PathSecurity/Fn.rs`
  and
  `Element/Mountain/Configuration/Source/Environment/Core/Utility/PathSecurity/IsTrustedSystemPath.rs`)
  resolve candidate paths and workspace folders through
  `PathCanon::Canonicalize::Fn` before prefix comparison. Repeated path checks
  skip the filesystem; the first resolution of a path runs
  `dunce::canonicalize`.

### Integration 🔗

| Consumer                    | Cache Used       | Hot-Path Pattern                                                                                                                                                                                                                         |
| --------------------------- | ---------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| [**Mountain**][Mountain] ⛰️ | `AssetMemoryMap` | `Element/Mountain/Configuration/Source/Binary/Build/Builder/Scheme/VSCodeFileSchemeHandlerInner.rs` calls `LoadOrInsert::Fn` for `vscode-file://` assets, checks `Entry.ETag`, and serves `AsBrotliSlice` when the request offers `br`   |
| [**Mountain**][Mountain] ⛰️ | `PathCanon`      | `Element/Mountain/Configuration/Source/Environment/Core/Utility/PathSecurity/Fn.rs` and `Element/Mountain/Configuration/Source/Environment/Core/Utility/PathSecurity/IsTrustedSystemPath.rs` call `Canonicalize::Fn` for fs-scope checks |
| [**Wind**][Wind] 🍃         | none directly    | Receives zero-copy bodies indirectly via [`Mountain`][Mountain] ⛰️'s `vscode-file://` scheme handler; no direct [`Cache`][Cache] 📦 calls                                                                                                |
| [**Exchange**][Exchange] 🔁 | Catalog          | `Exchange::Catalog::Fn` returns the typed catalog summary, which records Cache's `asset-map` and `path-canon` capabilities with the `clock` requirement                                                                                  |
| **Any Land embedder**       | Both caches      | Embedder-agnostic - depend on the crate and call the `Fn` entry points                                                                                                                                                                   |

---

## Plane and ownership 🧭

- **Plane:** Product.
- **Owner:** [`Cache`][Cache] 📦.
- **Writes:** Process memory only at runtime; production code writes no files.
  Tests create and remove temporary files.
- **Network / telemetry:** No socket and no telemetry; diagnostic lines go
  through `log` under the `asset-cache` and `path-canon` targets.
- **Authority:** [`Cache`][Cache] 📦 is an acceleration layer; callers remain
  responsible for policy.

---

## Getting Started 🚀

### Prerequisites 📦

- **Rust** 1.85 or later (edition 2024)

### Build 📦

```bash
cd Element/Cache
cargo build -p Cache
```

### Test 🧪

```bash
# Run the assembly declaration test
cargo test -p Cache --test Assembly

# Run the product-plane boundary test
cargo test -p Cache --test Boundary

# Run the in-crate cache tests
cargo test -p Cache

# Run with logging
RUST_LOG=debug cargo test -p Cache
```

### As a Library 📦

Add Cache to your project via the Land workspace:

```toml
[dependencies]
Cache = { git = "https://github.com/CodeEditorLand/Cache.git", branch = "Current" }
```

```rust
use std::path::Path;

use Cache::AssetMemoryMap::{LoadOrInsert, Map, Stat};

fn main() -> std::io::Result<()> {
    // Obtain the process-global asset cache
    let _Map = Map::Fn();

    // Load or get a cached asset entry
    let Entry = LoadOrInsert::Fn(Path::new("path/to/asset.js"))?;

    // Serve the bytes directly - zero copy
    let Body: &[u8] = Entry.AsSlice();

    // Serve the Brotli sibling if one was present at load time
    if let Some(BrBody) = Entry.AsBrotliSlice() {
        // Set Content-Encoding: br, Content-Length: Entry.BrotliLength()
        let _ = (BrBody, Entry.BrotliLength());
    }

    // Occupancy snapshot (entries, bytes, brotli coverage)
    let Snapshot = Stat::Fn();
    println!(
        "entries={} bytes={} brotli={}",
        Snapshot.Entries, Snapshot.Bytes, Snapshot.BrotliEntries
    );

    let _ = Body;
    Ok(())
}
```

```rust
use std::path::Path;

use Cache::PathCanon::{Canonicalize, CanonicalizeUncached, Stat};

fn main() -> std::io::Result<()> {
    // Cached canonical-path resolution
    let Canonical = Canonicalize::Fn(Path::new("relative/path"))?;

    // Force fresh resolution, bypassing the cache
    let Fresh = CanonicalizeUncached::Fn(Path::new("relative/path"))?;

    // Occupancy snapshot (entries, weighted size)
    let Snapshot = Stat::Fn();
    println!(
        "entries={} weighted={}",
        Snapshot.Entries, Snapshot.WeightedSize
    );

    let _ = (Canonical, Fresh);
    Ok(())
}
```

### Key Dependencies 🧩

| Crate                                                                 | Purpose                                                                                   |
| --------------------------------------------------------------------- | ----------------------------------------------------------------------------------------- |
| `bbtree`                                                              | Ordered `BBTreeMap` backing the asset cache; access is guarded by a read/write lock.      |
| `memmap2`                                                             | Memory-mapped file I/O - zero-copy asset serving.                                         |
| `moka`                                                                | Concurrent cache for canonical-path storage (8 192 cap, 60s TTI, successes and failures). |
| `dunce`                                                               | Canonical path resolution without the Windows `\\?\` prefix.                              |
| `once_cell`                                                           | `Lazy` for the process-global path-cache static.                                          |
| `tokio`                                                               | Async runtime for the optional diagnostic logger.                                         |
| `log`                                                                 | Diagnostic logging under the `asset-cache` and `path-canon` targets.                      |
| `Identity`                                                            | Build script; emits the package version and build identity.                               |
| [**Common**][Common] 🧑🏻‍🏭, **Composite**, **Compositional**, **Lexeme** | Shared boundary support, assembly declaration and local lexeme helpers.                   |

---

## Security 🔒

| Layer                      | Mechanism                                                                                                                                                                                                     |
| -------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| **Additive, not Critical** | Both caches are transparent acceleration layers. A miss, a bypassed cache or an invalidated entry falls through to direct filesystem work with no semantic change.                                            |
| **Bounded Staleness**      | `time_to_idle = 60s` expires path entries after 60 seconds without use. Asset entries are evicted least-recently-used on `Map::Insert` when the mapped-byte budget is exceeded.                               |
| **Remembered Failures**    | `PathCanon` caches failures for the same 60-second idle TTL; a path created after a failed lookup stays refused until the entry expires or is invalidated. Use `CanonicalizeUncached::Fn` for a fresh answer. |
| **Safe Rust**              | `unsafe` in production code is confined to the two `Mmap::map` calls in `Configuration/Source/AssetMemoryMap/LoadOrInsert.rs`; tests use `unsafe` only to set or remove the budget environment variable.      |
| **Thread Safety**          | The asset map uses an `RwLock`; `moka` provides concurrent path access. No shared mutable state exists without synchronisation.                                                                               |
| **Weak Validators**        | `Entry.ETag` is a weak validator derived from mtime and size at map time; `MatchesWeakETag` never upgrades it to a strong comparison.                                                                         |
| **Mapping Lifetime**       | A mapped file must not be truncated for the lifetime of its mapping; the caller keeps the `Arc<Entry::AssetMemoryMapEntryRow>` alive while any borrowed slice is used.                                        |

---

## Compatibility 🔌

[`Cache`][Cache] 📦 is designed to integrate with:

| Target                      | Integration                                                                                                                                  |
| --------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------- |
| [**Mountain**][Mountain] ⛰️ | Primary consumer - `vscode-file://` scheme handler asset serving and fs-scope security gates                                                 |
| [**Wind**][Wind] 🍃         | Indirect consumer - zero-copy response bodies arrive through [`Mountain`][Mountain] ⛰️'s scheme handler; no direct [`Cache`][Cache] 📦 calls |
| [**Exchange**][Exchange] 🔁 | Generated catalog records [`Cache`][Cache] 📦's assembly materials, `clock` requirement and `asset-map`/`path-canon` capabilities            |
| **Any Land embedder**       | `AssetMemoryMap` and `PathCanon` are embedder-agnostic - consume from any Rust crate via cargo dependency                                    |

---

## API Reference 📖

- [Architecture](https://github.com/CodeEditorLand/Cache/tree/Current/Documentation/GitHub/Architecture.md) -
  internal module structure and data flow
- [Deep Dive](https://github.com/CodeEditorLand/Cache/tree/Current/Documentation/GitHub/DeepDive.md) -
  internals, invariants and tests
- [Documentation Index](https://github.com/CodeEditorLand/Cache/tree/Current/Documentation/GitHub/README.md) -
  documentation index, shape, source map and boundaries
- **[Rust API Documentation](https://rust.documentation.cache.editor.land/)** 📖

---

## Related Documentation 📖

- [Architecture](https://github.com/CodeEditorLand/Cache/tree/Current/Documentation/GitHub/Architecture.md) -
  module map, data flow and configuration
- [Deep Dive](https://github.com/CodeEditorLand/Cache/tree/Current/Documentation/GitHub/DeepDive.md) -
  asset map internals, path cache internals, invariants and tests
- [Architecture Overview](https://Editor.Land/Doc/architecture) - Land 🏞️ system
  architecture
- [`Mountain`][Mountain] ⛰️ - Primary consumer, Tauri native desktop shell
- [`Wind`][Wind] 🍃 - Service layer receiving zero-copy asset slices via
  [`Mountain`][Mountain] ⛰️
- [`Common`][Common] 🧑🏻‍🏭 - Shared boundary and types
- [`Exchange`][Exchange] 🔁 - Generated Element catalog
- [Land Documentation Index](https://Editor.Land/Doc) - Full documentation index

---

## License ⚖️

This project is released into the public domain under the **Creative Commons CC0
Universal** license. You are free to use, modify, distribute, and build upon
this work for any purpose, without any restrictions. For the full legal text,
see the
[`LICENSE`](https://github.com/CodeEditorLand/Cache/tree/Current/LICENSE) file.

---

## Changelog 📜

Stay updated with our progress! See
[`CHANGELOG.md`](https://github.com/CodeEditorLand/Cache/tree/Current/CHANGELOG.md)
for a history of changes.

---

## Funding & Acknowledgements 🙏🏻

[**Land**][Land] 🏞️ is proud to be an open-source endeavor. Our journey is
significantly supported by the organizations and projects that believe in the
future of open-source software.

This project is funded through
[NGI0 Commons Fund](https://NLnet.NL/commonsfund), a fund established by
[NLnet](https://NLnet.NL) with financial support from the European Commission's
[Next Generation Internet](https://ngi.eu) program. Learn more at the
[NLnet project page](https://NLnet.NL/project/Land).

<table>
	<thead>
		<tr>
			<th align="left">
				<strong>
					Land
				</strong>
			</th>
			<th align="left">
				<strong>
					PlayForm
				</strong>
			</th>
			<th align="left">
				<strong>
					NLnet
				</strong>
			</th>
			<th align="left">
				<strong>
					NGI0 Commons Fund
				</strong>
			</th>
		</tr>
	</thead>
	<tbody>
		<tr>
			<td align="left" valign="middle">
				<a href="https://editor.land">
					<img width="60" src="https://raw.githubusercontent.com/CodeEditorLand/Asset/refs/heads/Current/Logo/Land.svg" alt="Land" />
				</a>
			</td>
			<td align="left" valign="middle">
				<a href="https://PlayForm.Cloud">
					<img width="76" src="https://raw.githubusercontent.com/PlayForm/Asset/refs/heads/Current/Logo/PlayForm.svg" alt="PlayForm" />
				</a>
			</td>
			<td align="left" valign="middle">
				<a href="https://NLnet.NL">
					<img width="240" src="https://NLnet.NL/logo/banner.svg" alt="NLnet" />
				</a>
			</td>
			<td align="left" valign="middle">
				<a href="https://NLnet.NL/commonsfund">
					<img width="240" src="https://NLnet.NL/image/logos/NGI0CommonsFund_tag_black_mono.svg" alt="NGI0 Commons Fund" />
				</a>
			</td>
		</tr>
	</tbody>
</table>

---

**Project Maintainers:** Source Open
([Source/Open@Editor.Land](mailto:Source/Open@Editor.Land)) |
[GitHub Repository](https://github.com/CodeEditorLand/Cache) |
[Report an Issue](https://github.com/CodeEditorLand/Cache/issues)

---

## Reference Links 🔗

[Air]: https://github.com/CodeEditorLand/Air
[Cache]: https://github.com/CodeEditorLand/Cache
[Cocoon]: https://github.com/CodeEditorLand/Cocoon
[Common]: https://github.com/CodeEditorLand/Common
[Echo]: https://github.com/CodeEditorLand/Echo
[Editor]: https://github.com/DependencyCodeEditorLand/Editor
[Exchange]: https://github.com/CodeEditorLand/Exchange
[Grove]: https://github.com/CodeEditorLand/Grove
[Land]: https://github.com/CodeEditorLand/Land
[Maintain]: https://github.com/CodeEditorLand/Maintain
[Mist]: https://github.com/CodeEditorLand/Mist
[Mountain]: https://github.com/CodeEditorLand/Mountain
[Rest]: https://github.com/CodeEditorLand/Rest
[SideCar]: https://github.com/CodeEditorLand/SideCar
[Sky]: https://github.com/CodeEditorLand/Sky
[Vine]: https://github.com/CodeEditorLand/Vine
[Water]: https://github.com/CodeEditorLand/Water
[Wind]: https://github.com/CodeEditorLand/Wind
[Worker]: https://github.com/CodeEditorLand/Worker
