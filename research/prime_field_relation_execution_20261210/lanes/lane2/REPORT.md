# Lane 2: GAG, balanced root-slope and cone-replay comparison

**Status: `CENSORED_PARTIAL; RETAINED_WITNESS_PARITY; NATIVE_WORK_COMPARISON_BLOCKED`.**
Every mathematical, implementation and empirical statement here is producer-side
`[pcc:unverified]`. No PCC claim, ECDLP solve, relation-source improvement,
Tier 0/1 speedup, or complete-panel result is asserted. `[pcc:unverified]`

![Lane 2 retained evidence](lane2.svg)

## 1. Outcome

The F17 smoke panel completed all 36 arm summaries. The full invocation retained
196 complete raw arm files and then stopped at its declared 20-minute outer cap.
It has 32 cell-replicates with all six arms, one cell-replicate with only the
incumbent/balanced/GAG/cone arms, and 30 untouched cell-replicates. No full-run
`result.json`, summary file, fixture-receipt file or cone-diagnostic raw file was
flushed. These are censored partial outputs, not a completed experiment.

Across all 2,536 retained full-run target rows, expected and recovered witness
counts are both 459,762, with zero missing witnesses, zero unexpected witnesses,
zero cold-filter false negatives and zero replay false negatives. These totals
count repeated planning, learning and evaluation occurrences; they are not a
unique-relation count. The 464 smoke rows likewise have 45,616 expected and
recovered occurrences with no discrepancies. All 36 smoke summaries have rank 4,
matching the independent panel-reference rank 4. Full-run rank summaries are
unavailable, so full-panel rank parity is **not** claimed. `[pcc:unverified]`

Balanced root-slope lowers the incomplete retained row-sum work in 7 of the 15
replicate-0 cells and 11 of all 33 retained cell-replicates. GAG and cone do not
lower that row sum below the incumbent in any retained cell-replicate. These are
partial accounting diagnostics only. A source audit found uncharged group replay
in every arm, so none of these ratios establishes a complete native-pipeline
improvement. The direct group scan has lower exploratory wall time throughout `[pcc:unverified]`
the F17 smoke panel, but its recorded charged work is invalidly zero at target-row
level and must not be used for a work ratio. `[pcc:unverified]`

## 2. Frozen question, inputs and implementation

`PROTOCOL.md` (frozen 2026-12-10) compares identical public point-decomposition
predicates under six arms: incumbent, balanced root-slope, GAG-selected,
cone-replay, matched random presentation, and a direct public group scan. The
solver panel has eight natural affine targets per cell: four training and four
held-out targets. It is not an all-target solver run. The independent reference
still enumerates every finite target. `PREDICTIONS.md` was frozen before outcomes;
`AMENDMENT-20261210-preoutcome.md` froze the reduced solver schedule before
outcomes, and `AMENDMENT-20261211-cone-diagnostic.md` records the later failed
natural cone control and separate correctness-only thin fixture.

The implementation is `suite/src/cryptanalysis/prime_field_relation_lane2.rs`,
with CLI `suite/src/bin/prime_field_relation_lane2.rs`. Exact source, protocol,
manifest and hardware SHA-256 values are in `analysis.json.xz`. The benchmark record
retains its original `commit=0ec8a6ce0578426ecbdac91cdeababeeb54aaec1` and
`commit_dirty=true`; recovery began at local commit `6f686df37`. Thus the record
is not relabelled as a clean-commit run. `[pcc:unverified]`

Both invocations used serial Rust, `RAYON_NUM_THREADS=1` and `taskset -c 0` on the
recorded AMD Ryzen Threadripper PRO 9975WX host. Frequency was not fixed and the
record's isolation is `unstated`; every wall result is L0 exploratory. The smoke
command exited 0 after 25.531 seconds (25.501357728 seconds inside the harness).
The full command exited 1 after 1,316.388 seconds. Its raw target-row wall sum is
1,310,593.746067 ms; independent reference construction and other harness work
are outside that row sum. `[pcc:unverified]`

