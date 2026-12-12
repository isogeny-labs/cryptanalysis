# Test-build amendment — crate-local forced flag visibility

The first targeted test build after the diagnostics failed with exit 101 before running a test: an existing `reduction.rs` test constructs `Counter { ..Counter::default() }`, and the new `forced_non_source_admitted` field was private to the contraction module. The raw failure is retained as `evidence/raw/N1-forced-control.{txt,exit}`.

The only repair changes that field to `pub(crate)`, preserving the public default `false` and the explicit opt-in method. No algorithm, source admission, parameter, target, seed, meter weight or acceptance criterion changes. `FREEZE-TEST-VISIBILITY.sha256` pins the regenerated patch before the test retry. Prior scientific outcomes and the interrupted diagnostic records remain unchanged.
