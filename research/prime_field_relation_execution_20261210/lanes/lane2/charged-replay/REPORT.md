# Lane 2 successor: charged exact-scan group replay

**Status: `CENSORED; COUNTED_GROUP_REPLAY_CONTROLS_PASS; NO_SPEEDUP_OR_END_TO_END_CLAIM`.**
Every mathematical, implementation and empirical statement is producer-side `[pcc:unverified]`. No PCC claim, relation-source improvement, wall-time speedup, sub-rho result, or ECDLP solve is asserted. `[pcc:unverified]`

![Charged replay evidence](charged-replay.svg)

## 1. Repair and exact controls

Production `exact_scan` now computes every full sum with `CountField::point_sum`, folding through counted `point_add`. The original `ToyCurve::add/sum` implementation remains only as a `cfg(test)` oracle. Witness acceptance still compares the full public group sum with the target independently of polynomial-zero classification; expected witnesses come from the separately enumerated direct reference. `[pcc:unverified]`

The unchanged baseline passed 8/8 lane tests. After the repair, the exact direct control passed and the full lane passed 9/9; the existing F4 controls passed 23/23. The required Clippy invocation exited 101 with 33 pre-existing errors outside `prime_field_relation_lane2.rs`; no lint was suppressed and no clean-Clippy claim is made. `[pcc:unverified]`

| F17 candidate, m=2, target [0,6] | Exact required and observed value |
| --- | ---: |
| X candidates / sign candidates / witnesses | 16 / 64 / 3 |
| Group calls / doubles | 128 / 8 |
| Field adds / muls / inversions | 344 / 192 / 56 |
| Charged equivalents | 344 + 192 + 32×56 = **2,328** |
| Historical defective direct charge | 0 (historical row retained unchanged) |

The test also checks all 64 counted sums against the original test-only arithmetic and requires exact `FieldOps` equality with the independent full reference. `[pcc:unverified]`

## 2. Frozen panel and retained coverage

The fresh protocol, predictions, seed manifest, source pins and analyzer were committed at `a12d36e6eb2522eb2fcfbf8b5d7f76fcc69899c8` before panel outcomes. The original study ID and random streams were reused intentionally for pairing, not independent sampling. The command requested all 63 original cell-replicates, all six arms and the thin-cone diagnostic with no `--only` filter. `[pcc:unverified]`

| Coverage | Retained |
| --- | ---: |
| Main raw arms | 197 / 378 |
| Complete six-arm cell-replicates | 32 / 63 |
| Partial cell-replicates | 1 |
| Untouched cell-replicates | 30 |
| Flushed arm summaries | 197 |
| Construction / independent reference receipts | 5 / 14 |
| Thin-cone diagnostic rows | 0 |

Exact stop/resource boundary: `20-minute outer cap exceeded at p=83,d=5,m=4,base=candidate replicate 0 arm 5`. A 20-minute cap is a censored resource outcome, not proof of infeasibility. `comparison.csv` retains every partial and untouched cell with its missing arms; none is replaced by a filtered run. `[pcc:unverified]`

## 3. Witness, rank and charge validation

| Check | Exact retained outcome |
| --- | ---: |
| Main target rows | 2,544 |
| Expected / recovered witness occurrences | 475,502 / 475,502 |
| Missing / unexpected witnesses | 0 / 0 |
| Cold / replay false negatives | 0 / 0 |
| F4 timeouts / caps | 254 / 0 |
| Independent panel-rank mismatches | 0 |
| Direct arms checked against independent reference charges | 32 |
| Analyzer errors | 0 |

Every completed direct target row must equal the independent full-reference charge, and every eight-target direct summary must have exactly eight times the reference group/field counters. These checks cover every retained direct arm, not only the F17 unit fixture. `[pcc:unverified]`

| Charge component over retained arms | Charged equivalents |
| --- | ---: |
| Target-row sum | 115,476,597,775 |
| Aggregate independent-rank work | 5,261,526 |
| Derived GAG planning-extra rank work | 3,431,277 |
| Cone compiler learning work | 187,286 |
| Reconciled ArmSummary total | 115,485,477,864 |

Fixture construction, rejected graph proposals, independent reference construction and full-reference rank remain in `run-full/result.json` receipts. Planning, cone learning, replay/fallback and exact recovery remain in their raw rows and summaries. Missing cells are not zero-filled. `[pcc:unverified]`

### Replicate-0 direct/reference controls

| Cell | Charge per direct target | Group calls | Doubles | Field adds / muls / inversions |
| --- | ---: | ---: | ---: | ---: |
| F17-C-m2 | 2,328 | 128 | 8 | 344 / 192 / 56 |
| F17-N-m2 | 2,328 | 128 | 8 | 344 / 192 / 56 |
| F17-C-m3 | 36,104 | 1,536 | 88 | 5,320 / 2,880 / 872 |
| F17-N-m3 | 36,326 | 1,536 | 82 | 5,350 / 2,880 / 878 |
| F17-C-m4 | 439,128 | 16,384 | 968 | 64,664 / 34,752 / 10,616 |
| F17-N-m4 | 442,280 | 16,384 | 936 | 65,112 / 34,896 / 10,696 |
| F83-d3-m2 | 5,460 | 288 | 12 | 804 / 432 / 132 |
| F83-d3-m3 | 130,464 | 5,184 | 144 | 19,152 / 9,936 / 3,168 |
| F83-d3-m4 | 2,396,652 | 82,944 | 2,244 | 351,660 / 181,440 / 58,236 |
| F83-d4-m2 | 9,904 | 512 | 16 | 1,456 / 768 / 240 |
| F83-d4-m3 | 313,462 | 12,288 | 322 | 46,006 / 23,808 / 7,614 |
| F83-d4-m4 | 7,612,304 | 262,144 | 6,416 | 1,116,656 / 574,368 / 185,040 |
| F83-d5-m2 | 15,660 | 800 | 20 | 2,300 / 1,200 / 380 |
| F83-d5-m3 | 621,914 | 24,000 | 478 | 91,210 / 46,800 / 15,122 |

