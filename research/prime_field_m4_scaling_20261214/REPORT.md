# Scaling of the Algebraic Arity-4 Relation Solver with Factor-Base Size

**Study ID:** `PRIME-FIELD-M4-SCALING-20261214` · **Tracking PR:** `#2900` · **Problem Series:** `ic:prime-split-graph-secant-lane1` · **Benchmark Record:** `20261214T2057Z-prime-m4-scaling-r1` `[pcc:unverified]`

> **Scope:** Measurement only; no solver changed. Public toy prime-field curves ($p \le 16381$), `12` frozen cells with `d = 3..6`, `16` hashed targets per cell, exhaustive `16 x C(2d,4)` signed-tuple ground truth. Every figure is `[pcc:unverified]`. All three solvers matched the exhaustive ground truth on every cell, with `0` F4 matrices, and no cell was excluded `[pcc:unverified]`.

## 1. Question

Stages 4 to 6 cut the arity-4 solver's cost by constant factors. Does its cost per target grow more slowly than the number of signed 4-tuples (`16 x C(2d,4)`), or than a generic pair-table lookup? If the cost per tuple is flat, the algebraic solver costs what enumeration would and has no asymptotic edge at this arity. Costs below are ops per target with one-time table setup excluded (the protocol's cost definition, frozen before the run) `[pcc:unverified]`.

## 2. Results

| Cell | `d` | `p` | Signed tuples | Cubic-quotient solver ops/target (`#2822`) | **Pruned pair-shift ops/target (`#2893`)** | Generic pair-table ops/target (non-IC) | Pruned ops per tuple | Generic ops per tuple | Pruned over generic |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `fresh-p131-d3` | `3` | `131` | `240` | `7,197` | **`6,155`** | `638` | `25.6` | `2.66` | `9.6x` |
| `fresh-p149-d3` | `3` | `149` | `240` | `7,708` | **`6,311`** | `640` | `26.3` | `2.67` | `9.9x` |
| `fresh-p137-d4` | `4` | `137` | `1120` | `64,593` | **`28,336`** | `1,191` | `25.3` | `1.06` | `23.8x` |
| `fresh-p157-d5` | `5` | `157` | `3360` | `397,363` | **`81,667`** | `1,908` | `24.3` | `0.57` | `42.8x` |
| `probe-p1009-d5` | `5` | `1009` | `3360` | `379,375` | **`77,733`** | `1,907` | `23.1` | `0.57` | `40.8x` |
| `probe-p4099-d5` | `5` | `4099` | `3360` | `373,819` | **`75,712`** | `1,903` | `22.5` | `0.57` | `39.8x` |
| `probe-p16381-d5` | `5` | `16381` | `3360` | `376,201` | **`75,632`** | `1,915` | `22.5` | `0.57` | `39.5x` |
| `fresh-p163-d6` | `6` | `163` | `7920` | `1,921,328` | **`185,057`** | `2,788` | `23.4` | `0.35` | `66.4x` |
| `fresh-p173-d6` | `6` | `173` | `7920` | `1,916,891` | **`186,641`** | `2,790` | `23.6` | `0.35` | `66.9x` |
| `probe-p1009-d6` | `6` | `1009` | `7920` | `1,886,287` | **`181,797`** | `2,792` | `23.0` | `0.35` | `65.1x` |
| `probe-p4099-d6` | `6` | `4099` | `7920` | `1,882,442` | **`176,863`** | `2,785` | `22.3` | `0.35` | `63.5x` |
| `probe-p16381-d6` | `6` | `16381` | `7920` | `1,886,858` | **`176,498`** | `2,796` | `22.3` | `0.35` | `63.1x` |

Median ops per target by `d` (cells at the same `d`):

| `d` | Cubic-quotient solver | Pruned pair-shift | Generic pair table |
| ---: | ---: | ---: | ---: |
| `3` | `7,452` | `6,233` | `639` |
| `4` | `64,593` | `28,336` | `1,191` |
| `5` | `377,788` | `76,723` | `1,908` |
| `6` | `1,886,858` | `181,797` | `2,790` |

Log-log slopes of median ops per target against `d` over `d = 3..6`: **pruned pair-shift `4.84`**, generic pair table `2.13`, cubic-quotient solver `7.95`. The slope of pruned ops per signed tuple against `d` is `-0.21` `[pcc:unverified]`.

Relation yield (unique relations per target against `16 x C(2d,4)/r`):

