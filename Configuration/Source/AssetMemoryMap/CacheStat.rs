//! # AssetMemoryMap::CacheStat: asset cache occupancy
//!
//! ## Contract
//!
//! - `Struct { Entries, BrotliEntries, Bytes, BrotliBytes }`: the occupancy
//!   snapshot returned by `AssetMemoryMap::Stat::Fn`.
//! - `MUST` report both an entry count and byte totals, so a byte total cannot
//!   be mistaken for a number of assets.
//!
//! ## Limits
//!
//! - Snapshot only: values describe the map at one instant and are not updated
//!   afterwards.

/// Occupancy snapshot returned by [`super::Stat::Fn`].
///
/// Records the entry and byte totals, including how many entries have a
/// brotli sibling and how many brotli bytes those siblings hold, at the
/// moment the snapshot was taken.
///
/// # Examples
///
/// ```rust,no_run
/// use Cache::AssetMemoryMap::CacheStat;
///
/// let Snapshot = CacheStat::Struct {
/// 	Entries:128,
/// 	BrotliEntries:96,
/// 	Bytes:80_000_000,
/// 	BrotliBytes:32_000_000,
/// };
/// ```
#[derive(Debug, Clone, Copy)]
pub struct Struct {

	/// Number of entries currently in the cache.
	pub Entries:usize,

	/// Number of entries that have a brotli-precompressed sibling.
	pub BrotliEntries:usize,

	/// Total uncompressed bytes across all entries.
	pub Bytes:usize,

	/// Total precompressed brotli bytes across all brotli entries.
	pub BrotliBytes:usize,
}
