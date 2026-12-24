//! # Cache::Test::Diagnostic::SpawnDiagnosticLoggerDegradesWithoutARuntime: the diagnostic logger degrades without a runtime

use crate::PathCanon::SpawnDiagnosticLogger;

#[test]
fn Fn() {
	SpawnDiagnosticLogger::Fn();

	tokio::runtime::Builder::new_current_thread()
		.enable_time()
		.build()
		.expect("a current-thread runtime builds")
		.block_on(async {
			SpawnDiagnosticLogger::Fn();
		});
}
