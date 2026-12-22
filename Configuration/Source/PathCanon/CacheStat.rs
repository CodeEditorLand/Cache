//! # PathCanon::CacheStat: canonicalisation cache occupancy
//!
//! ## Contract
//!
//! - `Struct { Entries, WeightedSize }`: the occupancy snapshot returned by
//!   `PathCanon::Stat::Fn`.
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
/// let Snapshot = CacheStat::Struct { Entries:42, WeightedSize:65536 };
/// ```
#[derive(Debug, Clone, Copy)]
pub struct Struct {

	/// Number of entries currently held in the cache.
	pub Entries:usize,

	/// Total weighted size (byte-estimate) of all cached entries.
	pub WeightedSize:usize,
}
