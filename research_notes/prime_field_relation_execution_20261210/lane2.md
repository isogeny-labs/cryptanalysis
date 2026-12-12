# Lane 2: GAG / balanced root-slope / cone replay

## Do presentation planning, balanced merges or learned refutation cones improve identical-base prime-field relation search?

### Takeaway

The retained evidence does not establish a native improvement or new relation source. F17 smoke completed, but the full panel capped after 196 raw arm files: 32 cell-replicates have all six arms, one has only incumbent/balanced/GAG/cone, and all 30 F101/F127 cell-replicates are untouched. Every retained row has exact expected/recovered witness parity and zero false negatives; full-run rank summaries are missing. A recovery source audit also found that every arm's `ToyCurve::sum` group replay is uncharged, so complete native work is unknown. `[pcc:unverified]`

### Cited findings

- The frozen systems, eight-target solver schedule, semantic bridge, charged-accounting boundary and acceptance criteria are in [PROTOCOL.md](../../research/prime_field_relation_execution_20261210/lanes/lane2/PROTOCOL.md); [PREDICTIONS.md](../../research/prime_field_relation_execution_20261210/lanes/lane2/PREDICTIONS.md) predates outcomes. The [pre-outcome amendment](../../research/prime_field_relation_execution_20261210/lanes/lane2/AMENDMENT-20261210-preoutcome.md) explicitly limits solver coverage while retaining full-population reference enumeration.
- The [full censor marker](../../research/prime_field_relation_execution_20261210/lanes/lane2/run-full/CENSORED.txt) stops before random arm 4 at F83 d=5,m=4,r0. The preceding 36-row cone file is complete; that cell's random/direct arms, all F101/F127 cells, full summaries and the thin-diagnostic raw output are absent. See [REPORT.md §3](../../research/prime_field_relation_execution_20261210/lanes/lane2/REPORT.md#3-exact-coverage-and-censoring).
- All 2,536 full rows and 464 smoke rows have zero missing/unexpected witnesses and zero cold/replay false negatives. Smoke has 36/36 rank-4 summaries matching reference rank 4. Full rank is unknown, not inferred from witness parity. Exact totals and held-out aggregates are in [analysis.json](../../research/prime_field_relation_execution_20261210/lanes/lane2/analysis.json).
- Balanced root-slope reduces the incomplete per-target work row sum in 7/15 replicate-0 cells (11/33 including replicates); GAG and cone do so in 0/33. F17 m=2 maximum degree drops from 6 to 3 on the candidate base and 4 on the nongraph control, while F4 field operations rise. These are solver-stage/incomplete-accounting diagnostics, not native gains. See [comparison.csv](../../research/prime_field_relation_execution_20261210/lanes/lane2/comparison.csv) and [REPORT.md §§5–6](../../research/prime_field_relation_execution_20261210/lanes/lane2/REPORT.md#5-complete-f17-smoke-comparison).
- Main-panel cone replay learns no cone in the six smoke cells: five report `no-unsat-training-pair`, and F17-N-m2 reports `no-generic-refutation-trace` after 17 `NonGenericTrainingTarget` failures. All 24 held-out evaluations fall back with zero false negatives. The separate thin fixture passes only as a unit correctness control; its panel output was not reached. See [cone amendment](../../research/prime_field_relation_execution_20261210/lanes/lane2/AMENDMENT-20261211-cone-diagnostic.md).
- The [Rust source](../../suite/src/cryptanalysis/prime_field_relation_lane2.rs) calls uncounted `ToyCurve::sum` at `exact_scan`; direct target rows consequently record zero charged work despite nonzero sign candidates. `FieldOps::charged` cannot repair omitted operations. The report therefore suppresses direct work ratios and labels every other work ratio incomplete. See [REPORT.md §4.2](../../research/prime_field_relation_execution_20261210/lanes/lane2/REPORT.md#42-uncharged_group_replay-accounting-defect).
- The [editable SVG](../../research/prime_field_relation_execution_20261210/lanes/lane2/lane2.svg), [combined PDF](../../research/prime_field_relation_execution_20261210/lanes/lane2/REPORT.pdf) and [validation receipt](../../research/prime_field_relation_execution_20261210/lanes/lane2/validation.json) retain the coverage, ratios, censoring and accounting warning. No experiment was rerun during recovery.

### Inferences

- Charging every GAG candidate and the cone cold-learning panel erases the selected-presentation advantage in the retained incomplete row-sum model. This supports the frozen planning-cost prediction but does not prove an asymptotic obstruction.
- Balanced root-slope remains worth a corrected solver-stage study because some row sums and F17-C-m4 F4 operations fall. The uncharged group replay and missing full summaries block promotion to a pipeline improvement.
- Exact witness parity across presentations is evidence against a changed relation distribution on these retained targets. It is not proof that no other relation source exists, and it does not supply the missing full rank check.

### Gaps and next discriminating action

Route all `ToyCurve::sum` arithmetic through `CountField`, add a direct-row nonzero-cost control, and pin the corrected implementation. A fresh pre-outcome protocol and benchmark record are then required before a corrected panel. The obstruction and acceptance conditions are tracked in [the lane-2 problem record](../../problems/prime-field-lane2-uncharged-group-replay.md). The PKM per-level auxiliary panel was not started; the Track-26 comparator remains unevaluated; no PCC claim or new Lean theorem is created. The recovery task deliberately did not rerun any experiment. `[pcc:unverified]`

### Sources checked

The protocol's research-kb and primary-source inventory is retained in [PROTOCOL.md §9](../../research/prime_field_relation_execution_20261210/lanes/lane2/PROTOCOL.md#9-sources-checked), including GAG lead `source:7957bdffd5730cca471c3b5cc8d42003`, cone literature `source:5f1e8c9958e34f20240d7b93da46d1ac`, split-graph lead `source:abae5c25dda31ef721a7d9e56490c7c3`, and the local cone implementation. Recovery inspected those frozen pointers, the actual Rust source, predictions, amendments, benchmark commands, smoke result/summaries and every retained raw JSONL row. No new literature-absence claim is made.
