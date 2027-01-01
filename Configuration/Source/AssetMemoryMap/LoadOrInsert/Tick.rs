//! # AssetMemoryMap::LoadOrInsert::Tick: next monotonic use tick
//!
//! ## Contract
//!
//! - `Fn() -> u64`: the next monotonic use tick, starting at 1.
//!
//! ## Limits
//!
//! - Process-local atomic counter; it wraps only after `u64::MAX`.

/// Next monotonic use tick.
pub(super) fn Fn() -> u64 {
	static Counter: std::sync::atomic::AtomicU64 =
		std::sync::atomic::AtomicU64::new(1);

	Counter.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
}
