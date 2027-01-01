//! # PathCanon::SpawnDiagnosticLogger: periodic cache stats logging
//!
//! ## Contract
//!
//! - `Fn() -> ()`: when a tokio runtime is active, spawns a task that logs
//!   `Stat::Fn()` at `debug` under the `path-canon` target every 30 s;
//!   otherwise logs a warning and returns.
//! - `MUST NOT` panic when called outside a tokio runtime (mechanism:
//!   `Hosted::Execution::Runtime::Available()` returns `false`).
//!
//! ## Limits
//!
//! - The spawned task runs until the runtime shuts down; its `JoinHandle` is
//!   discarded, so the caller cannot await or cancel it.
//! - The first log is emitted after the first 30 s interval, not immediately.

/// Spawns a background tokio task that logs path-canon cache stats
/// every 30 seconds under the `path-canon` log target.
///
/// The task runs indefinitely until the tokio runtime shuts down.
///
/// Calling this outside an active Tokio runtime logs a warning on the
/// `path-canon` target and does nothing - diagnostics are optional, so a
/// missing reactor degrades to a documented no-op rather than panicking.
///
/// # Examples
///
/// ```rust,no_run
/// use Cache::PathCanon::SpawnDiagnosticLogger;
///
/// SpawnDiagnosticLogger::Fn();
/// ```
pub fn Fn() {

	// `tokio::spawn` panics without an active runtime. Check first so a
	// non-Tokio caller warns and degrades instead of bringing the process down.
	if Hosted::Execution::Runtime::Available() {
		// Runtime present: spawn the logger task. The `JoinHandle` is
		// discarded, so callers cannot await or cancel it.
		let _ = Hosted::Execution::Spawn::Owned(
			Hosted::Execution::Lane::ExecutionLane::Background,

			async {
				let mut Interval =
					tokio::time::interval(Duration::from_secs(30));

				Interval.tick().await;

				loop {
					Interval.tick().await;

					let Snapshot = Stat::Fn();

					log::debug!(
						target:"path-canon",

						"entries={} weighted={}",

						Snapshot.Body.Entries,

						Snapshot.Body.WeightedSize
					);
				}
			},
		);
	} else {
		// No reactor to drive the logger: warn and take the no-op path
		// rather than panicking. Diagnostics are optional by design.
		log::warn!(
			target:"path-canon",

			"no Tokio runtime available for path-canon diagnostic logger; skipping periodic telemetry"
		);
	}
}

use std::time::Duration;

use crate::PathCanon::Stat;