## 3. Exact coverage and censoring

The frozen schedule has 63 main cell-replicates and 378 main raw arm files, plus
one thin-cone diagnostic output. The retained boundary is:

| Evidence | Exact retained outcome |
| --- | --- |
| F17 smoke | 6 cell-replicates, 36/36 arms, 36 summaries, complete |
| Full main panel | 196/378 raw arm files; 2,536 JSONL rows |
| Complete full cell-replicates | 32/63, all six arms |
| Partial full cell-replicate | `p=83,d=5,m=4,base=candidate`, r0: I/B/G/C only |
| Untouched full cell-replicates | 30/63: every F101 and F127 cell-replicate |
| Full finalization | No `result.json`, no `summary*.jsonl`, no fixture receipts |
| Thin cone diagnostic | Not reached; no `raw/cone-diagnostic.jsonl` |
| Auxiliary PKM panel | Not started; no baseline/instrumented outputs |

`run-full/CENSORED.txt` says exactly:

```text
20-minute outer cap exceeded at p=83,d=5,m=4,base=candidate replicate 0 arm 4
```

Arm 4 is the random-presentation arm. The cap is checked between arms, so the
preceding cone arm completed and its 36-row file is intact; the random and direct
arms did not start. No JSONL file is truncated. All 196 files parse, have the
expected row count for their arity/arm, and have unique arm/presentation/target
keys. The final cell's four retained arms remain usable as partial evidence, but
the cell is not a six-arm comparison. `[pcc:unverified]`

## 4. Validation and failure ledger

### 4.1 Retained-output checks

`analyze_outputs.py` performs row validation and aggregation only; it does not
recompute curve mathematics or manufacture missing summaries. `analysis.json.xz`
contains every full arm aggregate and separate four-target `held_out` aggregate.
`comparison.csv` contains all 33 retained cell-replicates, exact integer row sums,
wall sums, selections and ratios. Missing arms remain empty, never zero.

| Check | Outcome |
| --- | --- |
| Smoke/full F17 r0 replay | 36/36 raw files identical after removing wall time |
| Deterministic cross-replicate comparisons | 83/90 identical after removing wall time and replicate number |
| Seven non-identical comparisons | All at F83 d=3,m=4; retained, not overwritten |
| Smoke witness parity | 464 rows; 0 missing, 0 unexpected |
| Full witness parity | 2,536 rows; 0 missing, 0 unexpected |
| Smoke rank | 36/36 summaries: rank 4 = expected rank 4 |
| Full rank | Unknown: no full summaries were flushed |
| Cold/replay false negatives | 0 in every retained row |
| F4 nonzero caps | 0; two-second timeouts are separately retained below |

The seven repeatability differences are incumbent r1/r2, balanced r1, GAG r1/r2,
and cone r1/r2 at F83 d=3,m=4. Six involve different timeout counts; GAG r2 has
nine timeouts in both runs but different timed F4 work. This is why wall-panel
replicates are not promoted to deterministic operation-count repeats.
Random-arm replicates are independent presentation selections, not repeatability
checks. `[pcc:unverified]`

### 4.2 `UNCHARGED_GROUP_REPLAY` accounting defect

The frozen protocol requires complete charged native work. The retained source
does not meet that requirement:

- `exact_scan` computes `full_sum = fixture.curve.sum(&pts)` for every sign
  candidate (`prime_field_relation_lane2.rs:1318`).
- `ToyCurve::sum` folds through `ToyCurve::add` (`:227-230`), which uses uncounted
  base arithmetic rather than `CountField`.
- `FieldOps::charged` prices recorded adds/muls/inversions (`:50-52`), so those
  group additions are absent from every arm's charged total.
- In the group-only direct arm, target rows consequently record
  `charged_muladd_equiv=0` despite nonzero X/sign candidates and group work.
  For example, see `run-full/raw/p=17,d=2,m=2,base=candidate-r0-direct.jsonl:1`.

