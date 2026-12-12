# Resume: lane-2 charged group replay successor

## Goal
Repair and measure the open lane-2 `UNCHARGED_GROUP_REPLAY` defect on the integrated prime-field relation task, parent PR #2592. Work only in this detached worktree at integrated parent `21ec49bf66e65fafe6403aca1691e32244b5b6e3`; do not open another PR, edit `docs/ACTIVE.md`, push the research branch, or create a PCC claim. All results remain `[pcc:unverified]`.

## Lead / hypothesis
`problems/prime-field-lane2-uncharged-group-replay.md` identifies uncounted `ToyCurve::sum` full-group replay in every exact scan. Routing that fold through `CountField::point_add` should charge every addition while preserving independent public witness recovery. Exact F17/m=2 direct controls require 64 sign candidates, 128 group calls, eight doubles, 344 adds, 192 muls, 56 inversions and 2,328 charged equivalents at target `[0,6]`.

## Spec
Fresh pre-outcome files are under `research/prime_field_relation_execution_20261210/lanes/lane2/charged-replay/`: `PROTOCOL.md`, `PREDICTIONS.md`, `seed-manifest.json`, `input-manifest.json`, `analyze_outputs.py`, `hardware_manifest.py`, and `hardware.json`. The original fixtures, all six arms, three-replicate schedule, random streams, two-second F4 limits and 20-minute outer cap are preserved. Historical lane-2 rows and ratios are immutable. The analyzer enumerates all 63 cell-replicates and validates direct/reference charges, witness parity, rank, planning/cone/setup/recovery accounting and censoring.

## State
Conductor conflict check returned `allow`; attaching to T-173 failed with HTTP 500. The worktree was initially detached at an unrelated clean commit and was moved to the requested integrated parent. Unchanged baseline lane tests passed 8/8. After the counted-sum repair and censored-output flushing, the exact direct control passed 1/1, all lane tests passed 9/9, and the F4 controls passed 23/23. The required Clippy command exited 101 on 33 pre-existing errors outside `prime_field_relation_lane2.rs`; none is suppressed and no clean-Clippy claim is made. The full corrected panel ran 1,211.955 seconds under benchrec and was censored at the frozen cap at F83 d=5,m=4 replicate 0 arm 5 (direct). It retained 197/378 main arms, 197 flushed summaries, 32 complete six-arm cells, one five-arm partial cell and 30 untouched F101/F127 cells. All 2,544 rows have 475,502 expected/recovered witness occurrences, zero missing/unexpected/false negatives and zero independent-rank mismatches; all 32 direct arms match independent reference charges exactly. Analyzer errors: none. Report, editable SVG, three-page combined PDF, validation and closed censored bench record are complete. `[pcc:unverified]`

## Next steps
1. The completed outcome, raw evidence, report/SVG/PDF, problem disposition, benchmark record and regenerated progress are committed locally at `355f63d7f`. Post-commit benchrec check/gate/report, prose lint and PDF text markers pass. Repository diff whitespace diagnostics are confined to exact preserved `controls-*.log` bytes; those raw receipts were not edited.
2. Push the final checkpoint and run its gate. Do not push the research branch or open another PR.
3. Parent integration: cherry-pick pre-outcome commit `a12d36e6eb2522eb2fcfbf8b5d7f76fcc69899c8` and the final outcome commit into PR #2592, then run the parent's independent review. The complete F101/F127 panel remains a separate censored resource obligation, not a claimed improvement.

## Runs in flight
No experiment, build, control process, cloud job, GPU job or paid backend is running. The corrected panel completed its censored invocation under harness shell `sh_268800a0b001dOazLmNoHwIfqC`; raw output and the exact stop marker are committed under `research/prime_field_relation_execution_20261210/lanes/lane2/charged-replay/run-full/`. Pre-run checkpoints are `20261212T042527Z-a12d36e6eb25` and in-flight checkpoint `20261212T042609Z-a12d36e6eb25`. Final local commit and final checkpoint remain to be created.

## Stop and success conditions
Stop the panel at the frozen 20-minute cap and retain the exact censoring boundary; do not substitute a filtered panel. A semantic, independent-rank, direct/reference counter, or witness-parity failure blocks performance interpretation. The implementation control succeeds only with the exact counts above and all nine lane tests passing. The accounting defect can be considered repaired only with committed source and fresh retained evidence; the complete original panel remains a separate requirement if censored. No wall-time, sub-rho, ECDLP, or end-to-end improvement claim is permitted without its separate gates.
