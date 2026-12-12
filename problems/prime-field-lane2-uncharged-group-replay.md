# Prime-field lane 2 leaves exact group replay uncharged

- **Status:** `resolved` (the counted-replay defect; the separate complete-panel resource obligation remains censored)
- **Kind:** implementation gap; measurement/accounting gap
- **Affected work:** [lane 2 protocol](../research/prime_field_relation_execution_20261210/lanes/lane2/PROTOCOL.md), [retained comparison](../research/prime_field_relation_execution_20261210/lanes/lane2/REPORT.md), [historical benchmark record](../benchmarks/records/20261211T0657Z-prime-field-relation-lane-2.json), and [charged-replay successor](../research/prime_field_relation_execution_20261210/lanes/lane2/charged-replay/REPORT.md)
- **Next action owner:** lane 2 / T-173 continuation
- **Last updated:** 2026-12-12

## Problem

We cannot establish the protocol's complete charged native-work comparison because `exact_scan` replays every public sign candidate through uncounted `ToyCurve::sum` arithmetic. This affects the incumbent, balanced, GAG, cone, random and direct arms on the frozen F17/F83/F101/F127 toy fixtures. The direct group-only target rows record zero charged work despite nonzero X/sign candidates, and all other arms omit the same full-sum additions. `[pcc:unverified]`

The original acceptance criterion charges exact recovery, point lifting, sign recovery and group replay, with missing counters making the affected total unknown rather than zero. The retained work ratios therefore cannot support a native pipeline improvement. The full run is additionally censored, but that is a separate resource boundary rather than the cause of this accounting defect. `[pcc:unverified]`

## Evidence and uncertainty

- **Observed:** At recovery source commit `6f686df37`, `suite/src/cryptanalysis/prime_field_relation_lane2.rs:1318` calls `fixture.curve.sum(&pts)` for every sign candidate. `ToyCurve::sum` and `add` at lines 184–230 use uncounted base arithmetic, while `FieldOps::charged` at lines 50–52 prices only recorded adds/muls/inversions. `run-full/raw/p=17,d=2,m=2,base=candidate-r0-direct.jsonl:1` records 16 X candidates, 64 sign candidates and `charged_muladd_equiv=0`. The source hashes and all row aggregates are pinned in `analysis.json`; the audit is reproduced by `analyze_outputs.py`. `[pcc:unverified]`
- **Derived or proved:** The source/data mismatch is established by direct dataflow inspection, not by a mathematical impossibility argument. No complete native-work total can be derived from the retained rows because the missing arithmetic was not serialized. `[pcc:unverified]`
- **Suspected explanation:** The direct/reference path uses `ToyCurve` for independent arithmetic, while the assignment path uses `CountField`; the full-sum call was not routed through the latter. This explains the omission but does not measure its cost.
- **Missing capability:** A counted group-sum implementation and a retained control proving that direct and algebraic exact-scan totals include every replay addition.
- **What this evidence does not establish:** It does not invalidate the retained witness equalities, prove any presentation slower or faster under a complete model, or establish an obstruction to implementing the counter. Wall observations remain L0 exploratory and do not resolve the missing work. `[pcc:unverified]`

## What would unblock it

- [x] Route every exact-scan `ToyCurve::sum` through counted arithmetic without changing the independent witness rule. Add a unit control in which a direct target with nonzero sign candidates has nonzero charged work and exact expected group/add/field counts. Satisfied at pre-outcome commit `a12d36e6eb2522eb2fcfbf8b5d7f76fcc69899c8`: production uses `CountField::point_sum`; the F17 `[0,6]` control requires and observes 64 sign candidates, 128 group calls, eight doubles, 344 adds, 192 muls, 56 inversions and 2,328 charged equivalents, with exact independent-reference parity. `[pcc:unverified]`
- [x] Pin the corrected source and freeze a fresh pre-outcome comparison protocol and benchmark record. Retain complete per-target and aggregate rank/planning/cone charges, exact witness parity and independent rank. Satisfied for every retained arm by the fresh protocol/record and censored-run summary flushing: 197 completed raw arms have 197 summaries; 2,544 rows have 475,502 expected and recovered witness occurrences, zero missing/unexpected witnesses or false negatives, and zero independent panel-rank mismatches. All 32 retained direct arms match independent reference charges and group/field counters exactly. `[pcc:unverified]`

These conditions are necessary for a charged comparison and sufficient only to admit a new measurement. A complete frozen panel, qualified timing and any claimed improvement would remain separate obligations. No old row should be rewritten as if it had contained the missing charges. `[pcc:unverified]`

## Next discriminating step

- **Action or proof obligation:** Implement the counted group-sum repair and run only its unit controls first; then obtain a fresh frozen panel under a new record if authorized.
- **Inputs and controls:** Preserve the existing F17 candidate/nongraph fixtures, direct group reference, all six presentations, mutation control and original raw outputs. Compare mathematical witness sets before interpreting any new costs.
- **Execution limits and stop condition:** The recovery session performed no experiment or repair run. Any successor follows the existing checkpoint, Rust-test, benchmark and resource gates; a failed control blocks performance interpretation.
- **Outcomes and next actions:** A passing counter control permits a newly frozen accounting panel. A semantic regression blocks that panel. A timeout remains a censored measurement, not a proof of infeasibility.
- **Recheck trigger:** A committed counted-sum implementation with exact unit receipts.

## Resolution and history

2026-12-11: Recorded during retained-output recovery. The lane report labels all work ratios incomplete and suppresses direct work ratios. No experiment was rerun and no PCC claim was created. Unresolved. `[pcc:unverified]`

2026-12-12: The counted-replay implementation and both scoped exit conditions are satisfied by the successor evidence linked above. Baseline lane tests passed 8/8; repaired tests passed 9/9 and F4 controls 23/23. Clippy retains 33 pre-existing errors outside the lane and is not claimed clean. The fresh full-schedule invocation was censored at the original 20-minute cap at `p=83,d=5,m=4,base=candidate` replicate 0 arm 5, retaining 197/378 main arms, 32 complete six-arm cells, one five-arm partial cell and 30 untouched F101/F127 cells. The thin diagnostic was not reached. These are retained resource limits, not a narrowed panel or proof of infeasibility. No historical row was rewritten and no wall-time, sub-rho, end-to-end or improvement claim is made. The separate complete-panel obligation remains open in the successor report; resolving this record does not resolve that resource boundary. `[pcc:unverified]`
