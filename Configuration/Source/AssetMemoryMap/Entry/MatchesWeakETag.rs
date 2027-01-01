//! # AssetMemoryMap::Entry::MatchesWeakETag: weak ETag comparison
//!
//! ## Contract
//!
//! - `Fn(&self, Candidate) -> bool`: RFC 9110 weak comparison, ignoring an
//!   optional `W/` prefix on either side.
//!
//! ## Limits
//!
//! - Never upgrades the weak validator to a strong comparison.

impl AssetMemoryMapEntryRow {
	/// Compares `Candidate` against this entry's weak `ETag` using RFC 9110
	/// weak comparison: an optional `W/` prefix on either side is ignored and
	/// the quoted opaque tags must match byte-for-byte.
	pub fn MatchesWeakETag(&self, Candidate: &str) -> bool {
		fn Opaque(Tag: &str) -> &str { Tag.strip_prefix("W/").unwrap_or(Tag) }

		Opaque(&self.ETag) == Opaque(Candidate)
	}
}

use super::AssetMemoryMapEntryRow;