Full `TargetRow` sums additionally omit aggregate rank work, GAG planning-extra
rank work and cone compiler-only learning charges. Smoke `ArmSummary` totals add
those aggregate charges but still omit `ToyCurve::sum`. Therefore **all charged
work totals and ratios below are incomplete diagnostics; complete native work is
unknown, not zero.** Direct work ratios are suppressed in `comparison.csv`.
Wall time remains an L0 diagnostic and does not repair the accounting gap.
The blocker and its acceptance conditions are tracked in
`problems/prime-field-lane2-uncharged-group-replay.md`.
`[pcc:unverified]`

### 4.3 Earlier implementation failures retained

The pre-panel producer history in `.resume/RESUME.md` records three initial test
failures: `all_m4_trees_accept_a_natural_witness`,
`exhaustive_f17_semantic_bridge_and_direct_parity`, and
`cone_replay_certifies_misses_and_falls_back_on_sat`. Merge-variable indices were
corrected to start at `m`; the GAG semantic gate was corrected to require final
witness parity without rejecting allowed non-target S3 fibers. The matched
nongraph cone control then exposed `x_R=0` on both UNSAT targets, so every tested
translation remained non-generic. It now records exact fallback rather than a
false certificate. The same producer record reports final lane tests 8/8 and
`f4_fp` tests 23/23, with strict full-library Clippy still failing on 33
pre-existing unrelated lints. Those tests were not rerun during this recovery;
the claims remain producer history, not independent verification.
`[pcc:unverified]`

## 5. Complete F17 smoke comparison

`C` denotes the candidate split graph and `N` the matched nongraph control. `I`,
`B`, `G`, `C` and `D` denote incumbent, balanced, GAG, cone and direct scan.
The following are the exact recorded smoke `ArmSummary` totals, subject to the
uncharged-group-replay defect above. Ratios are `I/arm`; values above 1 favor the
candidate only within this incomplete accounting model. `[pcc:unverified]`

| Cell | I work | B work (I/B) | G work (I/G) | C work (I/C) |
| --- | ---: | ---: | ---: | ---: |
| F17-C-m2 | 51,174 | 80,250 (0.637682) | 90,845 (0.563311) | 141,897 (0.360642) |
| F17-N-m2 | 42,610 | 114,634 (0.371705) | 84,238 (0.505829) | 126,828 (0.335967) |
| F17-C-m3 | 2,712,426 | 3,525,431 (0.769388) | 7,248,395 (0.374211) | 9,960,701 (0.272313) |
| F17-N-m3 | 2,778,025 | 3,071,362 (0.904493) | 6,331,324 (0.438775) | 9,109,226 (0.304968) |
| F17-C-m4 | 103,917,748 | 101,818,396 (1.020619) | 462,197,727 (0.224834) | 564,016,003 (0.184246) |
| F17-N-m4 | 96,100,249 | 97,840,297 (0.982215) | 457,027,351 (0.210272) | 554,867,529 (0.173195) |

Only F17-C-m4 has B below I, by 2.0619% in the recorded incomplete total. GAG's
training of every candidate dominates its selected-presentation evaluation, and
cone adds another complete cold learning panel. No GAG or cone total approaches
the incumbent. `[pcc:unverified]`

### 5.1 Exploratory wall time

| Cell | I ms | B ms | G ms | C ms | D ms | I/D |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| F17-C-m2 | 1.692156 | 1.766719 | 5.154876 | 2.580777 | 0.209016 | 8.095820 |
| F17-N-m2 | 0.894171 | 2.540597 | 1.775021 | 2.782103 | 0.210098 | 4.255971 |
| F17-C-m3 | 43.958584 | 82.484223 | 225.560253 | 362.074061 | 4.529541 | 9.704865 |
| F17-N-m3 | 26.744335 | 33.469673 | 84.395670 | 90.669857 | 2.103657 | 12.713258 |
| F17-C-m4 | 1513.909766 | 885.597923 | 4289.949794 | 5201.806979 | 24.257107 | 62.410978 |
| F17-N-m4 | 734.768804 | 690.397266 | 3636.721668 | 5331.762171 | 20.804963 | 35.316996 |

