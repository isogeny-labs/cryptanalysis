# Lane 6 compact analysis

Decision: **negative**; guards=True; exact replay excluding timings=True. `[pcc:unverified]`

Intervals are two-sided 95% Wilson intervals. Rank is target-bearing exact relation rank; support rank deletes the target column.

## Rosetta holdout

Exact full-fiber reference: split=13846131663677972017689698223822890/83076789977792014721265417766910209 (0.166666666675); 2-smooth=55384526652573979378294898507427913/83076789977792014721265417766910209 (0.666666666675).

| cohort | arm | n | distinct | double | triple | mixed | deg3 | split [95%] | 2-smooth [95%] | rank | support rank | rejected |
|---|---|---:|---:|---:|---:|---:|---:|---|---|---:|---:|---:|
| holdout/r101 | selected | 32 | 5 | 0 | 0 | 17 | 10 | 0.1562 [0.0686,0.3175] | 0.6875 [0.5143,0.8205] | 5 | 5 | 0 |
| holdout/r101 | uniform_full_fiber | 32 | 2 | 0 | 0 | 15 | 15 | 0.0625 [0.0173,0.2015] | 0.5312 [0.3645,0.6913] | 2 | 2 | 0 |
| holdout/r101 | randomized_section | 32 | 6 | 0 | 0 | 17 | 9 | 0.1875 [0.0889,0.3531] | 0.7188 [0.5463,0.8444] | 6 | 6 | 0 |

Decision components for holdout/r101: `{"componentwise_cheaper": false, "frequency_exceeds": false, "independent_rank_advantage": false, "positive": false}`.

| holdout/r102 | selected | 32 | 4 | 0 | 0 | 17 | 11 | 0.1250 [0.0497,0.2807] | 0.6562 [0.4831,0.7959] | 4 | 4 | 0 |
| holdout/r102 | uniform_full_fiber | 32 | 7 | 0 | 0 | 14 | 11 | 0.2188 [0.1102,0.3875] | 0.6562 [0.4831,0.7959] | 7 | 7 | 0 |
| holdout/r102 | randomized_section | 32 | 7 | 0 | 0 | 11 | 14 | 0.2188 [0.1102,0.3875] | 0.5625 [0.3933,0.7183] | 7 | 7 | 0 |

Decision components for holdout/r102: `{"componentwise_cheaper": false, "frequency_exceeds": false, "independent_rank_advantage": false, "positive": false}`.


| cohort | arm | eval mul/attempt | eval square/attempt | eval inv/attempt | Miller double/add per attempt | recovery root calls/attempt | LA outer ops (all fields) |
|---|---|---:|---:|---:|---|---:|---:|
| holdout/r101 | selected | 3798.00 | 8066.00 | 135.00 | 27.00/18.00 | 1.00 | 505 |
| holdout/r101 | uniform_full_fiber | 2.00 | 1.00 | 0.00 | 0.00/0.00 | 1.00 | 202 |
| holdout/r101 | randomized_section | 2.00 | 1.00 | 0.00 | 0.00/0.00 | 1.00 | 606 |
| holdout/r102 | selected | 3798.00 | 8066.00 | 135.00 | 27.00/18.00 | 1.00 | 404 |
| holdout/r102 | uniform_full_fiber | 2.00 | 1.00 | 0.00 | 0.00/0.00 | 1.00 | 707 |
| holdout/r102 | randomized_section | 2.00 | 1.00 | 0.00 | 0.00/0.00 | 1.00 | 707 |

Negation closure by cohort: `{"development/r1": false, "development/r2": false, "development/r3": false, "holdout/r101": false, "holdout/r102": false, "replay/r201": false}`; pairs: `{"development/r1": 0, "development/r2": 0, "development/r3": 0, "holdout/r101": 0, "holdout/r102": 0, "replay/r201": 0}`.

Full-panel setup outer operations: `{"field_additions": 513, "field_inversions": 85, "field_multiplications": 1901, "field_squares": 5158, "group_additions": 88, "jet_divisions": 0, "jet_multiplications": 0, "miller_additions": 0, "miller_doublings": 0, "root_calls": 0}`; target fixture construction: `{"field_additions": 59988, "field_inversions": 9998, "field_multiplications": 223278, "field_squares": 606540, "group_additions": 10255, "jet_divisions": 0, "jet_multiplications": 0, "miller_additions": 0, "miller_doublings": 0, "root_calls": 0}`; inversion correctness: `{"field_additions": 246772, "field_inversions": 36369, "field_multiplications": 1017795, "field_squares": 2173043, "group_additions": 11800, "jet_divisions": 11308, "jet_multiplications": 30840, "miller_additions": 4626, "miller_doublings": 6939, "root_calls": 257}`.

## Archived F4 holdout

Exact full-fiber reference: split=13846131614406037723355164515988300/83076789977792014721265417766910209 (0.166666666082); 2-smooth=55384526603302044956262373999055392/83076789977792014721265417766910209 (0.666666666082).

