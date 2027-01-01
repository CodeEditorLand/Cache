# Cache Architecture

[`Cache`][Cache] 📦 is the process-wide caching crate for [`Land`][Land] 🏞️. It
exposes two independent caches that any embedder can use:

- `AssetMemoryMap` - memory-mapped, borrowed-slice access to bundled static
  assets
- `PathCanon` - a bounded canonical-path lookup store for file-system security
  gates

The crate is declared in `Cargo.toml` with a single library target named
[`Cache`][Cache] 📦 rooted at [`Configuration/Source/Library.rs`][CacheLibrary].

---

## Table of Contents 📑

1. [Overview](#overview)
2. [Architecture](#architecture)
3. [Module Map](#module-map)
4. [Data Flow](#data-flow)
5. [Configuration](#configuration)
6. [In the Land Project](#in-the-land-project)
7. [Related Documentation](#related-documentation)

---

## Overview 📋

[`Cache`][Cache] 📦 remembers work the editor has already done so it is not
repeated. Both caches are additive acceleration layers:

| Attribute        | Value                                                                                        |
| ---------------- | -------------------------------------------------------------------------------------------- |
| Language         | `Rust` (edition 2024)                                                                        |
| Crate type       | Library ([`Cache`][Cache] 📦)                                                                |
| Entry point      | `Configuration/Source/Library.rs`                                                            |
| Caching backends | `BBTreeMap` + `memmap2` for assets; `moka` for paths                                         |
| Consumers        | [`Mountain`][Mountain] ⛰️ (scheme handler and path security), any [`Land`][Land] 🏞️ embedder |

Two facts decide how the rest of this document is organised:

- The two caches are independent; disabling either one leaves behaviour correct,
  only slower.
- Each cache is a directory of single-purpose files, declared as modules in
  `Configuration/Source/Library.rs`.

```mermaid
graph TB
    subgraph Cache["Cache - Process-Wide Primitives"]
        subgraph Asset["AssetMemoryMap/"]
            MAP["Map - BBTreeMap behind RwLock"]
            ENTRY["Entry - Mmap, MIME, Brotli, ETag, use tick"]
            LOAD["LoadOrInsert - lazy load"]
            INSERT["Map/Insert - budget + LRU eviction"]
            STATS["CacheStat / Stat"]
            EVICT["Invalidate / Clear"]
            MIME["MIMEFromExtension"]
        end
        subgraph Path["PathCanon/"]
            PCACHE["Cache - moka, 8192 cap, 60s TTI"]
            CANON["Canonicalize - cached"]
            UNCACHED["CanonicalizeUncached - bypass"]
            PSTATS["CacheStat / Stat"]
            FAIL["Cache/Failure - remembered error"]
            LOGGER["SpawnDiagnosticLogger"]
        end
        MAP --> ENTRY
        MAP --> LOAD
        MAP --> INSERT
        MAP --> STATS
        MAP --> EVICT
        MAP --> MIME
        PCACHE --> CANON
        PCACHE --> PSTATS
        PCACHE --> FAIL
        PCACHE --> LOGGER
    end
    CONSUMER["Mountain scheme handler and FS-scope gates"] --> MAP
    CONSUMER --> CANON
    DISK["Workbench bundle and disk paths"] --> LOAD
    DISK --> UNCACHED
```

---

## Architecture 🏗️

`AssetMemoryMap` avoids the read-copy-allocate cycle for static files:

- [`Mountain`][Mountain] ⛰️'s `vscode-file://` scheme handler serves the bundled
  workbench assets through `AssetMemoryMap::LoadOrInsert::Fn`.
- A per-request `fs::read` pays a syscall, an allocation and a full copy;
  `memmap2::Mmap` hands the consumer a borrowed slice of file-backed pages.
- The operating system can evict those pages under memory pressure.
- An optional `<file>.br` sibling is loaded alongside the original file.
- [`Mountain`][Mountain] ⛰️'s scheme handler serves the pre-compressed bytes
  with `Content-Encoding: br` when the client offers Brotli; [`Cache`][Cache] 📦
  only consumes existing `.br` files and does not create them.
- `Map::Fn` returns the process-wide
  `RwLock<BBTreeMap<PathBuf, Arc<Entry::AssetMemoryMapEntryRow>>>`, created once
  on first access through `OnceLock`. Reads take the read lock; insert and
  eviction take one write lock.
- `Map::Insert::Fn` inserts an entry and then evicts least-recently-used entries
  while total mapped bytes (main mapping plus Brotli sibling) exceed
  `LAND_ASSET_CACHE_MAX_BYTES` (default 256 MiB). It never evicts the path it
  just inserted and returns the entry it replaced.
- Eviction runs only from `Insert`; `Clear` and `Invalidate` still remove
  entries explicitly. A caller that takes the lock and mutates the map directly
  opts out of the budget.
- The byte budget counts both the main mapping and any Brotli sibling mapping.
  An entry that alone exceeds the budget is kept because the just-inserted path
  is never evicted.

`Entry::AssetMemoryMapEntryRow` is one mapped asset: `Mapping`, `MIME`,
`Length`, optional `Brotli`, `ETag` and `LastUsed`. `AsSlice` borrows the whole
mapping, `AsBrotliSlice` borrows the Brotli sibling when present, `BrotliLength`
reports its byte length, `Touch` and `LastUsedTick` record and read the
monotonic use tick, `WeakETag` derives `W/"<mtime-ms-hex>-<size-hex>"` from file
metadata, and `MatchesWeakETag` performs RFC 9110 weak comparison while ignoring
an optional `W/` prefix on either side. The caller must keep the
`Arc<Entry::AssetMemoryMapEntryRow>` alive while any borrowed slice is used.
`ETag` is a weak validator from mtime and size at map time; `MatchesWeakETag`
never upgrades it to a strong comparison.

`LoadOrInsert::Fn` returns the cached entry for a path and touches its use tick
on a hit. On a miss it opens the file, reads metadata, derives the weak ETag,
maps the file, attempts to map `<path>.br`, computes the MIME type, inserts the
entry through `Map::Insert::Fn` and returns the `Arc`. A missing `.br` sibling
is ignored; an unreadable or unmappable file is an `io::Error`. Concurrent
misses may map the file twice, the last insert wins and both callers receive a
valid entry. The file must not be truncated under the mapping for its lifetime.

`MIMEFromExtension::Fn` maps a file extension to an IANA media type with the
charset included for textual formats. The match is case-insensitive and an
unknown or absent extension falls back to `application/octet-stream`. The table
covers JavaScript (`js`, `mjs`, `cjs`), CSS, HTML, JSON and source maps, SVG,
PNG, JPEG, GIF, WebP, WOFF, WOFF2, TTF, OTF, WebAssembly, ICO, plain text and
Markdown.

`Stat::Fn` scans the map under the read lock and returns
`CacheStat::AssetMemoryMapCacheStat` with `Entries`, `BrotliEntries`, `Bytes`
and `BrotliBytes`. `Invalidate::Fn` removes the exact key and returns the entry
when present. `Clear::Fn` collects keys under the write lock and removes them;
it is not atomic against concurrent loads. Occupancy totals are snapshots, not
hit/miss counters.

`PathCanon` collapses repeated path resolution:

- Keys are lexical `PathBuf` values; values are
  `Result<PathBuf, Failure::CacheFailure>` from `dunce::canonicalize`, including
  remembered failures.
- `PathCanon::Cache::Static` is a single process-wide
  `Lazy<moka::sync::Cache<PathBuf, Result<PathBuf, Failure::CacheFailure>>>`
  with a capacity of 8 192 entries and a 60-second `time_to_idle` reset on
  access.
- A hit skips the syscall; a miss runs the resolver and stores the answer. A
  failed resolution is remembered for the same idle TTL, so a path created after
  a failed lookup stays refused until the entry expires or `Invalidate`/`Clear`
  drops it.
- Entries leave by the idle TTL, capacity pressure, `Invalidate` or `Clear`.
- `Failure::CacheFailure` keeps only the error kind and message; `Capture`
  converts an `std::io::Error` to the stored shape and `IntoError` rebuilds an
  equivalent error. The original raw OS code is not preserved.
- `CanonicalizeUncached::Fn` calls `dunce::canonicalize` directly and never
  reads or writes the cache.
- `Invalidate::Fn` drops the exact lexical key; `Clear::Fn` invalidates every
  entry. Moka invalidation is not a synchronous memory reclaim: entries become
  invalid at once and are dropped as the cache processes them.
- `Stat::Fn` settles pending maintenance with `run_pending_tasks`, then reads
  the cache's own `entry_count` and `weighted_size`; `WeightedSize` is moka's
  byte estimate, not a measured allocation size.
- `SpawnDiagnosticLogger::Fn` spawns a task that logs `Stat::Fn()` at `debug`
  under the `path-canon` target every 30 seconds when a `Tokio` runtime is
  active. The first log is emitted after the first interval, the `JoinHandle` is
  discarded, and calling it outside a runtime logs a warning and returns without
  panicking.

| [`Cache`][Cache] 📦 | Backing store                                                        | Capacity                                                              | Freshness rule                                                                                                 |
| ------------------- | -------------------------------------------------------------------- | --------------------------------------------------------------------- | -------------------------------------------------------------------------------------------------------------- |
| `AssetMemoryMap`    | `RwLock<BBTreeMap<PathBuf, Arc<Entry::AssetMemoryMapEntryRow>>>`     | mapped-byte budget from `LAND_ASSET_CACHE_MAX_BYTES`, default 256 MiB | least-recently-used by use tick on `Map::Insert`; manual `Invalidate` / `Clear`; weak ETag from mtime and size |
| `PathCanon`         | `moka::sync::Cache<PathBuf, Result<PathBuf, Failure::CacheFailure>>` | `8 192` entries                                                       | `time_to_idle = 60s` reset on access; failures cached; manual `Invalidate` / `Clear`                           |

---

## Module Map 🗺️

Every path below exists in the source tree. Paths are relative to the Element
root.

| Path                                                           | Purpose                                                                                                                                                                             |
| -------------------------------------------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `Configuration/Source/Library.rs`                              | Crate root; declares `Template`, `AssetMemoryMap`, `Assembly`, `Boundary`, `PathCanon` and the `cfg(test)` `Test` module                                                            |
| `Configuration/Source/AssetMemoryMap.rs`                       | Module root; declares `CacheStat`, `Clear`, `Entry`, `Invalidate`, `LoadOrInsert`, `Stat`, `Map` and `MIMEFromExtension`                                                            |
| `Configuration/Source/AssetMemoryMap/Map.rs`                   | Process-global `RwLock<BBTreeMap<PathBuf, Arc<Entry::AssetMemoryMapEntryRow>>>` behind `OnceLock`; declares `Budget`, `DefaultBudget`, `EntryBytes`, `EvictOverBudget` and `Insert` |
| `Configuration/Source/AssetMemoryMap/Map/Budget.rs`            | Reads `LAND_ASSET_CACHE_MAX_BYTES`; a positive parse wins, otherwise the default                                                                                                    |
| `Configuration/Source/AssetMemoryMap/Map/DefaultBudget.rs`     | Default mapped-byte budget, `256 * 1024 * 1024`                                                                                                                                     |
| `Configuration/Source/AssetMemoryMap/Map/EntryBytes.rs`        | Main mapping plus any Brotli sibling mapping                                                                                                                                        |
| `Configuration/Source/AssetMemoryMap/Map/EvictOverBudget.rs`   | Least-recently-used eviction until total mapped bytes fit the budget, never evicting `Keep`                                                                                         |
| `Configuration/Source/AssetMemoryMap/Map/Insert.rs`            | Inserts an entry and runs eviction under one write lock; returns the replaced entry                                                                                                 |
| `Configuration/Source/AssetMemoryMap/Entry.rs`                 | Per-asset `Struct` with `Mapping`, `MIME`, `Length`, optional `Brotli`, `ETag` and `LastUsed`; declares the entry methods                                                           |
| `Configuration/Source/AssetMemoryMap/Entry/AsSlice.rs`         | Borrows the whole mapping                                                                                                                                                           |
| `Configuration/Source/AssetMemoryMap/Entry/AsBrotliSlice.rs`   | Borrows the Brotli sibling when present                                                                                                                                             |
| `Configuration/Source/AssetMemoryMap/Entry/BrotliLength.rs`    | Byte length of the Brotli sibling                                                                                                                                                   |
| `Configuration/Source/AssetMemoryMap/Entry/LastUsedTick.rs`    | Reads the last use tick                                                                                                                                                             |
| `Configuration/Source/AssetMemoryMap/Entry/MatchesWeakETag.rs` | RFC 9110 weak ETag comparison, ignoring an optional `W/` prefix on either side                                                                                                      |
| `Configuration/Source/AssetMemoryMap/Entry/Touch.rs`           | Records a use tick                                                                                                                                                                  |
| `Configuration/Source/AssetMemoryMap/Entry/WeakETag.rs`        | Derives the weak validator `W/"<mtime-ms-hex>-<size-hex>"`                                                                                                                          |
| `Configuration/Source/AssetMemoryMap/LoadOrInsert.rs`          | Cached lookup or open, map, optional `.br` discovery and insert; declares `Tick`                                                                                                    |
| `Configuration/Source/AssetMemoryMap/LoadOrInsert/Tick.rs`     | Monotonic use tick starting at 1                                                                                                                                                    |
| `Configuration/Source/AssetMemoryMap/CacheStat.rs`             | Occupancy snapshot: `Entries`, `BrotliEntries`, `Bytes`, `BrotliBytes`                                                                                                              |
| `Configuration/Source/AssetMemoryMap/Stat.rs`                  | Scans the map under the read lock to produce `CacheStat`                                                                                                                            |
| `Configuration/Source/AssetMemoryMap/Invalidate.rs`            | Removes one exact key and returns the entry when present                                                                                                                            |
| `Configuration/Source/AssetMemoryMap/Clear.rs`                 | Removes every key present in the asset map                                                                                                                                          |
| `Configuration/Source/AssetMemoryMap/MIMEFromExtension.rs`     | Case-insensitive extension-to-MIME table with `application/octet-stream` fallback                                                                                                   |
| `Configuration/Source/PathCanon.rs`                            | Module root; declares `CacheStat`, `Canonicalize`, `CanonicalizeUncached`, `Clear`, `Invalidate`, `SpawnDiagnosticLogger`, `Stat` and the crate-private [`Cache`][Cache] 📦         |
| `Configuration/Source/PathCanon/Cache.rs`                      | `pub(crate)` `Static: Lazy<moka::sync::Cache<PathBuf, Result<PathBuf, Failure::CacheFailure>>>` with 8 192 capacity and 60-second idle expiry; declares `Failure`                   |
| `Configuration/Source/PathCanon/Cache/Failure.rs`              | Remembered failure shape: `Kind` and `Message`; declares `Capture` and `IntoError`                                                                                                  |
| `Configuration/Source/PathCanon/Cache/Failure/Capture.rs`      | Captures an `std::io::Error` as a clonable cache value                                                                                                                              |
| `Configuration/Source/PathCanon/Cache/Failure/IntoError.rs`    | Rebuilds an `std::io::Error` from the remembered failure                                                                                                                            |
| `Configuration/Source/PathCanon/Canonicalize.rs`               | Cached `dunce::canonicalize`; stores both successes and failures                                                                                                                    |
| `Configuration/Source/PathCanon/CanonicalizeUncached.rs`       | Bypass-cache `dunce::canonicalize`                                                                                                                                                  |
| `Configuration/Source/PathCanon/CacheStat.rs`                  | Occupancy snapshot: `Entries` and `WeightedSize`                                                                                                                                    |
| `Configuration/Source/PathCanon/Stat.rs`                       | Runs `run_pending_tasks` and reads `entry_count` and `weighted_size`                                                                                                                |
| `Configuration/Source/PathCanon/Invalidate.rs`                 | Invalidates one exact lexical key                                                                                                                                                   |
| `Configuration/Source/PathCanon/Clear.rs`                      | Invalidates every entry                                                                                                                                                             |
| `Configuration/Source/PathCanon/SpawnDiagnosticLogger.rs`      | Periodic `debug` statistics under the `path-canon` target; warns and no-ops without a `Tokio` runtime                                                                               |
| `Configuration/Source/Assembly.rs`                             | `Compositional::Element_Assembly!`: materials `AssetMemoryMap` and `PathCanon`, requires `clock`, provides `asset-map` and `path-canon`                                             |
| `Configuration/Source/Boundary.rs`                             | Product-plane boundary gate; declares `Check`, `Constants`, `Report`, `Scan` and `Summary`                                                                                          |
| `Configuration/Source/Boundary/Check.rs`                       | Hard gate; refuses as `cache_boundary refused: <detail>`                                                                                                                            |
| `Configuration/Source/Boundary/Report.rs`                      | Boundary report with the silent-null scan enabled                                                                                                                                   |
| `Configuration/Source/Boundary/Scan.rs`                        | Declares `Scan_Text`, `Deps_Of` and `Facades_Of`                                                                                                                                    |
| `Configuration/Source/Boundary/Constants/Forbidden_Deps.rs`    | View of `Common::Boundary::FORBIDDEN_DEPS`                                                                                                                                          |
| `Configuration/Source/Boundary/Constants/Forbidden_Tokens.rs`  | View of `Common::Boundary::FORBIDDEN_TOKENS`                                                                                                                                        |
| `Configuration/Source/Boundary/Summary.rs`                     | Type alias for `Common::Boundary::Summary`                                                                                                                                          |
| `Configuration/Source/Test.rs`                                 | `cfg(test)` test router: `AssetCache`, `Diagnostic`, `MIME`, `PathCanon` and `Support`                                                                                              |
| `Configuration/Source/Template.rs`                             | Local `C` lexeme                                                                                                                                                                    |
| `Configuration/Build.rs`                                       | Build script; emits the package version and build identity through `Identity`                                                                                                       |
| `Test/Assembly.rs`                                             | `Compositional::Element_Assembly_Test!(Cache, "Cache")`                                                                                                                             |
| `Test/Boundary.rs`                                             | `Common::Boundary_Tests!(Cache)`                                                                                                                                                    |
| `Source/Template.rs`                                           | Element index card source                                                                                                                                                           |

> [!NOTE]
>
> `Configuration/Source/Test/AssetCache/` and
> `Configuration/Source/Test/PathCanon/` hold the unit tests;
> `Configuration/Source/Test/Support/` holds the shared cache lock,
> temporary-file helper and budget-environment guard.

---

## Data Flow 📊

### Asset Serving Flow 📥

```mermaid
sequenceDiagram
    participant Handler as Mountain scheme handler
    participant Load as LoadOrInsert
    participant Map as AssetMemoryMap::Map
    participant Insert as Map::Insert
    participant Disk as Asset file on disk

    Handler->>Load: Fn(path)
    Load->>Map: read().get(path)
    alt entry present
        Map-->>Load: Arc<Entry::AssetMemoryMapEntryRow>
        Load->>Load: Touch(next use tick)
    else cache miss
        Load->>Disk: open, metadata, map file
        Load->>Disk: check for <path>.br sibling
        Disk-->>Load: mapped bytes + optional Brotli bytes
        Load->>Insert: Fn(path, entry)
        Insert->>Map: write lock; insert; EvictOverBudget(Keep = path)
        Map-->>Insert: previous entry or None
        Insert-->>Load: previous entry or None
    end
    Load-->>Handler: Arc<Entry::AssetMemoryMapEntryRow>
    Handler->>Handler: AsSlice / AsBrotliSlice, MIME and ETag
    Handler->>Handler: set Content-Encoding: br when offered
```

### Path Resolution Flow 🗂️

```mermaid
sequenceDiagram
    participant Gate as FS-scope security gate
    participant Canon as Canonicalize
    participant Store as PathCanon::Cache
    participant FS as dunce::canonicalize

    Gate->>Canon: lexical path
    Canon->>Store: Static.get(lexical path)
    alt cached success
        Store-->>Canon: canonical path
    else cached failure
        Store-->>Canon: remembered failure
        Canon-->>Gate: rebuilt std::io::Error
    else miss or expired
        Canon->>FS: resolve on filesystem
        FS-->>Canon: canonical path or error
        alt success
            Canon->>Store: insert Ok(canonical path)
            Canon-->>Gate: canonical path
        else failure
            Canon->>Store: insert Err(Failure::Capture(error))
            Canon-->>Gate: original std::io::Error
        end
    end
```

### Eviction Flow ♻️

```mermaid
sequenceDiagram
    participant Insert as Map::Insert
    participant Map as BBTreeMap
    participant Budget as Budget::Fn
    participant Evict as EvictOverBudget

    Insert->>Map: insert(path, entry)
    Insert->>Evict: Fn(map, Keep = path)
    Evict->>Budget: Fn()
    Budget-->>Evict: budget from LAND_ASSET_CACHE_MAX_BYTES or 256 MiB
    Evict->>Evict: sum EntryBytes for every entry
    alt total <= budget
        Evict-->>Insert: no eviction
    else total > budget
        Evict->>Evict: sort entries by LastUsedTick, excluding Keep
        Evict->>Map: remove least-recently-used until total <= budget
        Evict-->>Insert: done
    end
```

---

## Configuration ⚙️

[`Cache`][Cache] 📦 reads one environment variable and fixes the rest in source:

| Setting                | Value                                                                                                           | Source file                                                                                                           |
| ---------------------- | --------------------------------------------------------------------------------------------------------------- | --------------------------------------------------------------------------------------------------------------------- |
| Asset byte budget      | `LAND_ASSET_CACHE_MAX_BYTES` when it parses to a positive number; otherwise `256 MiB`                           | `Configuration/Source/AssetMemoryMap/Map/Budget.rs`, `Configuration/Source/AssetMemoryMap/Map/DefaultBudget.rs`       |
| Asset eviction         | least-recently-used by use tick on `Map::Insert`; counts Brotli bytes; never evicts the inserted path           | `Configuration/Source/AssetMemoryMap/Map/EvictOverBudget.rs`, `Configuration/Source/AssetMemoryMap/Map/EntryBytes.rs` |
| Asset explicit removal | `Invalidate` removes one exact key; `Clear` removes every key                                                   | `Configuration/Source/AssetMemoryMap/Invalidate.rs`, `Configuration/Source/AssetMemoryMap/Clear.rs`                   |
| Brotli sibling         | optional `<file>.br` beside the mapped file; missing sibling is ignored; [`Cache`][Cache] 📦 does not create it | `Configuration/Source/AssetMemoryMap/LoadOrInsert.rs`                                                                 |
| Path cache capacity    | `8 192` entries                                                                                                 | `Configuration/Source/PathCanon/Cache.rs`                                                                             |
| Path cache idle expiry | `60` seconds, reset on access                                                                                   | `Configuration/Source/PathCanon/Cache.rs`                                                                             |
| Path failure caching   | failures are cached for the same idle TTL; `Invalidate` and `Clear` drop them                                   | `Configuration/Source/PathCanon/Canonicalize.rs`, `Configuration/Source/PathCanon/Cache/Failure.rs`                   |
| Diagnostic logger      | 30-second `debug` log under the `path-canon` target; warning and no-op without a `Tokio` runtime                | `Configuration/Source/PathCanon/SpawnDiagnosticLogger.rs`                                                             |
| MIME mapping           | fixed case-insensitive table; unknown extension falls back to `application/octet-stream`                        | `Configuration/Source/AssetMemoryMap/MIMEFromExtension.rs`                                                            |

`Budget::Fn` reads the environment on every call. [`Cache`][Cache] 📦 writes no
files; its state is process memory only.

---

## In the Land Project 🔌

[`Cache`][Cache] 📦 is used on hot paths only:

| Consumer                                 | Cache used       | Pattern                                                                                                                                                    |
| ---------------------------------------- | ---------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------- |
| [`Mountain`][Mountain] ⛰️ scheme handler | `AssetMemoryMap` | Serves `vscode-file://` assets; calls `LoadOrInsert::Fn`, checks `Entry.ETag` for `If-None-Match`, and serves `AsBrotliSlice` when the request offers `br` |
| [`Mountain`][Mountain] ⛰️ path security  | `PathCanon`      | Resolves workspace folders and candidate paths through `Canonicalize::Fn` before prefix comparison                                                         |
| Any [`Land`][Land] 🏞️ embedder           | Both caches      | Depends on the crate and calls `Map::Fn`, `LoadOrInsert::Fn` or `Canonicalize::Fn`                                                                         |
| [`Wind`][Wind] 🍃                        | none directly    | Receives response bodies through [`Mountain`][Mountain] ⛰️'s scheme handler; it does not call [`Cache`][Cache] 📦 directly                                 |

[`Mountain`][Mountain] ⛰️ is the only Element that calls [`Cache`][Cache] 📦
directly in the workspace. Its scheme handler serves static assets through
`LoadOrInsert::Fn`, and its path-security gates resolve candidate paths and
workspace folders through `Canonicalize::Fn` before prefix comparison; those
call sites live in the [`Mountain`][Mountain] ⛰️ repository.

[`Exchange`][Exchange] 🔁's generated catalog records [`Cache`][Cache] 📦's
assembly: materials `AssetMemoryMap` and `PathCanon`, required provider `clock`,
and capabilities `asset-map` and `path-canon`.

---

## Related Documentation 📖

- [README.md][CacheReadme] - documentation index, shape, source map and
  boundaries
- [DeepDive.md][CacheDeep] - implementation paths, invariants and tests
- [Mountain][MountainArch] - primary consumer
- [Wind][WindArch] - indirect consumer through Mountain
- [Common][CommonArch] - shared boundary and types
- [Air][AirArch] - background daemon
- [Echo][EchoArch] - work-stealing task scheduler
- [Land Architecture][LandArch] - system architecture
- [BuildPipeline][LandBuild] - build pipeline

---

**Project Maintainers:** Source Open
([Source/Open@Editor.Land](mailto:Source/Open@Editor.Land)) | [GitHub
Repository][Cache] |
[Report an Issue](https://github.com/CodeEditorLand/Cache/issues)

---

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
[CacheLibrary]:
	https://github.com/CodeEditorLand/Cache/blob/Current/Configuration/Source/Library.rs
[CacheReadme]:
	https://github.com/CodeEditorLand/Cache/blob/Current/Documentation/GitHub/README.md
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
