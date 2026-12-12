# Pre-native-outcome amendment — runner library name

The first `cargo check --locked --release --bin forced_native_source_cell` failed with exit 101 after compiling the native library: the runner imported `crypto::…`, while the pinned package's `[lib]` name is `crypto_lib`. The raw log and exit are retained as `evidence/raw/N1-cargo-check.{txt,exit}`.

The only repair is `use crypto::…` → `use crypto_lib::…` in `native/forced_native_source_cell.rs`. No algorithm, source admission, forced parameter, curve, target, seed, limit, cost model, acceptance criterion or formal source changes. No native scientific run has occurred. The original `FREEZE.sha256` remains unchanged; `FREEZE-AMENDED.sha256` pins the repaired runner and this amendment before the next build/run.