D is faster than I in all six smoke cells and faster than every algebraic arm in `[pcc:unverified]`
this panel. B is faster than I only on the two m=4 cells. These are unisolated `[pcc:unverified]`
single-run L0 observations, not qualified speedups. `[pcc:unverified]`

### 5.2 Solver-stage degree and F4 work

Each entry is `maximum degree / total F4 field operations` over all charged
queries in that arm, including GAG planning and cone learning.

| Cell | I degree/ops | B degree/ops | G degree/ops | C degree/ops |
| --- | ---: | ---: | ---: | ---: |
| F17-C-m2 | 6 / 5,440 | 3 / 7,800 | 6 / 9,275 | 6 / 14,715 |
| F17-N-m2 | 6 / 4,950 | 4 / 11,688 | 6 / 10,246 | 6 / 15,196 |
| F17-C-m3 | 7 / 2,011,046 | 7 / 2,723,955 | 7 / 5,744,426 | 7 / 7,755,472 |
| F17-N-m3 | 7 / 2,056,562 | 7 / 2,249,915 | 7 / 4,789,748 | 7 / 6,846,310 |
| F17-C-m4 | 7 / 95,973,252 | 7 / 93,647,868 | 7 / 432,747,316 | 7 / 526,395,184 |
| F17-N-m4 | 7 / 87,838,454 | 7 / 89,477,814 | 7 / 426,562,775 | 7 / 516,040,589 |

The m=2 degree reduction survives exactly as predicted, but total F4 operations
increase. No m=3/4 degree reduction occurs in this smoke panel. F17-C-m4 has a
small balanced field-operation reduction; the matched nongraph m=4 control does
not. This is solver-stage engineering evidence only. `[pcc:unverified]`

### 5.3 Cone outcome

Five main smoke cone cells report `no-unsat-training-pair`; F17-N-m2 reports
`no-generic-refutation-trace`. There are 65 cone-learning attempts in total:
eight cold learning scans in each of the five no-UNSAT cells, and 25 attempts in
F17-N-m2, including 17 `NonGenericTrainingTarget` failures. No main smoke cell
learns a replay cone. All 24 held-out cone evaluations take fallback; none is a
certified replay miss. Replay and cold-filter false negatives are both zero.

The separate thin-fixture unit test asserts `learned-two-point`, at least one
certified miss, SAT fallback, exact witness parity and zero false negatives. That
is a correctness-only unit control. The full panel capped before writing its
thin-diagnostic raw output, so no diagnostic panel counts are claimed.
`[pcc:unverified]`

## 6. Retained full-panel comparison

The exact integer values below are sums of per-target `charged_muladd_equiv` over
all retained rows, including planning and learning. They omit the charges listed
in section 4.2 and are not complete native work. All replicate rows, separate
held-out aggregates and raw hashes are in `comparison.csv` and `analysis.json.xz`.
`[pcc:unverified]`

| Cell | I row sum | B row sum | G row sum | C row sum |
| --- | ---: | ---: | ---: | ---: |
| F17-C-m2 | 50864 | 79940 | 90463 | 141327 |
| F17-N-m2 | 42368 | 114392 | 83960 | 126328 |
| F17-C-m3 | 2709782 | 3522787 | 7244058 | 9953840 |
| F17-N-m3 | 2776722 | 3070059 | 6329252 | 9105974 |
| F17-C-m4 | 103898676 | 101799324 | 462156076 | 563955400 |
| F17-N-m4 | 96078118 | 97818166 | 456963055 | 554781221 |
| F83-d3-m2 | 89614 | 103154 | 139346 | 229102 |
| F83-d3-m3 | 26168482 | 31029622 | 57142179 | 83310661 |
| F83-d3-m4 | 1319218460 | 924591348 | 4676584355 | 4302298454 |
| F83-d4-m2 | 290636 | 253583 | 357869 | 611452 |
| F83-d4-m3 | 159629916 | 200995879 | 352887569 | 512517485 |
| F83-d4-m4 | 1538843483 | 1471343761 | 5338322681 | 5365375301 |
| F83-d5-m2 | 546732 | 397787 | 583803 | 981590 |
| F83-d5-m3 | 575864264 | 554222173 | 1114745751 | 1716975804 |
| F83-d5-m4 | 1562640799 | 1413874022 | 6089487399 | 8158330980 |

