# Resume: cryptanalysis @ research/prime-field-relation-lane-6-20261210

## Goal

Run lane 6's bounded selected generalized-Jacobian degree-three torsion-section falsifier on the exact F5 controls and every frozen S59 development/holdout/replay class sample. Compare selected, uniform-fiber, independently randomized, and A/A sections; recover signed split support, verify sums, measure targeted and support-incidence rank, and charge setup, evaluation, rejected divisors, witness recovery, matrix construction, and linear algebra. Deliver lane-local notes, source-linked REPORT.md, editable SVG, combined PDF, raw evidence, and a local commit. No PR, branch push, PCC claim, paid cloud, or docs/ACTIVE.md edit (parent owns tracking).

## Lead / hypothesis

The public inversion-invariant torsion section might select smoother divisors than the full-fiber reference, but the preregistered expectation is no joint held-out split/rank advantage and strictly higher Miller-evaluation cost. Exact negation makes counts even only on populations closed under negation; bounded S59 cohorts need not be closed. Fresh target columns can make relation rank equal split count, so support-incidence rank is retained as an anti-tautology diagnostic. Full predictions are in `research/prime_field_relation_execution_20261210/lanes/lane6/PREDICTIONS.md`.

## Spec

Frozen protocol: `research/prime_field_relation_execution_20261210/lanes/lane6/PROTOCOL.md`. Pre-outcome repair/accounting amendment: `AMENDMENT-20261210.md` in the same directory. Seed law: `inputs/lane6-seed-manifest.json`; exact filtered inputs: `inputs/selected-seeds.json` (771 stream rows: 192 development cases across replicates 1/2/3, 64 holdout cases across 101/102, one replay case). Original parent seed SHA-256 `f9626d936b73b851cae98121f0f33b04594498dd75324df6a1826b1cdc5020b5`; filtered seed SHA-256 `53e751fee5c610793579dd5c5d5291a09efbb5618ab737909785a8712ab74c25`. Rust crate: `research/prime_field_relation_execution_20261210/lanes/lane6/Cargo.toml`, using crypto checkout `157d2bce8d61b18648c6dcf04930090ede4d3d28` for `RadicalRootCtx` and square roots. Build target is `/home/adamburan/.cache/prime-field-lane6-target`.

## State

Completed the exact F5 controls and both full S59 panel passes on every frozen case. Decision is negative in all four fixture/holdout-replicate cells: no frequency excess, no rank benefit beyond split count, and higher selected cost. Rosetta pooled selected/uniform split counts are both 9/64; Archived F4 is 13/64 versus 12/64. All S59 nonempty cells have target rank = support-incidence rank = split count. Zero rejected divisors and sum mismatches; 257/257 inversion checks per fixture; A/A and exact mathematical replay pass. Small controls reproduce the published census and show a finite curve-specific selection effect. Binary SHA-256 is `d8b3a7fc81698102acad420d85b976273899e8414b251e1a95854cab54aac100`; raw S59 hashes and checkpoint restore are in `evidence/RAW_MANIFEST.md`. `REPORT.md`, `analysis.md`, `summary.json`, `lane6.svg`, five-page `lane6.pdf`, and `research_notes/prime_field_relation_execution_20261210/lane6.md` are written. Strict Clippy and structural validation pass. Root/sqrt internal operation totals remain explicitly unknown. Build SIGKILL/quota failures and the analysis-label correction are retained. Conductor T-173 attachment was attempted with only corrected lane scopes; conflict check returns `allow`, while start_work returns block/internal errors, so no valid lease is claimed. Artifact store has no credentials; raw outputs use the append-only Git checkpoint. All results are `[pcc:unverified]`.

## Next steps

1. Regenerate final source/artifact hashes, rerun `python3 validate_structure.py`, verify PDF text/pages and SVG XML, commit all lane-local results locally, and push the final append-only checkpoint. Do not push the research branch or open a PR.
2. Return the final SHA, negative outcome, evidence pointers, and limitations to the parent for T-173 integration.
3. Future discriminating action only if a materially cheaper public selection variant is proposed: instrument `RadicalRootCtx` and `residual_walk::sqrt_mod` internals, rerun the identical frozen panel with complete phase totals and fixed-factor-base rank. Otherwise close this selected-section variant as a relation source.

## Runs in flight

No process is currently in flight. The feasible build completed in 22m40s and test compilation in 9.50s under `CARGO_BUILD_JOBS=1 CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_DEV_OPT_LEVEL=0 CARGO_TARGET_DIR=/home/adamburan/.cache/prime-field-lane6-target`; see `evidence/build-debug-success.txt` and `evidence/binary.sha256`. Earlier path-stale/orphaned builds were terminated. Both optimized crypto compiles and the debuginfo/incremental debug compile were SIGKILLed; the debuginfo=0 retry on tmpfs then hit disk quota after the old target reached 9.7 GiB. That generated target was cleaned (10.0 GiB removed), and the successful target is on the root filesystem. Exact evidence is in `evidence/resource-limits.txt` and the build logs. No cloud instance or paid job exists.

## Stop and success conditions

Stop after every frozen case and replay completes with guards checked, all negative/inconclusive findings and cost gaps reported, required notes/SVG/PDF/artifact manifests committed locally, and a final checkpoint pushed. A guard or exact-census failure makes the affected result inconclusive/invalid, not a negative frequency result. Root-finder internal operations remain an explicit complete-total obstruction, never zero. Stop without a full-panel claim if the 1,800-second/4-GiB envelope is exceeded, preserving the timeout and all partial evidence; do not silently reduce the sample. No operational targets, paid cloud, PR/branch push, or PCC claim are authorized.