| Cell | Group order `r` | Relations per target | Predicted | Ratio |
| :--- | ---: | ---: | ---: | ---: |
| `fresh-p131-d3` | `139` | `1.19` | `1.73` | `0.69` |
| `fresh-p149-d3` | `167` | `1.06` | `1.44` | `0.74` |
| `fresh-p137-d4` | `139` | `7.75` | `8.06` | `0.96` |
| `fresh-p157-d5` | `149` | `23.75` | `22.55` | `1.05` |
| `probe-p1009-d5` | `997` | `3.38` | `3.37` | `1.00` |
| `probe-p4099-d5` | `4,129` | `1.12` | `0.81` | `1.38` |
| `probe-p16381-d5` | `16,141` | `0.19` | `0.21` | `0.90` |
| `fresh-p163-d6` | `149` | `47.94` | `53.15` | `0.90` |
| `fresh-p173-d6` | `179` | `40.94` | `44.25` | `0.93` |
| `probe-p1009-d6` | `983` | `7.94` | `8.06` | `0.99` |
| `probe-p4099-d6` | `4,091` | `2.44` | `1.94` | `1.26` |
| `probe-p16381-d6` | `16,493` | `0.38` | `0.48` | `0.78` |

## 3. Scoring Against `PREDICTIONS.md`

- **P1 (pruned slope in `[4.0, 5.5]`): confirmed.** `4.84` `[pcc:unverified]`.
- **P2 (generic slope in `[1.8, 2.8]`): confirmed.** `2.13` `[pcc:unverified]`.
- **P3 (pruned ops per tuple in `[15, 40]` for `d >= 4`, slope magnitude below `0.4`): confirmed.** Values `22.3` to `25.3`, slope `-0.21` (a mild downward drift) `[pcc:unverified]`.
- **P4 (pruned over generic at least `60x` at `d=6`): confirmed.** `63.1x` to `66.9x` on all five `d=6` cells, up from `39.5x`-`42.8x` at `d=5` `[pcc:unverified]`.
- **P5 (relations per target within `[0.6, 1.6]` of prediction for `p >= 1009`): confirmed.** Ratios `0.78` to `1.38` on the six cells with `p >= 1009` `[pcc:unverified]`.

No prediction was missed and no kill criterion fired.

## 4. What This Means

The pruned solver spends about `23` field ops per signed tuple at every `d`, so its cost per target is proportional to the number of tuples times a constant. The tuple count `16 x C(2d,4)` itself has a log-log slope of `5.04` over `d = 3..6` (`240` to `7,920`), against the measured `4.84` for the solver. It does not beat enumeration by any factor that grows with `d`. The generic pair table needs only about `d^2` ops per target and its cost per tuple falls from `2.7` to `0.35` over `d = 3..6`, so the gap to the algebraic solver widens (`9.6x` at `d=3`, `66x` at `d=6`). The cubic-quotient solver of PR `#2822` scales like `d^7.9` and is not competitive beyond tiny `d` `[pcc:unverified]`.

Because relations per target are `16 x C(2d,4)/r`, the algebraic cost per relation is about `23 x r` field ops whatever `d` is (`28 x r` on the low-yield `probe-p16381-d6` cell). At `probe-p16381-d6` that is `470,662` ops per relation measured, against `7,456` for the generic table (both from this run's per-target ops and relations per target). Pollard $\rho$ needs about `sqrt(r)` group steps in total. Extrapolation beyond these cells is arithmetic on the fits, not a measurement: a cost per relation that grows linearly in `r` loses to $\rho$ as `r` grows, so on these fits further constant-factor tuning would not change the picture; a method whose cost per tuple falls with `d` is what would, and the generic table has that property without any algebra `[pcc:unverified]`.

This agrees with the knowledge-base finding that generic table decomposition is the obstruction (`LEAD-ICP-generic-table-decomposition`, `source:f79857b34aaea8b63405d16c7cb8b427`, `closed_obstructed` as an index-calculus track) `[pcc:unverified]`.

## 5. Next Step

The relation-solving step in this family is therefore bounded by the number of candidate tuples, not by the algebra. The discriminating question left is whether any construction gives more relations per unit cost than `16 x C(2d,4)/r` tuples per target at fixed `d`, for example a factor base with extra structure (Prym or gluing covers were already closed in PR `#2736` and PR `#2786`), or an arity where the number of tuples grows faster than the per-tuple cost. Checked `benchmarks/progress/PROGRESS.md` for the `ic:prime-split-graph-secant-lane1` series `[pcc:unverified]`.