The corresponding replicate-0 ratios and GAG selections are:

| Cell | GAG selection | I/B | I/G | I/C |
| --- | --- | ---: | ---: | ---: |
| F17-C-m2 | dense-membership-s3 | 0.636277 | 0.562263 | 0.359903 |
| F17-N-m2 | dense-membership-s3 | 0.370376 | 0.504621 | 0.335381 |
| F17-C-m3 | raw-chain-s3 | 0.769215 | 0.374070 | 0.272235 |
| F17-N-m3 | raw-chain-s3 | 0.904452 | 0.438713 | 0.304934 |
| F17-C-m4 | rootslope-tree-2 | 1.020622 | 0.224813 | 0.184232 |
| F17-N-m4 | rootslope-tree-2 | 0.982211 | 0.210254 | 0.173182 |
| F83-d3-m2 | dense-membership-s3 | 0.868740 | 0.643104 | 0.391153 |
| F83-d3-m3 | raw-chain-s3 | 0.843339 | 0.457954 | 0.314107 |
| F83-d3-m4 | rootslope-tree-2 | 1.426812 | 0.282090 | 0.306631 |
| F83-d4-m2 | split-graph-secant-rootslope | 1.146118 | 0.812130 | 0.475321 |
| F83-d4-m3 | raw-chain-s3 | 0.794195 | 0.452353 | 0.311462 |
| F83-d4-m4 | rootslope-tree-1 | 1.045876 | 0.288263 | 0.286810 |
| F83-d5-m2 | split-graph-secant-rootslope | 1.374434 | 0.936501 | 0.556986 |
| F83-d5-m3 | rootslope-tree-1 | 1.039049 | 0.516588 | 0.335395 |
| F83-d5-m4 | raw-chain-s3 | 1.105219 | 0.256613 | 0.191539 |

GAG and cone planning select the same presentation in 30/33 retained
cell-replicates. The exceptions are F83-d3-m4 r1 (`rootslope-tree-4` versus
`raw-chain-s3`), F83-d4-m4 r0 (`rootslope-tree-1` versus `rootslope-tree-4`), and
F83-d5-m3 r0 (`rootslope-tree-1` versus `raw-chain-s3`). Time-capped F4 work can
change the training minimum; these differences are retained rather than treated
as deterministic selection replay. `[pcc:unverified]`

### 6.1 Every timeout group

There are 288 F4 timeouts in 288 rows and zero nonzero column/nonzero caps. Each
timeout makes the filter non-certifying and exact public recovery still runs.
`exact_scan_fallbacks=0` counts contradicted certified UNSAT events, not these
ordinary exact scans after a non-certifying/timeout filter. `f4_sat` includes
non-inconsistent timeout results and must not be read as 2,368 proved SAT systems. `[pcc:unverified]`

| Cell/rep | I | B | G | C | Random | Total |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| F83-d3-m4 r0 | 0 | 0 | 9 | 27 | 5 | 41 |
| F83-d3-m4 r1 | 4 | 1 | 20 | 18 | 8 | 51 |
| F83-d3-m4 r2 | 2 | 0 | 9 | 11 | 0 | 22 |
| F83-d4-m4 r0 | 8 | 8 | 28 | 36 | 8 | 88 |
| F83-d5-m3 r0 | 0 | 3 | 2 | 0 | 1 | 6 |
| F83-d5-m4 r0 | 8 | 8 | 28 | 36 | 0 | 80 |

