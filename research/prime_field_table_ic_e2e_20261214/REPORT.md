# Generic Pair-Table Index Calculus End to End Against Matched Rho

**Study ID:** `PRIME-FIELD-TABLE-IC-E2E-20261214` · **Tracking PR:** `#2922` · **Problem Series:** `ic:prime-split-graph-secant-lane1` · **Benchmark Record:** `20261215T0157Z-prime-table-ic-e2e-r1` `[pcc:unverified]`

> **Scope:** Six fresh prime-order curves over `F_p` with `p` the first prime at or above `2^10, 2^12, ..., 2^20` (`1031` to `1048583`), `8` evaluator-only scalars per cell, each instance solved cold by both arms, single-threaded, exact charged field ops. The table arm is a generic non-IC reference and is not ranked as an algebraic solver. Every figure is `[pcc:unverified]`.

## 1. Question

`problems/prime-field-split-graph-ic-cost-per-relation-linear-in-order.md` derives that a generic arity-4 pair-table oracle reaches a total cost of about `r^(2/3)` with sparse linear algebra or `r^(3/4)` with dense elimination, above rho's `r^(1/2)`. This study runs that algorithm end to end, fully charged, and fits the exponent of total cost in the group order `r` `[pcc:unverified]`.

## 2. Method

Factor base: the `n` smallest-abscissa points. Table: all signed pair sums, built with one Montgomery batch inversion. Per target `R = aG + bQ` (two scalar multiplications), the query shifts `R` by every signed pair sum (one batch inversion for all shifts) and looks up each difference; a hit with disjoint indices is a signed 4-term relation. Relations are reduced with dense elimination over `Z/rZ` until the row for `d` is determined, then `dG = Q` is checked. Each hash lookup is charged one op. `n = ceil(f * r^(1/4))` for `f` in `{1, 2, 4, 8}`; the grid point with the lowest mean total is the cell's best `n` (selected on the same data, which makes the fitted exponent slightly optimistic) `[pcc:unverified]`.

## 3. Results

| Cell | Group order `r` | Matched rho ops | Rho group steps | Best `n` | **Table IC total ops** | Table over rho | Query and lookup share | Elimination share | Targets used |
| :--- | ---: | ---: | ---: | :--- | ---: | ---: | ---: | ---: | ---: |
| `tic-p1031` | `1,061` | `1,887` | `81` | `12` (`f=2`) | **`13,848`** | `7.3x` | `61%` | `9%` | `2.8` |
| `tic-p4099` | `4,073` | `3,140` | `129` | `16` (`f=2`) | **`27,962`** | `8.9x` | `70%` | `7%` | `3.5` |
| `tic-p16411` | `16,339` | `5,258` | `186` | `23` (`f=2`) | **`53,745`** | `10.2x` | `73%` | `6%` | `3.4` |
| `tic-p65537` | `65,497` | `15,775` | `384` | `32` (`f=2`) | **`128,689`** | `8.2x` | `76%` | `5%` | `4.2` |
| `tic-p262147` | `262,723` | `26,843` | `892` | `46` (`f=2`) | **`284,345`** | `10.6x` | `84%` | `4%` | `5.0` |
| `tic-p1048583` | `1,047,499` | `66,744` | `2,020` | `64` (`f=2`) | **`738,186`** | `11.1x` | `88%` | `4%` | `7.0` |

Mean total charged ops over the `n` grid (`f = 1, 2, 4, 8`):

| Cell | `f=1` | `f=2` | `f=4` | `f=8` |
| :--- | ---: | ---: | ---: | ---: |
| `tic-p1031` | `41,036` | `13,848` | `37,479` | `151,290` |
| `tic-p4099` | `63,815` | `27,962` | `68,317` | `274,481` |
| `tic-p16411` | `116,324` | `53,745` | `138,393` | `547,660` |
| `tic-p65537` | `255,745` | `128,689` | `275,353` | `1,089,464` |
| `tic-p262147` | `620,503` | `284,345` | `541,146` | `2,201,523` |
| `tic-p1048583` | `1,530,770` | `738,186` | `1,088,853` | `4,422,074` |

Every instance of every grid point recovered the correct scalar. Log-log slope of total ops against `r` across the six cells: **table IC `0.573`** (bootstrap `95%` interval over instances `[0.558, 0.588]`, same-data selection of `n` not corrected), **matched rho `0.525`**. Over the upper four cells the slopes are `0.624` (table) and `0.588` (rho); over the lower four `0.534` and `0.501` `[pcc:unverified]`.

## 4. Scoring Against `PREDICTIONS.md`

- **P1 (all instances recovered): confirmed.** `48` of `48` instances at every grid point `[pcc:unverified]`.
- **P2 (table exponent in `[0.65, 0.90]`): missed.** `0.573`, below the interval `[pcc:unverified]`.
- **P3 (rho exponent in `[0.45, 0.58]`): confirmed.** `0.525` `[pcc:unverified]`.
- **P4 (table above rho everywhere, gap at least `2.0x` wider at the largest cell): half confirmed.** The table costs more than rho at every cell (`7.3x` to `11.1x`), but the ratio grows only `1.51x` from the smallest to the largest cell and is not monotone (`7.3, 8.9, 10.2, 8.2, 10.6, 11.1`), so the `2.0x` condition is missed `[pcc:unverified]`.
- **P5 (elimination at least `25%` of ops at the two largest cells): missed.** `4%` at both; queries are `84%`-`88%` `[pcc:unverified]`.

No instance recovered a wrong scalar and no cell was excluded; the table solver never beat rho, so the crossover kill criterion did not fire `[pcc:unverified]`.

## 5. What This Means

Over `r = 10^3` to `10^6` the generic table solver costs `7x` to `11x` matched rho in charged field ops, and the gap widens slowly. Its fitted exponent `0.57` is well below the derived `r^(2/3)`-`r^(3/4)`, and the sub-range slopes (`0.53` lower, `0.62` upper) rise toward it. Two things in the data explain the shortfall: the best `n` is always `2 * r^(1/4)` (the grid's second point), where each target supplies about ten relations, so only `3` to `7` targets are needed and the query cost `n^2` per target grows as `r^(1/2)`, and the dense elimination, which the model expected to bind, stays at `4%`-`9%` of ops for `n <= 64`. Neither fact contradicts the asymptotic model, but this window is too small to confirm it `[pcc:unverified]`.

So the evidence is: the model's direction holds (table above rho at every cell, ratio non-decreasing in trend), its predicted exponent and its dense-elimination bottleneck do not show up at these sizes. The result neither supports nor refutes a gain over rho at cryptographic sizes. The algebraic solvers of Stages 4 to 7 remain far above the table, so the algebra is still not the useful part `[pcc:unverified]`.

## 6. Next Step

Extend the fit window. `fresh_select_curve` needs `O(p)` memory and a full point scan, which stopped this study at `2^20`; a point-counting routine for prime-order curves would allow cells to `2^30` and beyond, where the query term `n^2` and the number of targets both grow. Also refine `n` between the grid points (`f` between `1` and `4`), since the optimum sits between grid values. Checked `benchmarks/progress/PROGRESS.md` for the `ic:prime-split-graph-secant-lane1` series `[pcc:unverified]`.