| cohort | arm | n | distinct | double | triple | mixed | deg3 | split [95%] | 2-smooth [95%] | rank | support rank | rejected |
|---|---|---:|---:|---:|---:|---:|---:|---|---|---:|---:|---:|
| holdout/r101 | selected | 32 | 7 | 0 | 0 | 14 | 11 | 0.2188 [0.1102,0.3875] | 0.6562 [0.4831,0.7959] | 7 | 7 | 0 |
| holdout/r101 | uniform_full_fiber | 32 | 3 | 0 | 0 | 20 | 9 | 0.0938 [0.0324,0.2422] | 0.7188 [0.5463,0.8444] | 3 | 3 | 0 |
| holdout/r101 | randomized_section | 32 | 4 | 0 | 0 | 19 | 9 | 0.1250 [0.0497,0.2807] | 0.7188 [0.5463,0.8444] | 4 | 4 | 0 |

Decision components for holdout/r101: `{"componentwise_cheaper": false, "frequency_exceeds": false, "independent_rank_advantage": false, "positive": false}`.

| holdout/r102 | selected | 32 | 6 | 0 | 0 | 11 | 15 | 0.1875 [0.0889,0.3531] | 0.5312 [0.3645,0.6913] | 6 | 6 | 0 |
| holdout/r102 | uniform_full_fiber | 32 | 9 | 0 | 0 | 15 | 8 | 0.2812 [0.1556,0.4537] | 0.7500 [0.5789,0.8675] | 9 | 9 | 0 |
| holdout/r102 | randomized_section | 32 | 4 | 0 | 0 | 15 | 13 | 0.1250 [0.0497,0.2807] | 0.5938 [0.4226,0.7448] | 4 | 4 | 0 |

Decision components for holdout/r102: `{"componentwise_cheaper": false, "frequency_exceeds": false, "independent_rank_advantage": false, "positive": false}`.


| cohort | arm | eval mul/attempt | eval square/attempt | eval inv/attempt | Miller double/add per attempt | recovery root calls/attempt | LA outer ops (all fields) |
|---|---|---:|---:|---:|---|---:|---:|
| holdout/r101 | selected | 6270.00 | 13270.00 | 222.00 | 48.00/26.00 | 1.00 | 1113 |
| holdout/r101 | uniform_full_fiber | 2.00 | 1.00 | 0.00 | 0.00/0.00 | 1.00 | 477 |
| holdout/r101 | randomized_section | 2.00 | 1.00 | 0.00 | 0.00/0.00 | 1.00 | 636 |
| holdout/r102 | selected | 6270.00 | 13270.00 | 222.00 | 48.00/26.00 | 1.00 | 954 |
| holdout/r102 | uniform_full_fiber | 2.00 | 1.00 | 0.00 | 0.00/0.00 | 1.00 | 1431 |
| holdout/r102 | randomized_section | 2.00 | 1.00 | 0.00 | 0.00/0.00 | 1.00 | 636 |

Negation closure by cohort: `{"development/r1": false, "development/r2": false, "development/r3": false, "holdout/r101": false, "holdout/r102": false, "replay/r201": false}`; pairs: `{"development/r1": 0, "development/r2": 0, "development/r3": 0, "holdout/r101": 0, "holdout/r102": 0, "replay/r201": 0}`.

Full-panel setup outer operations: `{"field_additions": 531, "field_inversions": 88, "field_multiplications": 1964, "field_squares": 5338, "group_additions": 91, "jet_divisions": 0, "jet_multiplications": 0, "miller_additions": 0, "miller_doublings": 0, "root_calls": 0}`; target fixture construction: `{"field_additions": 106434, "field_inversions": 17739, "field_multiplications": 396241, "field_squares": 1076201, "group_additions": 17996, "jet_divisions": 0, "jet_multiplications": 0, "miller_additions": 0, "miller_doublings": 0, "root_calls": 0}`; inversion correctness: `{"field_additions": 399614, "field_inversions": 58805, "field_multiplications": 1654947, "field_squares": 3515070, "group_additions": 19274, "jet_divisions": 18761, "jet_multiplications": 51143, "miller_additions": 6682, "miller_doublings": 12336, "root_calls": 257}`.

## Exact small controls

| control | arm | attempts | split | 2-smooth | rank | support rank | parity/guard |
|---|---|---:|---:|---:|---:|---:|---|
| order_seven | selected | 6 | 4 | 6 | 3 | 2 | True/True |
| order_seven | uniform | 150 | 48 | 120 | 5 | 6 | True/True |
| order_three_subgroup | selected | 2 | 2 | 2 | 1 | 1 | True/True |
| order_three_subgroup | uniform | 50 | 10 | 36 | 4 | 4 | True/True |

RadicalRootCtx and residual_walk::sqrt_mod internal operations are unpriced; all operation totals are outer-operation lower bounds, never complete totals.
