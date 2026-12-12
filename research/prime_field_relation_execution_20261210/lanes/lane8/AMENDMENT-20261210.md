# Pre-outcome amendment: locked native build repair

Date: 2026-12-10, before any native gate or recursive-control outcome.

## Observed infrastructure failure

The frozen command R1 exited 101 before compilation: Cargo reported that `--locked` could not update `crates/hashed-ecdl-tensor/Cargo.lock`. The raw log and exit status are retained as `evidence/raw/R1-tensor-active-call-audit.{txt,exit}`; this first failed attempt is not overwritten.

A disposable offline lockfile regeneration identified a pre-existing manifest/lock mismatch, not a Rust source failure. In particular, `bindings/rust/hashed-ecdl-tensor/Cargo.toml` pins `sha2 = "=0.11.3"`, while the standalone lock's package entry for the binding names `sha2 0.11.1`. The binding's own lock still contains `sha2 0.10.9`. The full generated diff is `evidence/raw/R1-lockfile-diagnostic.diff`.

## Authorized repair for this lane

Do not edit either source crate in the research worktree. Use the disposable copy `/tmp/opencode/lane8-lock-workspace` as `/tmp/opencode/lane8-native-run`, preserving every `.rs`, `.toml`, fixture and test byte and changing only the generated standalone `Cargo.lock` through `cargo generate-lockfile --offline`. Run subsequent native commands with `--locked` against that regenerated lock. Record its SHA-256, prove source parity excluding `Cargo.lock` and build directories, and hash every executed binary. `[pcc:unverified]`

This is a dependency-lock repair only. It does not change the algorithm, predictions, cells, acceptance criteria or native-source/native-width prohibition on fallback-only execution. The original stale lock and failed command remain part of the evidence. A future integrated fix must repair the owning crates' lockfiles separately; this lane does not silently commit that unrelated source change.
