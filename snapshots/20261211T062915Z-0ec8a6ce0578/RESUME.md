# Resume: cryptanalysis @ research/prime-field-relation-lane-6-20261210

## Goal

Run lane 6's bounded selected generalized-Jacobian degree-three torsion-section falsifier on the exact F5 controls and every frozen S59 development/holdout/replay class sample. Compare selected, uniform-fiber, independently randomized, and A/A sections; recover signed split support, verify sums, measure targeted and support-incidence rank, and charge setup, evaluation, rejected divisors, witness recovery, matrix construction, and linear algebra. Deliver lane-local notes, source-linked REPORT.md, editable SVG, combined PDF, raw evidence, and a local commit. No PR, branch push, PCC claim, paid cloud, or docs/ACTIVE.md edit (parent owns tracking).

## Lead / hypothesis

The public inversion-invariant torsion section might select smoother divisors than the full-fiber reference, but the preregistered expectation is no joint held-out split/rank advantage and strictly higher Miller-evaluation cost. Exact negation makes counts even only on populations closed under negation; bounded S59 cohorts need not be closed. Fresh target columns can make relation rank equal split count, so support-incidence rank is retained as an anti-tautology diagnostic. Full predictions are in `research/prime_field_relation_execution_20261210/lanes/lane6/PREDICTIONS.md`.

## Spec

Frozen protocol: `research/prime_field_relation_execution_20261210/lanes/lane6/PROTOCOL.md`. Pre-outcome repair/accounting amendment: `AMENDMENT-20261210.md` in the same directory. Seed law: `inputs/lane6-seed-manifest.json`; exact filtered inputs: `inputs/selected-seeds.json` (771 stream rows: 192 development cases across replicates 1/2/3, 64 holdout cases across 101/102, one replay case). Original parent seed SHA-256 `f9626d936b73b851cae98121f0f33b04594498dd75324df6a1826b1cdc5020b5`; filtered seed SHA-256 `53e751fee5c610793579dd5c5d5291a09efbb5618ab737909785a8712ab74c25`. Rust crate: `research/prime_field_relation_execution_20261210/lanes/lane6/Cargo.toml`, using crypto checkout `157d2bce8d61b18648c6dcf04930090ede4d3d28` for `RadicalRootCtx` and square roots. Build target is `/tmp/opencode/lane6-target`.

## State

Research-kb was queried (revision d47bbc4827ae4884b5df841f6110b2f2, stale for December); current primary crypto census/symmetry files and the existing Rust Miller-jet implementation were read. Worktree/branch created from parent `0ec8a6ce0578426ecbdac91cdeababeeb54aaec1`. Lane-local Rust instrumentation and protocol/predictions/seed manifest are written; `cargo check` passed and strict lane clippy passed (dependency `hashed-ecdl-tensor` has two pre-existing dead-code warnings). No lane-6 small-control or S59 experiment outcome has run. Release build/test compilation is in flight as listed below. Conductor T-173 attachment was attempted with only the corrected lane scopes. `conductor_check_conflicts` returns `allow` for `research/prime_field_relation_execution_20261210/lanes/lane6` and `research_notes/prime_field_relation_execution_20261210/lane6.md`; `coord_start_work` still returns block/internal errors, so no valid lease is claimed. Work continues lane-local under the explicit allow result.

## Next steps

1. Finish release compilation, pin source/Cargo.lock/binary hashes and commit the frozen protocol/code/JSON input locally. Artifact-store large raw outputs when credentials exist; otherwise retain them in the Git checkpoint with a committed hash manifest.
2. Push this checkpoint with `CHECKPOINT_TRANSPORT=git scripts/checkpoint.sh push` (S3 first if available), then require `scripts/checkpoint.sh gate` to pass before any experiment command.
3. From `research/prime_field_relation_execution_20261210/lanes/lane6`, run `CARGO_TARGET_DIR=/tmp/opencode/lane6-target cargo test --release` for exact F5 controls and write `evidence/small.json` with `/tmp/opencode/lane6-target/release/prime-field-relation-lane6 evidence/small.json`.
4. Run the full S59 panel twice: `/tmp/opencode/lane6-target/release/prime-field-relation-lane6 --s59 inputs/selected-seeds.json evidence/s59.json` and the same command to `evidence/s59-replay.json`; use `timeout 1800` and `/usr/bin/time -v` receipts. Do not truncate or replace the cohort.
5. Validate guards, exact mathematical replay, counts, Wilson intervals, rank/tautology diagnostics, phase costs, and failures. Artifact-store large raw outputs, generate compact summary, `REPORT.md`, editable SVG, combined PDF, and `research_notes/prime_field_relation_execution_20261210/lane6.md` with exactly the three assigned key-question sections.
6. Commit all lane-local source/manifests/reports locally, update/push the checkpoint again, and return the commit SHA, evidence pointers, limitations, and next discriminating action to the parent.

## Runs in flight

Release build/test compile only (not an experiment): command `cargo fmt && CARGO_TARGET_DIR=/tmp/opencode/lane6-target cargo clippy -- -D warnings && CARGO_TARGET_DIR=/tmp/opencode/lane6-target cargo build --release && CARGO_TARGET_DIR=/tmp/opencode/lane6-target cargo test --release --no-run`; working directory `research/prime_field_relation_execution_20261210/lanes/lane6`; local PID 780073, shell ID `sh_263c8461c001ePoytFGXk4fjU4`; log `/home/adamburan/.local/share/opencode/shell/18a00438aaf659413eeda9fdab0717fcd1e7af6f/sh_263c8461c001ePoytFGXk4fjU4.out`. The earlier build (PID 690373) was intentionally terminated with SIGTERM after the required artifact-root move made its working path/source stale. No small-control or S59 measurement process is running. No cloud instance or paid job exists.

## Stop and success conditions

Stop after every frozen case and replay completes with guards checked, all negative/inconclusive findings and cost gaps reported, required notes/SVG/PDF/artifact manifests committed locally, and a final checkpoint pushed. A guard or exact-census failure makes the affected result inconclusive/invalid, not a negative frequency result. Root-finder internal operations remain an explicit complete-total obstruction, never zero. Stop without a full-panel claim if the 1,800-second/4-GiB envelope is exceeded, preserving the timeout and all partial evidence; do not silently reduce the sample. No operational targets, paid cloud, PR/branch push, or PCC claim are authorized.
