# Resume: cryptanalysis @ research/prime-field-relation-lane-8-20261210

## Goal

Research lane 8 of T-173: audit the fixed-m decomposition/ECDLP proof boundary and exercise the actual native recursive tensor kernel rather than finite fallback. Deliver `research_notes/prime_field_relation_execution_20261210/lane8.md`, `research/prime_field_relation_execution_20261210/lanes/lane8/REPORT.md`, an editable SVG and a combined PDF. No production targets, paid cloud, PCC claim, docs/ACTIVE edit, PR or branch push. The corrected execution root is the only artifact root; old search paths are not used or edited.

## Lead / hypothesis

The fixed-m Lean artifact proves decomposition search/counting and substantial relation algebra, but model-averaged coverage, Semaev/Weil inputs, Schoof point counting/factorization and priced sparse LA remain outside a complete practical ECDLP theorem. The native tensor public API cannot reach `root_u>0` because `lambda<=64` while the denominator is 131072. Existing forced controls should exercise packet/mode recursion exactly without establishing source admission or native-source/native-width cells.

## Spec

Frozen files: `research/prime_field_relation_execution_20261210/lanes/lane8/protocol.json`, `predictions.md`, `inputs.json`, `seed-manifest.json`, and `evidence/freeze/`. Parent commit `0ec8a6ce0578426ecbdac91cdeababeeb54aaec1`. Upstream fast-ecdlp `d1deb5abe008e981206ed58cbd83012b6afc3740`; Bochum current `de03d4b7e49c94086d2132d87af71a3fbb7b528d`; historical native adapter `3ae1ac2bd63d3fb0e86b7e8c0af2b5ec0f1bd09d`.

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

Native execution is complete. The first locked command failed before compilation on a stale lock; after the frozen disposable-copy lock repair, R1A passed all five gate checks (`lambda<=64`, public `root_u=0`, tight synthetic threshold). All three R2 forced recursive controls passed exact direct-contraction references, including nested precision and quadratic modes. They remain forced private `u=1` controls, not public `root_u>0` or native-source/native-width cells. N1 is blocked/not executed; no fallback-only cell or matched-reference substitution was run. Fast-ecdlp v1/v2 rebuilt successfully with standard axioms (9599 jobs/42 Verify lines and 9645 jobs/18 Verify lines). Bochum F2 stopped during cache retrieval with a disk-quota error before `lake build`; `AMENDMENT-20261211.md` freezes deletion of only the lane's 15 GB disposable historical crypto clone and an F2B retry with new logs. Coordination is under corrected parent T-173; the corrected execution-root conflict check is `allow`. Continue without duplicating completed work.

## Next steps

1. Commit the F2 disk failure and amendment, then push a checkpoint and require `scripts/checkpoint.sh gate` to pass.
2. Delete only `/tmp/opencode/lane8-crypto`, then run F2B cache/build with new logs; preserve F2 and any F2B failure.
3. Finish the semantic proof map, constant-cost analysis and explicit blocked native-source/native-width requirement.
4. Finalize lane notes, REPORT, editable SVG and combined PDF; visually inspect the PDF; commit locally and return the SHA and next action.

## Runs in flight

F2B is running in `/tmp/opencode/lane8-subexponential-ecdl/lean` under the frozen cache/build sequence after deletion of only the lane's disposable crypto clone freed 34 GB. F1B v1 completed successfully: 9599 jobs, Verify exit 0 with 42 standard-axiom lines, and Solution exit 0 with the same three standard axioms. F1V2 completed successfully: 9645 jobs and Verify exit 0 with 18 standard-axiom lines. F2 cache retrieval failed with a disk-quota error and no Bochum build started. Native runs have finished and are committed. No cloud run or native-source/native-width cell is in flight.

## Stop and success conditions

Stop native-source/native-width rather than execute `root_u=0` fallback-only cells. Do not promote forced recursion to admitted recursion or formal decomposition to a complete practical ECDLP algorithm. Success is a sourced proof map, an exact recursive-kernel control result, explicit native-cell obstruction, complete custody for executed controls, and the requested notes/report/SVG/PDF committed locally. Any Lean or Rust failure is retained and reported, not rerun merely to obtain green.
