# Resume: lane-2 charged group replay successor

## Goal
Repair and measure the open lane-2 `UNCHARGED_GROUP_REPLAY` defect on the integrated prime-field relation task, parent PR #2592. Work only in this detached worktree at integrated parent `21ec49bf66e65fafe6403aca1691e32244b5b6e3`; do not open another PR, edit `docs/ACTIVE.md`, push the research branch, or create a PCC claim. All results remain `[pcc:unverified]`.

## Lead / hypothesis
`problems/prime-field-lane2-uncharged-group-replay.md` identifies uncounted `ToyCurve::sum` full-group replay in every exact scan. Routing that fold through `CountField::point_add` should charge every addition while preserving independent public witness recovery. Exact F17/m=2 direct controls require 64 sign candidates, 128 group calls, eight doubles, 344 adds, 192 muls, 56 inversions and 2,328 charged equivalents at target `[0,6]`.

## Spec
Fresh pre-outcome files are under `research/prime_field_relation_execution_20261210/lanes/lane2/charged-replay/`: `PROTOCOL.md`, `PREDICTIONS.md`, `seed-manifest.json`, `input-manifest.json`, `analyze_outputs.py`, `hardware_manifest.py`, and `hardware.json`. The original fixtures, all six arms, three-replicate schedule, random streams, two-second F4 limits and 20-minute outer cap are preserved. Historical lane-2 rows and ratios are immutable. The analyzer enumerates all 63 cell-replicates and validates direct/reference charges, witness parity, rank, planning/cone/setup/recovery accounting and censoring.

## State
Conductor conflict check returned `allow`; attaching to T-173 failed with HTTP 500. The worktree was initially detached at an unrelated clean commit and was moved to the requested integrated parent. Unchanged baseline lane tests passed 8/8. After the counted-sum repair and censored-output flushing, the exact direct control passed 1/1, all lane tests passed 9/9, and the F4 controls passed 23/23. The required Clippy command exited 101 on 33 pre-existing errors outside `prime_field_relation_lane2.rs`; none is suppressed and no clean-Clippy claim is made. Receipts are retained as `controls-*.log`. No corrected panel has started and no panel outcome exists.

## Next steps
1. Clippy triage is complete: 33 pre-existing errors outside this lane are retained in `controls-clippy.log`.
2. The corrected source and frozen pre-outcome evidence are committed locally at `a12d36e6eb2522eb2fcfbf8b5d7f76fcc69899c8`. Fresh benchrec record `benchmarks/records/20261212T0417Z-prime-field-lane2-charged-replay.json` pins that clean commit and L0 exploratory isolation.
3. Release build completed in 9m 11s. `executable.json` pins binary SHA-256 `0b7c71839155816f6f08961a32a5b3b9fa5e6bf7529146a710383c0f74492ce4` (3,518,688 bytes) and `build.log` retains the output. Push the final pre-run durable checkpoint.
4. Run only the frozen full panel: `python3 tools/benchrec.py run <record> -- env RAYON_NUM_THREADS=1 taskset -c 0 suite/target/release/prime_field_relation_lane2 --out research/prime_field_relation_execution_20261210/lanes/lane2/charged-replay/run-full --replicates 3`.
5. Run `analyze_outputs.py`, retain every censored/partial/untouched cell, write the report and editable SVG/combined PDF, add raw files to benchrec, close with actual status, regenerate progress, run prose and artifact checks, commit locally, and push the final checkpoint. Do not push the research branch.

## Runs in flight
The full corrected panel is running locally on host `wrx90` under benchrec PID 2351567, harness shell `sh_268800a0b001dOazLmNoHwIfqC`, after pre-run checkpoint `20261212T042527Z-a12d36e6eb25` passed. Command: `python3 tools/benchrec.py run benchmarks/records/20261212T0417Z-prime-field-lane2-charged-replay.json -- env RAYON_NUM_THREADS=1 taskset -c 0 suite/target/release/prime_field_relation_lane2 --out research/prime_field_relation_execution_20261210/lanes/lane2/charged-replay/run-full --replicates 3`. Raw output is under that `run-full/` path; harness output is `/home/adamburan/.local/share/opencode/shell/18a00438aaf659413eeda9fdab0717fcd1e7af6f/sh_268800a0b001dOazLmNoHwIfqC.out`. No cloud, GPU or paid backend is running. Collect by waiting for the harness completion notification; do not start a duplicate or poll the output.

## Stop and success conditions
Stop the panel at the frozen 20-minute cap and retain the exact censoring boundary; do not substitute a filtered panel. A semantic, independent-rank, direct/reference counter, or witness-parity failure blocks performance interpretation. The implementation control succeeds only with the exact counts above and all nine lane tests passing. The accounting defect can be considered repaired only with committed source and fresh retained evidence; the complete original panel remains a separate requirement if censored. No wall-time, sub-rho, ECDLP, or end-to-end improvement claim is permitted without its separate gates.
