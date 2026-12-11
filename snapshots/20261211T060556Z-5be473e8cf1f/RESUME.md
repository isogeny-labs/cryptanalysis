# Resume: cryptanalysis @ research/prime-field-relation-lane-8-20261210

## Goal

Research lane 8 of T-171: audit the fixed-m decomposition/ECDLP proof boundary and exercise the actual native recursive tensor kernel rather than finite fallback. Deliver `research_notes/Prime field relation search/lane8.md`, `research/prime_field_relation_search_20261210/lanes/lane8/REPORT.md`, an editable SVG and a combined PDF. No production targets, paid cloud, PCC claim, docs/ACTIVE edit, PR or branch push.

## Lead / hypothesis

The fixed-m Lean artifact proves decomposition search/counting and substantial relation algebra, but model-averaged coverage, Semaev/Weil inputs, Schoof point counting/factorization and priced sparse LA remain outside a complete practical ECDLP theorem. The native tensor public API cannot reach `root_u>0` because `lambda<=64` while the denominator is 131072. Existing forced controls should exercise packet/mode recursion exactly without establishing source admission or native-source/native-width cells.

## Spec

Frozen files: `research/prime_field_relation_search_20261210/lanes/lane8/protocol.json`, `predictions.md`, `inputs.json`, `seed-manifest.json`, and `evidence/freeze/`. Parent commit `0ec8a6ce0578426ecbdac91cdeababeeb54aaec1`. Upstream fast-ecdlp `d1deb5abe008e981206ed58cbd83012b6afc3740`; Bochum current `de03d4b7e49c94086d2132d87af71a3fbb7b528d`; historical native adapter `3ae1ac2bd63d3fb0e86b7e8c0af2b5ec0f1bd09d`.

Scheduled local commands after checkpoint:

```sh
CARGO_TARGET_DIR=/tmp/opencode/lane8-target cargo run --locked --release --manifest-path /tmp/opencode/lane8-native-run/crates/hashed-ecdl-tensor/Cargo.toml --bin tensor-active-call-audit -- --test
CARGO_TARGET_DIR=/tmp/opencode/lane8-target cargo test --locked --release --manifest-path /tmp/opencode/lane8-native-run/crates/hashed-ecdl-tensor/Cargo.toml forced_small_packet_recursion_matches_independent_direct_contraction -- --nocapture
CARGO_TARGET_DIR=/tmp/opencode/lane8-target cargo test --locked --release --manifest-path /tmp/opencode/lane8-native-run/crates/hashed-ecdl-tensor/Cargo.toml coupled_nested_contraction_preserves_old_packet_creation_precision -- --nocapture
CARGO_TARGET_DIR=/tmp/opencode/lane8-target cargo test --locked --release --manifest-path /tmp/opencode/lane8-native-run/crates/hashed-ecdl-tensor/Cargo.toml coupled_packets_match_direct_counts_with_parallel_ports_and_quadratic_modes -- --nocapture
cd /tmp/opencode/lane8-fast-ecdlp/lean && lake exe cache get && nice -n 19 lake build && lake env lean Verify.lean && lake env lean Solution.lean
cd /tmp/opencode/lane8-fast-ecdlp/v2/lean && nice -n 19 lake build && lake env lean Verify.lean
cd /tmp/opencode/lane8-subexponential-ecdl/lean && lake exe cache get && nice -n 19 lake build
```

No native-source/native-width fallback-only execution is scheduled. Such a cell requires a genuine public `root_u>0` route, complete verified targets, exact rebuilt-binary custody and same-target rho-neg-v2.

## State

Source and internal-record audit is complete enough to freeze the protocol. Current upstream commits and PDF/source hashes are pinned. The native gate and forced-control source has been read. The first locked native command failed before compilation because the checked-in lockfile is stale; the failure is preserved. `AMENDMENT-20261210.md` freezes a disposable-copy, offline lock-only repair with source-parity checks. No gate or recursive-control outcome has been observed. The worktree branch was created locally from the requested parent. Conductor conflict check returned `allow_with_warning` for speculative lane-only scopes; attaching to T-171 returned an internal 500 after the parent broad scope was identified, so work proceeds as the parent's explicitly spawned lane with no edits outside lane outputs and the gitignored resume file.

## Next steps

1. Commit the frozen protocol/manifests locally and push a checkpoint; require `scripts/checkpoint.sh gate` to pass.
2. Run the native gate and three forced recursive controls; retain exact logs, toolchain and rebuilt binary hashes.
3. Rebuild fast-ecdlp v1/v2 and Bochum Lean projects sequentially; capture axiom output and all failures.
4. Finish the semantic proof map, constant-cost analysis and explicit blocked native-source/native-width requirement.
5. Write lane notes, REPORT, editable SVG and combined PDF; visually inspect the PDF; commit locally and return the SHA and next action.

## Runs in flight

None at checkpoint freeze. Every later run must use the commands above, remain local, and write raw output under `research/prime_field_relation_search_20261210/lanes/lane8/evidence/raw/` with custody under `evidence/custody/`.

## Stop and success conditions

Stop native-source/native-width rather than execute `root_u=0` fallback-only cells. Do not promote forced recursion to admitted recursion or formal decomposition to a complete practical ECDLP algorithm. Success is a sourced proof map, an exact recursive-kernel control result, explicit native-cell obstruction, complete custody for executed controls, and the requested notes/report/SVG/PDF committed locally. Any Lean or Rust failure is retained and reported, not rerun merely to obtain green.
