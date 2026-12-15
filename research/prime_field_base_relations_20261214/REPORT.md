# Relation Excess Among the Split-Graph Base Points

**Study ID:** `PRIME-FIELD-BASE-RELATIONS-20261214` · **Tracking PR:** `#2904` · **Problem Series:** `ic:prime-split-graph-secant-lane1` · **Benchmark Record:** `20261214T2156Z-prime-base-relations-r1` `[pcc:unverified]`

> **Scope:** Diagnostic only; no solver changed. Public toy prime-field curves ($p \le 16381$), the `12` frozen cells and graphs of PR `#2900`. Every figure is `[pcc:unverified]`.

## 1. Question

Stage 7 showed the algebraic arity-4 solver costs about `23` field ops per signed tuple, so its cost per relation is linear in the group order. A way around that needs relations that cost nothing to find. The split-graph base is the intersection of the curve with `y = h(x)`, so the divisor of `y - h(x)` gives one known relation, the sum of all `2d` base points `(x_i, h(x_i))` equals the identity (Abel). Does the base carry any further relation among its own points, beyond random coincidence? This is the relation-excess question of `LEAD-ICP-coincidence-harvest-structured-base` (`source:b6de75a5ea11b1ade5f9032b2b1dbdb6`, `open_next_step`, no valid measurement on record), measured here exhaustively on the actual bases `[pcc:unverified]`.

## 2. Method

For each cell every signed subset of the `2d` base points (`3^(2d)` sign vectors, at most `531,441`) was enumerated and the identity-summing ones counted by size `k`. A random base gives each signed subset probability `1/r`, so the expected count is `2^k C(2d, k) / r`; counts come in negation pairs, so comparisons use pairs `[pcc:unverified]`.

## 3. Results

| Cell | Base points `2d` | Group order `r` | Abel relation holds | Identity-summing pairs, `k < 2d` (observed) | Expected | Size `2d` excluding Abel |
| :--- | ---: | ---: | :--- | ---: | ---: | :--- |
| `fresh-p131-d3` | `6` | `139` | `yes` | `4` | `2.4` | `0` (expected `0.46`) |
| `fresh-p149-d3` | `6` | `167` | `yes` | `2` | `2.0` | `0` (expected `0.38`) |
| `fresh-p137-d4` | `8` | `139` | `yes` | `20` | `22.7` | `0` (expected `1.84`) |
| `fresh-p157-d5` | `10` | `149` | `yes` | `187` | `194.7` | `8` (expected `6.87`) |
| `probe-p1009-d5` | `10` | `997` | `yes` | `27` | `29.1` | `0` (expected `1.03`) |
| `probe-p4099-d5` | `10` | `4129` | `yes` | `8` | `7.0` | `0` (expected `0.25`) |
| `probe-p16381-d5` | `10` | `16141` | `yes` | `1` | `1.8` | `0` (expected `0.06`) |
| `fresh-p163-d6` | `12` | `149` | `yes` | `1772` | `1769.6` | `22` (expected `27.49`) |
| `fresh-p173-d6` | `12` | `179` | `yes` | `1486` | `1473.0` | `20` (expected `22.88`) |
| `probe-p1009-d6` | `12` | `983` | `yes` | `289` | `268.2` | `2` (expected `4.17`) |
| `probe-p4099-d6` | `12` | `4091` | `yes` | `69` | `64.5` | `2` (expected `1.00`) |
| `probe-p16381-d6` | `12` | `16493` | `yes` | `17` | `16.0` | `0` (expected `0.25`) |

Pooled over all cells and all sizes `k < 2d`: **`3,882` observed pairs against `3,851.0` expected, ratio `1.008`** (Poisson error about `1.6%`). For `k` in `{2d-2, 2d-1}` alone: `706` against `707.3`, ratio `0.998`. By size the pooled ratios run `0.65` (`k=3`, `12` against `18.5`), `1.21` (`k=4`), then `0.93` to `1.04` for `k = 5..11`. Sizes `1` and `2` are impossible for distinct abscissae, so they contribute nothing observed (expected `0.4` and `3.3` pairs) `[pcc:unverified]`.

## 4. Scoring Against `PREDICTIONS.md`

- **P1 (Abel relation holds in every cell): confirmed.** `12` of `12` `[pcc:unverified]`.
- **P2 (pooled ratio in `[0.8, 1.25]`): confirmed.** `1.008` `[pcc:unverified]`.
- **P3 (ratio in `[0.5, 2.0]` at `k = 2d-2, 2d-1`): confirmed.** `0.998` `[pcc:unverified]`.

No prediction was missed and no kill criterion fired.

## 5. What This Means

The split-graph base has exactly one structured relation, Abel's, and otherwise behaves like a random base: relation excess `kappa = 1.008` over `3,882` pairs, with nothing at the sizes nearest the Abel relation. The Abel relation is free but worth one relation out of `2d` (`10%` at `d=5`, `8%` at `d=6`), which is a constant saving against a cost per relation that is linear in `r`. So this base offers no structured free relations that change the scaling from Stage 7 `[pcc:unverified]`.

This supplies the first valid kappa reading for a structured base in this family. It covers the split-graph base only; label-GAP, window and log-GAP bases from the same lead were not tested. Tuples with a target are not covered either, since the counts here are relations among the base points alone `[pcc:unverified]`.

## 6. Next Step

The remaining discriminating question for a structure search is a base with more than one divisor relation from low-degree functions, for example a base cut out by functions of different shapes (`y = h(x)` and an independent `y = g(x)` with shared points), where several Abel relations would be forced. Whether such a base can keep enough points over `F_p` is untested here. Checked `benchmarks/progress/PROGRESS.md` for the `ic:prime-split-graph-secant-lane1` series `[pcc:unverified]`.
