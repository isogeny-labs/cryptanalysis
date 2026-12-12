# Resume: cryptanalysis @ research/prime-field-relation-lane-2-20261210

## Goal

Run lane 2's controlled algebraic-cluster comparison on public toy split-graph and identical-base Semaev systems: incumbent, balanced root-slope, GAG-selected, learn-once refutation-cone replay, matched random presentation, and a direct public group-scan reference. Require a two-direction semantic bridge, exact witnesses and independent rank. Charge planning, all candidates, extra fibers, misses, lifting, sign recovery and exact fallback. Distinguish solver-stage constants from a new relation source. Also retain the auxiliary raw/sym/rrsub per-level `max_cols` diagnostic and the Track-26 candidate-baseline qualification without replacing the main objective. No PCC claim, PR, branch push, `docs/ACTIVE.md` edit, paid backend, or old `prime_field_relation_search_20261210` artifact path.

## Lead / hypothesis

The source leads are `LEAD-ICE-gag-contraction-planner` and `LEAD-ICP-split-graph-secant-presentation`, plus the 2026-12-09 cube-root/refutation-cone module. Predictions are frozen in `research/prime_field_relation_execution_20261210/lanes/lane2/PREDICTIONS.md`: degree/matrix reductions may survive at solver stage, but full natural-relation accounting is expected to erase many gains; cone replay must have zero false negatives and exact SAT fallback; no arm is expected to change query/witness growth. The direct group reference is independent of all polynomial solvers.

## Spec

Controlling files:

- `research/prime_field_relation_execution_20261210/lanes/lane2/PROTOCOL.md`
- `research/prime_field_relation_execution_20261210/lanes/lane2/PREDICTIONS.md`
- `research/prime_field_relation_execution_20261210/lanes/lane2/input-manifest.json`
- `research/prime_field_relation_execution_20261210/lanes/lane2/seed-manifest.json`
- `suite/src/cryptanalysis/prime_field_relation_lane2.rs`
- `suite/src/bin/prime_field_relation_lane2.rs`
- `suite/src/cryptanalysis/f4_fp.rs` and `suite/examples/pkm_tower_pilot.rs` (only per-level instrumentation)

The panel uses F17 plus F83/F101/F127 at graph degrees 3/4/5, arities 2/3/4, a pre-outcome-amended deterministic eight-target solver panel per cell (four training/four held out), and the frozen SHA-256/SplitMix64 stream manifest. The independent reference still enumerates every finite target. Replicate 0 covers every cell; wall replicates 1/2 cover F17 and d=3 only. See `AMENDMENT-20261210-preoutcome.md`. The exact public scan is admitted because the current recursive GB root extractor lacks complete operation accounting. Auxiliary PKM: F786433, m=2, t=2/3/4, raw/sym/rrsub, one natural random target, serial, two-second system cap; the unmodified baseline binary is `/tmp/opencode/pkm_tower_pilot_baseline`.

Planned full command after release build and checkpoint gate:

```sh
python3 tools/benchrec.py run benchmarks/records/<record>.json -- \
  suite/target/release/prime_field_relation_lane2 \
  --out research/prime_field_relation_execution_20261210/lanes/lane2/run \
  --replicates 3
```

Auxiliary commands (same record, separate invocations):

```sh
/tmp/opencode/pkm_tower_pilot_baseline --kinds kummer --m 2 \
  --controls tower,sym,rrsub --t-min 2 --max-t 4 --planted 0 --random 1 \
  --ladder-t none --budget 2 --out research/prime_field_relation_execution_20261210/lanes/lane2/pkm-baseline.jsonl
suite/target/release/examples/pkm_tower_pilot --kinds kummer --m 2 \
  --controls tower,sym,rrsub --t-min 2 --max-t 4 --planted 0 --random 1 \
  --ladder-t none --budget 2 --out research/prime_field_relation_execution_20261210/lanes/lane2/pkm-instrumented.jsonl
```

## State

