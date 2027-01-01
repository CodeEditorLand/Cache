# Cache - Deep Dive

This document is the technical deep dive for the [`Cache`][Cache] 📦 Element.
[**Cache**][Cache] 📦 provides the process-wide caching primitives of the
[**Land**][Land] 🏞️ Code Editor: a memory-mapped asset cache and a bounded
canonical-path cache.

Everything below is checked against the crate's own `Configuration/Source/`
tree. Where a module is named, it exists; where a behaviour is described, it is
the behaviour the code implements.

---

## Table of Contents 📑

1. [Overview](#overview)
2. [Asset Memory Map](#asset-memory-map)
3. [Path Canon](#path-canon)
4. [Assembly and Boundary](#assembly-and-boundary)
5. [Data Flow](#data-flow)
6. [Tests](#tests)
7. [Configuration](#configuration)
8. [Related Documentation](#related-documentation)

---

## Overview 📋

[**Cache**][Cache] 📦 is a single library target named [`Cache`][Cache] 📦,
rooted at `Configuration/Source/Library.rs`. It exposes two independent caches:

- `AssetMemoryMap` - maps static asset files into memory and hands out borrowed
  slices, with an optional pre-compressed `.br` sibling, a weak ETag and a
  mapped-byte budget.
- `PathCanon` - resolves lexical paths to canonical paths through
  `dunce::canonicalize` and remembers both successes and failures.

| Item         | Value                                                                                                                                      |
| ------------ | ------------------------------------------------------------------------------------------------------------------------------------------ |
| Library      | [`Cache`][Cache] 📦 at `Configuration/Source/Library.rs`                                                                                   |
| Build script | `Configuration/Build.rs`; emits the package version and build identity through `Identity`                                                  |
| Edition      | `Rust` 2024                                                                                                                                |
| Layout       | `Configuration/Source/` for code, `Test/` for integration tests                                                                            |
| Dependencies | [`Common`][Common] 🧑🏻‍🏭, `Composite`, `Compositional`, `Hosted`, `Lexeme`; `bbtree`, `dunce`, `log`, `memmap2`, `moka`, `once_cell`, `tokio` |
| Assembly     | `Configuration/Source/Assembly.rs`: materials `AssetMemoryMap` and `PathCanon`, requires `clock`, provides `asset-map` and `path-canon`    |
| Boundary     | `Configuration/Source/Boundary.rs`: product-plane gate delegated to `Common::Boundary`                                                     |
| Tests        | `Test/Assembly.rs`, `Test/Boundary.rs` and the `cfg(test)` `Test` module                                                                   |

The crate root declares `Template`, `AssetMemoryMap`, `Assembly`, `Boundary`,
`PathCanon` and the `cfg(test)` `Test` module.
`Configuration/Source/Template.rs` holds the local `C` lexeme;
`Source/Template.rs` is the Element index card source.

Both caches are additive acceleration layers. Disabling either one leaves
behaviour correct; consumers fall through to direct filesystem work. Neither
cache writes files: state is process memory only. [`Cache`][Cache] 📦 emits no
OTLP or analytics telemetry; it writes diagnostic lines through the `log` crate
under the `asset-cache` and `path-canon` targets.

---

## Asset Memory Map 🗺️

### The Map 🧭

`Configuration/Source/AssetMemoryMap/Map.rs` owns the process-wide map. It is an
ordered `BBTreeMap` keyed by `PathBuf` with `Arc<Entry::AssetMemoryMapEntryRow>`
values, created once on first access through `OnceLock` and guarded by an
`RwLock`. Reads take the read lock; insertion and eviction take one write lock.

**`Configuration/Source/AssetMemoryMap/Map.rs`**

```rust
pub fn Fn() -> &'static RwLock<BBTreeMap<PathBuf, Arc<Entry::AssetMemoryMapEntryRow>>>
```

`Map::Insert::Fn` inserts an entry under a path and then calls
`EvictOverBudget::Fn` under the same write lock, so the map owns the byte budget
rather than trusting every caller to evict afterwards. It never evicts the path
it just inserted and returns the entry that previously occupied that path.

`Budget::Fn` reads `LAND_ASSET_CACHE_MAX_BYTES` on every call. A value that
parses to a positive `usize` wins; an unset, non-numeric or zero value falls
back to `DefaultBudget::Const`, which is `256 * 1024 * 1024` bytes.
`EntryBytes::Fn` counts the main mapping plus any Brotli sibling mapping.
`EvictOverBudget::Fn` sums those bytes over the map and, when the total exceeds
the budget, sorts the other entries by `LastUsedTick` and removes the
least-recently-used entries until the total fits. An entry that alone exceeds
the budget is kept because the just-inserted path is excluded from eviction.

Eviction runs only from `Insert`. `Clear` and `Invalidate` still remove entries
explicitly. A caller that takes the lock and mutates the map directly opts out
of the budget.

| Child             | Responsibility                                                                              |
| ----------------- | ------------------------------------------------------------------------------------------- |
| `Budget`          | Reads `LAND_ASSET_CACHE_MAX_BYTES`; positive parse wins, otherwise the default              |
| `DefaultBudget`   | `256 * 1024 * 1024` bytes                                                                   |
| `EntryBytes`      | Main mapping plus any Brotli sibling mapping                                                |
| `EvictOverBudget` | Least-recently-used eviction until total mapped bytes fit the budget, never evicting `Keep` |
| `Insert`          | Inserts an entry and runs eviction under one write lock; returns the replaced entry         |

### Entry 📄

`Configuration/Source/AssetMemoryMap/Entry.rs` defines one mapped asset.

**`Configuration/Source/AssetMemoryMap/Entry.rs`**

```rust
pub struct Struct {
    pub Mapping: Mmap,
    pub MIME: &'static str,
    pub Length: usize,
    pub Brotli: Option<Mmap>,
    pub ETag: String,
    pub LastUsed: std::sync::atomic::AtomicU64,
}
```

The entry keeps the metadata computed once at load time. `AsSlice` borrows the
whole mapping, `AsBrotliSlice` borrows the Brotli sibling when present,
`BrotliLength` reports the sibling's byte length, `Touch` records a use tick and
`LastUsedTick` reads it, `WeakETag` derives `W/"<mtime-ms-hex>-<size-hex>"` from
file metadata, and `MatchesWeakETag` compares a candidate against the entry's
weak ETag using RFC 9110 weak comparison, ignoring an optional `W/` prefix on
either side.

> [!IMPORTANT]
>
> The entry never copies the file: the slices borrow the `Mmap`, so the caller
> must keep the `Arc<Entry::AssetMemoryMapEntryRow>` alive while any slice is
> used. `ETag` is a weak validator from mtime and size at map time;
> `MatchesWeakETag` never upgrades it to a strong comparison. The file must not
> be truncated underneath the mapping for its lifetime.

### Load Or Insert 🔄

`Configuration/Source/AssetMemoryMap/LoadOrInsert.rs` fetches an asset. A hit
returns the cached entry after touching its use tick, so repeated calls on one
cached path return the same `Arc`. A miss opens the file, reads metadata,
derives the weak ETag, maps the file with `memmap2::Mmap::map`, attempts to map
`<path>.br`, computes the MIME type, creates the entry with the next monotonic
tick, inserts it through `Map::Insert::Fn` and returns the `Arc`.

A missing `<path>.br` sibling is ignored, never an error. An unreadable or
unmappable file is an `io::Error`. Concurrent misses may map the file twice; the
last insert wins and both callers receive a valid entry. The caller agrees the
file is read-only for the mapping lifetime.

`Configuration/Source/AssetMemoryMap/LoadOrInsert/Tick.rs` is a process-local
atomic counter starting at 1; it supplies the use tick for both a fresh entry
and a cache hit.

### MIME From Extension 🏷️

`Configuration/Source/AssetMemoryMap/MIMEFromExtension.rs` maps a file extension
to an IANA media type with the charset included for textual formats. The match
is case-insensitive; an unknown or absent extension falls back to
`application/octet-stream`. The table is fixed:

| Extensions                    | Media type                              |
| ----------------------------- | --------------------------------------- |
| `js`, `mjs`, `cjs`            | `application/javascript; charset=utf-8` |
| `css`                         | `text/css; charset=utf-8`               |
| `html`, `htm`                 | `text/html; charset=utf-8`              |
| `json`, `map`                 | `application/json; charset=utf-8`       |
| `svg`                         | `image/svg+xml`                         |
| `png`                         | `image/png`                             |
| `jpg`, `jpeg`                 | `image/jpeg`                            |
| `gif`                         | `image/gif`                             |
| `webp`                        | `image/webp`                            |
| `woff`                        | `font/woff`                             |
| `woff2`                       | `font/woff2`                            |
| `ttf`                         | `font/ttf`                              |
| `otf`                         | `font/otf`                              |
| `wasm`                        | `application/wasm`                      |
| `ico`                         | `image/x-icon`                          |
| `txt`                         | `text/plain; charset=utf-8`             |
| `md`                          | `text/markdown; charset=utf-8`          |
| anything else or no extension | `application/octet-stream`              |

### Statistics, Invalidation and Clear 📊

`Configuration/Source/AssetMemoryMap/Stat.rs` holds the map's read lock while
scanning every entry and sums the entry count, uncompressed bytes, Brotli entry
count and Brotli bytes into `CacheStat::AssetMemoryMapCacheStat`. `CacheStat`
reports both counts and byte totals, so a byte total is never mistaken for a
number of assets. The snapshot describes the map at one instant and is not
updated afterwards.

`Invalidate::Fn` removes the entry for one exact key and returns it when
present; another spelling of the same file stays cached. `Clear::Fn` collects
the keys present under the write lock and removes them; it leaves the map empty
for every entry that existed when the scan ran, but it is not atomic against
concurrent loads. Subsequent requests reload removed files on first access.

### Invariants and Limits 🛡️

- The cache is additive: a missing or failed asset load falls through to the
  caller's own I/O.
- The byte budget is enforced only from `Map::Insert`; direct map mutation opts
  out.
- Eviction is least-recently-used by tick across the whole map and counts both
  the main mapping and any Brotli sibling mapping.
- The just-inserted path is never evicted by its own insertion; an entry that
  alone exceeds the budget is kept.
- `Budget::Fn` reads the environment on every call; invalid or zero values fall
  back to the default.
- `Stat` holds the read lock while summing, so a concurrent write waits.
- `Clear` is not atomic against concurrent loads.
- `Invalidate` removes only the exact key; another spelling of the same file
  stays cached.
- `ETag` is weak and derived from mtime and size at map time; freshness beyond
  that is not guaranteed.
- MIME mapping is a fixed table; any extension outside it shares the
  `application/octet-stream` fallback.
- [`Cache`][Cache] 📦 does not create `.br` files; it consumes existing siblings
  only.

---

## Path Canon 🧭

### The Store 🗂️

`Configuration/Source/PathCanon/Cache.rs` owns the single process-wide cache.

**`Configuration/Source/PathCanon/Cache.rs`**

```rust
pub static Static:Lazy<Cache<PathBuf, Result<PathBuf, Failure::CacheFailure>>> =
    Lazy::new(|| {
        Cache::builder()
            .max_capacity(8192)
            .time_to_idle(Duration::from_secs(60))
            .build()
    });
```

The key is the lexical input `PathBuf`; the value is either the canonical
`PathBuf` or a remembered failure. The cache is created once on first access via
`Lazy` with a capacity of 8 192 entries and a 60-second `time_to_idle` that
resets on every access. There is no second instance to construct. Entries leave
only by the idle TTL, capacity pressure, `Invalidate` or `Clear`.

### Canonicalize and Failures ❌

`Configuration/Source/PathCanon/Canonicalize.rs` returns the cached canonical
form of a path or runs `dunce::canonicalize` on a miss. A cached success is
returned directly; a cached failure is rebuilt from its remembered kind and
message. On a miss, a success is inserted as `Ok(canonical)` and a failure is
captured as `Err(Failure::CacheFailure)` and inserted before the original error
is returned.

**`Configuration/Source/PathCanon/Canonicalize.rs`**

```rust
pub fn Fn(Path:&Path) -> std::io::Result<PathBuf>
```

`Failure::CacheFailure` in `Configuration/Source/PathCanon/Cache/Failure.rs`
keeps only `Kind` and `Message`; `Capture` converts an `std::io::Error` into
that shape and `IntoError` rebuilds an equivalent error. The original raw OS
code is not preserved.

Failures are cached for the same 60-second idle TTL. A path created after a
failed lookup stays refused until the entry expires or `Invalidate` or `Clear`
drops it. A cached result can be stale until the idle TTL or an explicit
invalidation. `CanonicalizeUncached::Fn` calls `dunce::canonicalize` directly
and never reads or writes the cache.

`dunce::canonicalize` is preferred over `std::fs::canonicalize` because it
avoids the `\\?\` UNC prefix on Windows; the underlying syscall on macOS and
Linux is identical.

### Invalidation and Statistics 📈

`Invalidate::Fn` invalidates the cache entry keyed by one exact lexical path and
touches no other key. A different spelling of the same file stays cached until
the idle TTL or `Clear`. `Clear::Fn` invalidates every entry; moka invalidation
is not a synchronous memory reclaim, so entries become invalid at once and are
dropped as the cache processes them.

`Configuration/Source/PathCanon/Stat.rs` settles pending maintenance with
`run_pending_tasks()`, then reads `entry_count()` and `weighted_size()` from the
cache. `CacheStat::PathCanonCacheStatRow` reports `Entries` and `WeightedSize`.
`WeightedSize` is moka's byte estimate, not a measured allocation size. The
snapshot may briefly block the cache while pending maintenance settles.

### Diagnostic Logger 📡

`Configuration/Source/PathCanon/SpawnDiagnosticLogger.rs` spawns a `Tokio` task
that logs `Stat::Fn()` at `debug` under the `path-canon` target every 30
seconds. The first log is emitted after the first 30-second interval. The
`JoinHandle` is discarded, so the caller cannot await or cancel the task, and it
runs until the runtime shuts down.

Calling it outside an active `Tokio` runtime logs a warning on the `path-canon`
target and returns; diagnostics are optional, so a missing reactor degrades to a
no-op rather than panicking.

### Invariants and Limits 🛡️

- One process-wide static; there is no second instance.
- Keys are lexical input paths; only the exact key is invalidated.
- Both successes and failures are cached for the same idle TTL.
- A remembered failure keeps only its error kind and message; the raw OS code is
  not preserved.
- Cached results and failures can be stale until the idle TTL, `Invalidate` or
  `Clear`.
- `CanonicalizeUncached` never reads or writes the cache.
- `Clear` invalidates entries immediately but does not synchronously reclaim
  memory.
- `Stat` runs pending maintenance synchronously and may briefly block the cache.
- `WeightedSize` is a moka estimate, not a measured allocation size.
- `SpawnDiagnosticLogger` never panics outside a runtime and its task cannot be
  cancelled by the caller.

---

## Assembly and Boundary 🧩

`Configuration/Source/Assembly.rs` declares the Element through
`Compositional::Element_Assembly!`:

| Material         | Division | Operation | Input  | Output  |
| ---------------- | -------- | --------- | ------ | ------- |
| `AssetMemoryMap` | Archive  | `Store`   | `path` | `bytes` |
| `PathCanon`      | Archive  | `Index`   | `path` | `path`  |

The assembly requires `clock` and provides `asset-map` and `path-canon`.
`Test/Assembly.rs` runs `Compositional::Element_Assembly_Test!(Cache, "Cache")`
to fold and validate the declaration. [`Exchange`][Exchange] 🔁's generated
catalog records the same materials, required provider and capability keys.

`Configuration/Source/Boundary.rs` is the product-plane boundary gate. It
delegates every rule to `Common::Boundary`: `Report::Fn(CacheRoot)` scans the
tree with the silent-null scan enabled, and `Check::Fn(CacheRoot)` delegates to
`Common::Boundary::Check_Named(CacheRoot, "cache", true)`, refusing as
`cache_boundary refused: <detail>`. The gate scans text rather than a `Rust` AST
and strips `//` comments outside string and char literals. [`Cache`][Cache] 📦
has no generated tree, so the gate does not read [`Water`][Water] 💧 ledgers.

`Configuration/Source/Boundary/Constants/Forbidden_Deps.rs` and
`Forbidden_Tokens.rs` are views of `Common::Boundary::FORBIDDEN_DEPS` and
`Common::Boundary::FORBIDDEN_TOKENS`; [`Common`][Common] 🧑🏻‍🏭 owns both lists.
`Test/Boundary.rs` runs `Common::Boundary_Tests!(Cache)`.

---

## Data Flow 📊

### Asset Miss with Budget Eviction ♻️

```mermaid
sequenceDiagram
    participant Handler as Mountain scheme handler
    participant Load as LoadOrInsert
    participant Map as Map
    participant Evict as EvictOverBudget
    participant Budget as Budget::Fn

    Handler->>Load: Fn(path)
    Load->>Map: read().get(path)
    alt hit
        Map-->>Load: Arc<Entry::AssetMemoryMapEntryRow>
        Load->>Load: Touch(next tick)
    else miss
        Load->>Load: open, metadata, WeakETag, Mmap, optional .br, MIME
        Load->>Map: Insert::Fn(path, entry)
        Map->>Map: write lock; insert
        Map->>Evict: Fn(map, Keep = path)
        Evict->>Budget: Fn()
        Budget-->>Evict: positive env value or 256 MiB
        Evict->>Evict: sum EntryBytes; evict LRU entries until total <= budget
        Evict-->>Map: done
        Map-->>Load: previous entry or None
    end
    Load-->>Handler: Arc<Entry::AssetMemoryMapEntryRow>
    Handler->>Handler: AsSlice / AsBrotliSlice, MIME and ETag
```

### Path Failure Caching ❌

```mermaid
sequenceDiagram
    participant Gate as FS-scope security gate
    participant Canon as Canonicalize
    participant Store as PathCanon::Cache
    participant FS as dunce::canonicalize

    Gate->>Canon: Fn(path)
    Canon->>Store: Static.get(path)
    alt cached success
        Store-->>Canon: canonical path
        Canon-->>Gate: Ok(canonical)
    else cached failure
        Store-->>Canon: Failure::CacheFailure
        Canon-->>Gate: Err(rebuilt std::io::Error)
    else miss or expired
        Canon->>FS: canonicalize(path)
        alt success
            FS-->>Canon: canonical path
            Canon->>Store: insert Ok(canonical)
            Canon-->>Gate: Ok(canonical)
        else failure
            FS-->>Canon: std::io::Error
            Canon->>Store: insert Err(Failure::Capture(error))
            Canon-->>Gate: Err(original error)
        end
    end
```

The failure path is the reason `CanonicalizeUncached` exists: after a failed
lookup, a path created on disk stays refused through the cached failure until
the entry expires or is invalidated, while the uncached entry point sees the new
file.

---

## Tests 🧪

| Target        | Path                                                                                                                                                                                               | Covers                                                                                                           |
| ------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ---------------------------------------------------------------------------------------------------------------- |
| Unit tests    | `Configuration/Source/Test.rs` with `Configuration/Source/Test/AssetCache/`, `Configuration/Source/Test/PathCanon/`, `Configuration/Source/Test/MIME/` and `Configuration/Source/Test/Diagnostic/` | Asset cache entries, eviction, ETag, MIME, statistics, path cache success and failure, and the diagnostic logger |
| Assembly test | `Test/Assembly.rs`                                                                                                                                                                                 | `Compositional::Element_Assembly_Test!(Cache, "Cache")`                                                          |
| Boundary test | `Test/Boundary.rs`                                                                                                                                                                                 | `Common::Boundary_Tests!(Cache)`                                                                                 |

The in-crate tests run in one process against the real global caches. Every test
that touches a global cache holds the shared lock from
`Configuration/Source/Test/Support/Lock.rs`; temporary files are removed by the
`Drop` implementation in `Configuration/Source/Test/Support/Temp/ImplDrop.rs`;
and tests that set the asset budget use the guard in
`Configuration/Source/Test/Support/BudgetEnv/ImplDrop.rs`, which removes
`LAND_ASSET_CACHE_MAX_BYTES` when it drops.

| Test                                                                                               | Invariant                                                                                                                       |
| -------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------- |
| `Configuration/Source/Test/AssetCache/Entry/AssetCacheMapsAFileAndReusesTheEntry.rs`               | A mapped file returns the same cached entry on a second call                                                                    |
| `Configuration/Source/Test/AssetCache/Entry/AssetCacheBorrowsFileAndBrotliSlices.rs`               | `AsSlice`, `MIME`, `BrotliLength` and `AsBrotliSlice` report the mapped file and its `.br` sibling; a hit advances the use tick |
| `Configuration/Source/Test/AssetCache/Entry/AssetCacheRefusesMissingFilesAndMapsEmptyOnes.rs`      | A missing file is refused; an empty file maps                                                                                   |
| `Configuration/Source/Test/AssetCache/Entry/AssetCacheClearDropsEveryEntry.rs`                     | `Clear` drops every entry                                                                                                       |
| `Configuration/Source/Test/AssetCache/Entry/AssetCacheStatCountsEntriesAndBrotliBytes.rs`          | `Stat` counts entries and Brotli bytes                                                                                          |
| `Configuration/Source/Test/AssetCache/Eviction/AssetCacheEvictsTheLeastRecentlyUsedEntry.rs`       | With a small budget, touching the first entry protects it and the untouched entry is evicted                                    |
| `Configuration/Source/Test/AssetCache/Eviction/AssetCacheEvictionCountsBrotliBytes.rs`             | The budget counts the Brotli sibling bytes                                                                                      |
| `Configuration/Source/Test/AssetCache/Eviction/AssetCacheKeepsAnEntryThatAloneExceedsTheBudget.rs` | An entry larger than the budget is kept                                                                                         |
| `Configuration/Source/Test/AssetCache/Eviction/AssetCacheIgnoresInvalidOrZeroBudget.rs`            | A non-numeric or zero budget falls back to the default                                                                          |
| `Configuration/Source/Test/AssetCache/Eviction/AssetCacheMapInsertOwnsBudgetEviction.rs`           | `Map::Insert` itself runs eviction and returns the replaced entry                                                               |
| `Configuration/Source/Test/AssetCache/ETag/AssetCacheETagIsAWeakMtimeSizeDigest.rs`                | The weak ETag is derived from mtime and size                                                                                    |
| `Configuration/Source/Test/AssetCache/ETag/AssetCacheWeakETagComparesIgnoringTheWeakPrefix.rs`     | Weak comparison ignores an optional `W/` prefix                                                                                 |
| `Configuration/Source/Test/MIME/MIMETypesAreMappedAndUnknownFallsBack.rs`                          | Known extensions map and unknown extensions fall back to `application/octet-stream`                                             |
| `Configuration/Source/Test/MIME/MIMETypesCoverTheTableAndIgnoreExtensionCase.rs`                   | The table is covered and extension matching is case-insensitive                                                                 |
| `Configuration/Source/Test/PathCanon/PathCanonCachesTheCanonicalForm.rs`                           | A resolved path is cached and reused                                                                                            |
| `Configuration/Source/Test/PathCanon/PathCanonCachesAFailureUntilInvalidated.rs`                   | A failed resolution is remembered even after the file appears; `Invalidate` drops it; the uncached call sees the file           |
| `Configuration/Source/Test/PathCanon/PathCanonClearEmptiesTheCache.rs`                             | `Clear` empties the path cache                                                                                                  |
| `Configuration/Source/Test/PathCanon/PathCanonRefusesAMissingPath.rs`                              | A missing path is refused                                                                                                       |
| `Configuration/Source/Test/Diagnostic/SpawnDiagnosticLoggerDegradesWithoutARuntime.rs`             | The diagnostic logger warns and no-ops without a runtime instead of panicking                                                   |

---

## Configuration ⚙️

| Setting                | Value                                                                                                 | Source file                                                                                                           |
| ---------------------- | ----------------------------------------------------------------------------------------------------- | --------------------------------------------------------------------------------------------------------------------- |
| Asset byte budget      | `LAND_ASSET_CACHE_MAX_BYTES` when it parses to a positive number; otherwise `256 MiB`                 | `Configuration/Source/AssetMemoryMap/Map/Budget.rs`, `Configuration/Source/AssetMemoryMap/Map/DefaultBudget.rs`       |
| Asset eviction         | least-recently-used by use tick on `Map::Insert`; counts Brotli bytes; never evicts the inserted path | `Configuration/Source/AssetMemoryMap/Map/EvictOverBudget.rs`, `Configuration/Source/AssetMemoryMap/Map/EntryBytes.rs` |
| Path cache capacity    | `8 192` entries                                                                                       | `Configuration/Source/PathCanon/Cache.rs`                                                                             |
| Path cache idle expiry | `60` seconds, reset on access                                                                         | `Configuration/Source/PathCanon/Cache.rs`                                                                             |
| Path failure caching   | failures cached for the same idle TTL; `Invalidate` and `Clear` drop them                             | `Configuration/Source/PathCanon/Canonicalize.rs`, `Configuration/Source/PathCanon/Cache/Failure.rs`                   |
| Diagnostic logger      | 30-second `debug` log under the `path-canon` target; warning and no-op without a `Tokio` runtime      | `Configuration/Source/PathCanon/SpawnDiagnosticLogger.rs`                                                             |
| Brotli sibling         | optional `<file>.br`; missing sibling is ignored; [`Cache`][Cache] 📦 does not create it              | `Configuration/Source/AssetMemoryMap/LoadOrInsert.rs`                                                                 |
| MIME mapping           | fixed case-insensitive table; unknown extension falls back to `application/octet-stream`              | `Configuration/Source/AssetMemoryMap/MIMEFromExtension.rs`                                                            |

[`Cache`][Cache] 📦 has no configuration file and reads no environment variable
other than `LAND_ASSET_CACHE_MAX_BYTES`. The budget is read on every
`Budget::Fn` call; a non-numeric or zero value falls back to the default.
[`Cache`][Cache] 📦 writes no files, owns no network socket and emits no
telemetry. Its only diagnostic output is through `log` under the `asset-cache`
and `path-canon` targets.

---

## Related Documentation 📚

- [Cache Architecture][CacheArch] - module map, data flow, configuration and
  consumers
- [Cache README][CacheReadme] - documentation index, shape, source map and
  boundaries
- [Mountain][MountainArch] ⛰️ - primary consumer
- [Wind][WindArch] 🍃 - indirect consumer through [`Mountain`][Mountain] ⛰️
- [Common][CommonArch] 🧑🏻‍🏭 - shared boundary and types
- [Land Architecture][LandArch] - system architecture
- [BuildPipeline][LandBuild] - build pipeline

---

**Project Maintainers:** Source Open
([Source/Open@Editor.Land](mailto:Source/Open@Editor.Land)) |
[GitHub Repository](https://github.com/CodeEditorLand/Cache) |
[Report an Issue](https://github.com/CodeEditorLand/Cache/issues)

---

## Reference Links 🔗

[Air]:
	https://github.com/CodeEditorLand/Air/blob/Current/Documentation/GitHub/README.md
[Cache]:
	https://github.com/CodeEditorLand/Cache/blob/Current/Documentation/GitHub/README.md
[Cocoon]:
	https://github.com/CodeEditorLand/Cocoon/blob/Current/Documentation/GitHub/README.md
[Common]:
	https://github.com/CodeEditorLand/Common/blob/Current/Documentation/GitHub/README.md
[Echo]:
	https://github.com/CodeEditorLand/Echo/blob/Current/Documentation/GitHub/README.md
[Editor]: https://github.com/DependencyCodeEditorLand/Editor
[Exchange]:
	https://github.com/CodeEditorLand/Exchange/blob/Current/Documentation/GitHub/README.md
[Grove]:
	https://github.com/CodeEditorLand/Grove/blob/Current/Documentation/GitHub/README.md
[Land]: https://github.com/CodeEditorLand/Land
[Maintain]:
	https://github.com/CodeEditorLand/Maintain/blob/Current/Documentation/GitHub/README.md
[Mist]:
	https://github.com/CodeEditorLand/Mist/blob/Current/Documentation/GitHub/README.md
[Mountain]:
	https://github.com/CodeEditorLand/Mountain/blob/Current/Documentation/GitHub/README.md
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
[Worker]:
	https://github.com/CodeEditorLand/Worker/blob/Current/Documentation/GitHub/README.md
[CacheArch]:
	https://github.com/CodeEditorLand/Cache/blob/Current/Documentation/GitHub/Architecture.md
[CacheReadme]:
	https://github.com/CodeEditorLand/Cache/blob/Current/Documentation/GitHub/README.md
[MountainArch]:
	https://github.com/CodeEditorLand/Mountain/blob/Current/Documentation/GitHub/Architecture.md
[WindArch]:
	https://github.com/CodeEditorLand/Wind/blob/Current/Documentation/GitHub/Architecture.md
[CommonArch]:
	https://github.com/CodeEditorLand/Common/blob/Current/Documentation/GitHub/Architecture.md
[LandArch]:
	https://github.com/CodeEditorLand/Land/blob/Current/Documentation/GitHub/Architecture.md
[LandBuild]:
	https://github.com/CodeEditorLand/Land/blob/Current/Documentation/GitHub/BuildPipeline.md
