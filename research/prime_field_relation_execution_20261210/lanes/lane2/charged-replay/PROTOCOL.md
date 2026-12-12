# Frozen pre-outcome protocol — lane-2 charged group replay

Successor study: `prime-field-lane2-charged-replay-20261212-v1`.
Input/pairing study: `prime-field-relation-lane-2-20261210-v1`.
Frozen on 2026-12-12 after the implementation controls and before any corrected panel outcome. All producer-side empirical statements remain `[pcc:unverified]`; no PCC claim is created.

## 1. Question and control gate

Repair the open `UNCHARGED_GROUP_REPLAY` defect without changing the public predicate, witness rule, fixtures, targets, candidate family, or random-presentation streams. Every exact-scan full group sum must use `CountField::point_sum`, which folds through counted `CountField::point_add`, including the initial identity addition. The original `ToyCurve::add/sum` arithmetic is test-only oracle code and is not called by production exact scans. `[pcc:unverified]`

The required pre-panel controls are:

1. The eight historical lane-2 tests pass unchanged before the repair.
2. A direct F17 candidate/m=2 target `[0,6]` has 16 X candidates, 64 sign candidates, exactly three witnesses, exact independent-reference parity, 128 group calls, eight doubles, 344 field additions, 192 field multiplications, 56 inversions, and 2,328 charged equivalents. Its `FieldOps` equals the independent full reference enumeration exactly.
3. Every one of that fixture's 64 counted two-point sums equals the original test-only `ToyCurve::sum` oracle.
4. All nine lane-2 tests, including exhaustive semantic parity and mutation detection, pass after the repair.

The retained receipts are `controls-baseline.log` and `controls-lane2.log`. A semantic or exact-count failure blocks the corrected panel. Clippy is run separately with the repository-required command; unrelated pre-existing library lints are not relabelled as lane-control failures or silently suppressed. `[pcc:unverified]`

## 2. Frozen corrected panel

If and only if the controls pass, invoke the complete original schedule with `--replicates 3` and no `--only` filter:

- F17 candidate and matched-nongraph bases at m=2,3,4, replicates 0,1,2;
- F83/F101/F127 candidate split graphs at d=3,4,5 and m=2,3,4, with replicates 0,1,2 at d=3 and replicate 0 at d=4,5;
- all six arms in original order: incumbent, balanced root-slope, GAG-selected, cone-replay, matched random presentation, and direct public group scan;
- the original GAG candidate family, four training and four held-out targets, complete cone cold-learning panel, and separate thin-cone diagnostic;
- every finite target in the independent reference and the first eight natural affine points in each solver panel.

This is 63 main cell-replicates and 378 main arm files plus one diagnostic file. The original study ID remains unchanged in the executable so SHA-256 domain separation and random presentation selections are identical. Seed reuse is intentional pairing/repeatability, not a new independent sample. The original public fixture identities and graph-attempt receipts remain binding. `[pcc:unverified]`

## 3. Accounting and validation invariants

The inversion price remains 32 field-mul/add equivalents. No historical row or ratio is edited. New direct target rows must be nonzero whenever sign candidates are nonzero. For every completed direct arm, each target row's charge must equal the independently enumerated full reference's `FieldOps::charged`, and the eight-target summary's group/field counters must equal exactly eight times the reference counters. `[pcc:unverified]`

For every completed arm, compare exact expected/recovered witness sets, missing/unexpected counts, false negatives, and independent panel rank. Reconcile summary charge against all target rows, aggregate rank, derived GAG planning-extra rank, cone compiler learning, replay/fallback, and exact recovery. Preserve fixture construction and independent reference/rank charges in fixture receipts. Missing cells and missing charges remain unknown, never zero. `[pcc:unverified]`

The analysis code is frozen in `analyze_outputs.py`. `comparison.csv` contains all 63 scheduled cell-replicates, including explicit `partial` and `untouched` rows and missing-arm lists. Any accounting ratio is a diagnostic under this declared model, not automatically a native-pipeline improvement. Wall time is L0 exploratory only. No wall-time speedup, sub-rho, ECDLP, or end-to-end claim is authorized by this panel. `[pcc:unverified]`

## 4. Resources, censoring, and replay

Use serial Rust, `RAYON_NUM_THREADS=1`, `taskset -c 0`, the existing two-second cold-F4 limit, 200,000-column and 20,000,000-nonzero caps, and the original 20-minute outer panel cap. No paid backend, GPU, cloud compute, Sage, external target, or Python mathematical prototype is used. `[pcc:unverified]`

At the outer cap, retain every complete raw arm and write `CENSORED.txt`. The corrected harness additionally flushes all completed `ArmSummary` records and accumulated fixture/reference receipts into a censored `result.json`; this is an evidence-preservation change, not a change to arithmetic or the stop rule. A capped run is censored even though retained rank and setup receipts are available. No split, filtered, or shortened invocation may replace the original panel. `[pcc:unverified]`

Run through one fresh `tools/benchrec.py run` record. Retain commands, source and executable hashes, hardware, raw outputs, failures/timeouts, analysis, report, editable SVG, combined PDF, and regenerated progress files. Replay checks compare mathematical outputs and exact counters; wall times need not match. Stop after the complete schedule or the frozen cap and report the exact boundary. `[pcc:unverified]`

## 5. Sources checked

The original lane-2 `PROTOCOL.md`, `PREDICTIONS.md`, `input-manifest.json`, `seed-manifest.json`, `REPORT.md`, retained raw outputs, and `problems/prime-field-lane2-uncharged-group-replay.md` are the primary sources. Their hashes and the corrected implementation hashes are pinned in this successor's `input-manifest.json`. No new literature, first/best, negative-existence, or canonical curve-graph claim is made. `[pcc:unverified]`