- Created branch from parent `0ec8a6ce0`; worktree `/home/adamburan/work/wt-prime-field-relation-lane-2-20261210`.
- Froze protocol, predictions, inputs and seed manifest before outcomes. The subsequent smoke/full outcomes and all implementation failures are retained below; no experiment was rerun during the final recovery.
- Implemented fixture regeneration, all merge-tree presentations, exhaustive two-direction semantic bridge, exact public recovery, independent rank, cold F4 filter, two-point cone learning/replay with all four secant branches, random arm and direct reference.
- Added non-semantic `level_max_cols` to `f4_fp::F4Report` and exposed it in PKM rows. Built and preserved the unmodified PKM baseline binary.
- `cargo check --lib --bin prime_field_relation_lane2 --example pkm_tower_pilot` passes. Rustfmt on the new module/binary passes. Full-library strict Clippy fails on 33 pre-existing unrelated lints; the final rerun has no lane-originated lint.
- Initial release unit tests had three failures (`all_m4_trees_accept_a_natural_witness`, `exhaustive_f17_semantic_bridge_and_direct_parity`, `cone_replay_certifies_misses_and_falls_back_on_sat`). The first two were fixed by starting internal merge-variable indices at `m` instead of zero. The cone test then exposed a second issue: the GAG selection gate incorrectly rejected allowed non-target S3 fibers as semantic failures. The gate now requires exact final witness parity while retaining those fibers as charged evidence. A separate instantiation test against the existing `semaev_s3` formula passes. The next rerun reached `no-unsat-training-pair` because every coefficient-vanishing training target was non-generic. Cone learning searched target-independent `beta` translations with the correctly transformed cubic and recorded `NonGenericTrainingTarget` on every attempt. Coefficient inspection showed that the two matched-control UNSAT targets have `x_R=0`, so `x_R^2` vanishes under every translation. The control now records `no-generic-refutation-trace` with exact fallback. A separate thin two-column F17 membership fixture (`V=[5,6]`, `h=[8,2]` through the actual base ordinates) is a correctness-only cone diagnostic, not a performance/yield control. Replay false negatives are counted separately from cold-F4 filter false negatives. See `AMENDMENT-20261211-cone-diagnostic.md`. The final release lane test is 8/8 passed; the `f4_fp` release test is 23/23 passed. Strict Clippy still fails only on 33 pre-existing unrelated library lints. All earlier failures are retained for the report.
- F17 smoke completed under benchrec: 36 arm summaries, 25.501 s, zero missing/unexpected witnesses, zero replay or cold-filter false negatives, and no rank mismatches. Main-panel cone statuses are five `no-unsat-training-pair` and one `no-generic-refutation-trace`. The direct public scan has lower L0 wall time than every F4-filter arm in this smoke panel, but its charged-work field is not valid (next bullet). Raw smoke files are under `research/prime_field_relation_execution_20261210/lanes/lane2/smoke/`.
- Full run exited 1 after 1316.388 s at the declared outer cap. It retains 196 complete raw arm files/2536 rows: 32 cell-replicates have all six arms, F83 d5 m4 r0 has only incumbent/balanced/GAG/cone, and all 30 F101/F127 cell-replicates are untouched. The preceding cone file is complete; that cell's random/direct arms, full summaries/result/receipts and the thin-diagnostic raw output were not reached. There are 288 F4 timeouts, zero caps, zero missing/unexpected witnesses and zero false negatives in retained rows. Full rank is unknown. See `run-full/CENSORED.txt` and `REPORT.md`.
- Recovery source audit found `UNCHARGED_GROUP_REPLAY`: every exact scan's `ToyCurve::sum` uses uncounted arithmetic. Direct target rows record zero charged work despite group additions, and all other charged totals omit those replay additions. Full TargetRow sums also omit aggregate rank/planning/cone-compiler charges. Therefore complete native work is unknown and no improvement is claimed. The obstruction is tracked in `problems/prime-field-lane2-uncharged-group-replay.md` and the problem index.
- Recovery wrote `REPORT.md`, editable `lane2.svg`, six-page combined `REPORT.pdf`, `analysis.json`, `comparison.csv`, `validation.json`, reproducible reporting scripts and `research_notes/prime_field_relation_execution_20261210/lane2.md`. All 236 retained smoke/full files are hash-pinned in the benchmark record. The record is closed `censored`; progress regenerated and `python3 tools/benchrec.py gate` passes locally. AWS credentials are unavailable, so raw objects were not uploaded from this session; the small raw files are committed in Git for the existing CI upload path.
- Conductor conflict checks allow the new execution-root lane scopes. `coord_start_work(attach_to="T-173")` repeatedly returned internal error 500, so no valid lease was obtained; this is recorded rather than relabelled. T-171 paths are not used.

## Next steps

1. Recovery reporting is complete; commit locally and push the final Git-transport lane checkpoint. Do not open a PR or push the research branch.
2. A future authorized continuation should first repair counted `ToyCurve::sum` replay and add exact nonzero-cost unit controls, as specified in `problems/prime-field-lane2-uncharged-group-replay.md`. Do not reinterpret the retained work ratios as complete.
3. Only after that repair, freeze a fresh protocol/record before any corrected panel. The original full panel, full rank summaries, thin-diagnostic raw output and PKM auxiliary comparison remain unmet; no rerun is launched by this recovery.

## Runs in flight

None. The former full-panel PID 1526234 has exited with the retained censor marker; recovery did not rerun it. The PKM comparison was not started. No scientific process, background benchmark, cloud job or paid resource is active.

## Stop and success conditions

Stop after all frozen cells/replicates or the declared 20-minute outer cap. Every cap/timeout remains a row and triggers exact recovery. Success requires exact two-direction semantic parity, zero unrepaired false negatives, complete charged accounting, retained failures, a bench record and hardware manifest, source-linked notes/report/SVG/PDF, a no-new-theorem statement or proof map, and a final local commit. A matrix/degree/wall reduction alone is only engineering; a new relation source requires lower total query/witness growth. The historical F127/d5 caps and the unresolved PKM `--jobs 1` verdict remain unchanged. If a required counter is missing, the affected total is unknown, never zero.