### Retained replicate-0 paired accounting diagnostics

Ratios are incumbent/arm under the corrected declared accounting model. They are not called improvements and do not satisfy wall-time, growing-size, matched-rho, or end-to-end gates. Blank cells are censored. `[pcc:unverified]`

| Cell | Arms | I work | B work | GAG work | Cone work | Random work | Direct work |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| F17-C-m2 | 6 | 69,798 | 98,874 | 118,781 | 188,457 | 98,874 | 18,934 |
| F17-C-m3 | 6 | 3,001,258 | 3,814,263 | 7,826,059 | 10,827,197 | 3,814,263 | 291,476 |
| F17-C-m4 | 6 | 107,430,772 | 105,331,420 | 474,493,311 | 579,824,611 | 135,765,170 | 3,532,096 |
| F17-N-m2 | 6 | 56,578 | 128,602 | 102,862 | 159,420 | 128,602 | 18,866 |
| F17-N-m3 | 6 | 3,068,633 | 3,361,970 | 6,912,540 | 9,981,050 | 3,361,970 | 291,911 |
| F17-N-m4 | 6 | 99,638,489 | 101,378,537 | 469,411,191 | 570,789,609 | 101,378,537 | 3,560,371 |
| F83-d3-m2 | 6 | 111,608 | 125,148 | 172,276 | 291,096 | 111,608 | 43,834 |
| F83-d3-m3 | 6 | 27,213,912 | 32,075,052 | 59,232,761 | 86,446,491 | 27,213,912 | 1,045,430 |
| F83-d3-m4 | 6 | 1,338,420,056 | 943,792,944 | 4,866,991,083 | 5,841,957,546 | 872,279,265 | 19,201,596 |
| F83-d4-m2 | 6 | 350,346 | 313,293 | 437,419 | 751,028 | 313,293 | 79,518 |
| F83-d4-m3 | 6 | 162,145,237 | 203,511,200 | 357,914,245 | 520,059,245 | 203,873,017 | 2,515,321 |
| F83-d4-m4 | 6 | 4,013,914,246 | 2,765,180,514 | 8,844,856,633 | 11,543,516,425 | 2,880,177,425 | 61,079,617 |
| F83-d5-m2 | 6 | 641,169 | 492,224 | 709,656 | 1,366,641 | 641,169 | 125,757 |
| F83-d5-m3 | 6 | 580,862,592 | 570,072,742 | 1,151,087,546 | 1,731,949,842 | 580,862,592 | 4,998,328 |
| F83-d5-m4 | 5 | 1,934,173,643 | 3,152,908,023 | 9,861,965,385 | 10,301,118,501 | 1,574,774,621 | — |

## 4. Cone, timeout and prediction review

Retained cone statuses: `{'learned-two-point': 3, 'no-generic-refutation-trace': 5, 'no-unsat-training-pair': 25}`. All certified misses, fallbacks, false negatives and two-second F4 timeouts remain in raw rows. The separate thin diagnostic runs only if the original schedule reaches it. `[pcc:unverified]`

| Frozen prediction | Outcome |
| --- | --- |
| Nonzero direct work and exact reference equality | Supported on every retained direct arm |
| Exact witness and independent-rank invariance | 0 missing, 0 unexpected, 0 rank mismatches |
| Corrected totals exceed incomplete historical totals where sums ran | Evaluated only as accounting; historical rows were not rewritten |
| Original cap may censor before completion | CENSORED; exact boundary above |
| No wall/sub-rho/end-to-end claim | Preserved |

Witness parity and equal panel rank argue against a changed relation distribution on these retained public fixtures; they do not prove that no other relation source exists. A bounded toy panel establishes no asymptotic result. `[pcc:unverified]`

## 5. Evidence and reproduction

Primary artifacts are `run-full/`, `analysis.json.xz`, `comparison.csv`, `controls-*.log`, `input-manifest.json`, `hardware.json`, `validation.json`, `charged-replay.svg`, and `REPORT.pdf`. The benchmark record is `benchmarks/records/20261212T0417Z-prime-field-lane2-charged-replay.json`; its status and raw hashes are retained separately from scientific standing. `[pcc:unverified]`

```sh
cargo test --release --lib prime_field_relation_lane2
python3 research/prime_field_relation_execution_20261210/lanes/lane2/charged-replay/analyze_outputs.py
python3 research/prime_field_relation_execution_20261210/lanes/lane2/charged-replay/render_report.py
```

No canonical IC leaderboard, curve-transfer graph, validation ledger, historical lane-2 row, or historical F127 cap is changed. The lane-specific SVG/PDF is the required visual report; canonical graphs remain current because no verified graphable result was produced. `[pcc:unverified]`
