//! # PathCanon::CacheStat: canonicalisation cache occupancy
//!
//! ## Contract
//!
//! - `Struct { Entries, WeightedSize }`: the occupancy body returned by
//!   `PathCanon::Stat::Fn`; `PathCacheStatKind`/`PathCacheStat` are the
//!   canonical Container measurement row.
//! - `MUST` report both a count and a size, so an entry count is never
//!   presented as a memory cost.
//!
//! ## Limits
//!
//! - `WeightedSize` is moka's byte estimate, not a measured allocation size.

/// Occupancy snapshot returned by [`super::Stat::Fn`].
///
/// Records the entry count and weighted-size estimate from the moka
/// cache at the moment the snapshot was taken.
///
/// # Examples
///
/// ```rust,no_run
/// use Cache::PathCanon::CacheStat;
///
/// let Snapshot =
/// 	CacheStat::PathCanonCacheStatRow { Entries: 42, WeightedSize: 65536 };
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PathCanonCacheStatRow {
	/// Number of entries currently held in the cache.
	pub Entries: usize,

	/// Total weighted size (byte-estimate) of all cached entries.
	pub WeightedSize: usize,
}

// Kind subject for one canonical-path cache occupancy measurement row.
Common::Define_Notice_Kind!(
	PathCacheStatKind,
	"PathCacheStat",
	PathCanonCacheStatRow,
	Columns = ["Entries", "WeightedSize"]
);

/// Canonical Container measurement row for one canonical-path cache occupancy
/// snapshot.
pub type PathCacheStat = Common::Notice::Container<PathCacheStatKind>;