No other retained arm group has a timeout. Despite the timeouts, every retained
row has exact expected/recovered witness parity and zero false negatives. This
does not make the capped panel complete or prove performance at larger sizes. `[pcc:unverified]`
`[pcc:unverified]`

## 7. Prediction review

| Frozen prediction | Retained outcome |
| --- | --- |
| Lower degree on some split-graph cells | Supported at F17 m=2; not observed at F17 m=3/4 |
| Balanced full work generally not better | Incomplete B row sum is lower in 7/15 r0 cells, but complete work is unknown |
| GAG planning raises total work | Supported by every retained incomplete row-sum comparison: 0/33 below I |
| Cone needs fallback on SAT-heavy panels | Supported by smoke: five no-UNSAT cells, one non-generic control, 24 fallbacks |
| Zero cone false negatives | Holds in all retained rows; thin diagnostic panel was not reached |
| Random wins remain cell-specific | Raw random rows are retained; no dominance or new-source claim is made |
| Identical witnesses/rank argue against a new relation source | Witness parity holds everywhere retained; rank parity is available only for smoke |
| Native improvement requires complete charged work | Not satisfied by any arm because group replay is uncharged | `[pcc:unverified]`

No prediction is promoted to a theorem. In particular, identical witness sets do
not prove that no other relation source exists, and a bounded/censored toy panel `[pcc:unverified]`
does not establish an asymptotic result. `[pcc:unverified]`

## 8. Unresolved requirements and next discriminating action

- **Complete charged accounting:** blocked by `UNCHARGED_GROUP_REPLAY` and by
  missing full-run aggregate summaries. No native improvement is claimed. `[pcc:unverified]`
- **Complete frozen panel:** blocked by the outer cap; F101/F127, the last cell's
  random/direct arms, and the diagnostic output are absent. No experiment was
  rerun during recovery.
- **Full rank validation:** unavailable without the missing summaries; retained
  witness parity is not substituted for it.
- **PKM raw/sym/rrsub per-level widths:** not run; the historical global-max and
  unresolved `--jobs 1` verdict are unchanged.
- **Track-26 comparator:** remains a named candidate baseline only. No matched
  same-target replay, strong-rho timing or scalar-recovery claim was produced.
- **Formalization:** no new mathematical theorem is stated, so no new Lean theorem
  is supplied. The report is an empirical/accounting audit only.
- **Independent standing:** all results remain `[pcc:unverified]`; no PCC ledger
  entry is created.

The next discriminating implementation step is to route every `ToyCurve::sum`
through counted arithmetic, add a direct-row control proving nonzero charged work
for nonzero sign candidates, and pin the corrected source. A fresh pre-outcome
protocol and new benchmark record would then be required before any corrected
panel. That step was not executed here. `[pcc:unverified]`

## 9. Evidence map and reproduction

From the repository root, the recovery analysis and combined-PDF checks are:

```sh
python3 research/prime_field_relation_execution_20261210/lanes/lane2/analyze_outputs.py
python3 research/prime_field_relation_execution_20261210/lanes/lane2/render_report.py
```

Primary artifacts:

- `smoke/`: 36 raw arm files, two summary parts and `result.json`.
- `run-full/`: 196 raw arm files and the original `CENSORED.txt`.
- `analysis.json.xz`: source hashes, exact arm/held-out aggregates, coverage,
  timeout breakdown, repeatability mismatches and accounting audit.
- `comparison.csv`: 33 retained cell-replicates; absent values stay empty.
- `validation.json`: analysis, SVG and combined-PDF validation receipts.
- `lane2.svg`: editable vector visual; `REPORT.pdf`: report and visual combined.
- `benchmarks/records/20261211T0657Z-prime-field-relation-lane-2.json`: original
  commands, exit statuses, walls, host and censoring disposition.

No canonical IC leaderboard, curve-transfer graph, validation ledger or historical
F127 cap is changed. The lane-specific SVG is the required visual report; the
canonical graphs remain current because no verified scoreboard or graphable curve `[pcc:unverified]`
change resulted. `[pcc:unverified]`
