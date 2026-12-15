# Prime-field split-graph index calculus: cost per relation is linear in the group order

- **Status:** `open` (measured on toy cells up to `p = 16381`; the scaling argument is derived under a stated cost model; no construction with a lower exponent is known)
- **Kind:** empirical bottleneck; derived obstruction for enumeration-like and generic pair-table decomposition oracles (scoped below)
- **Affected work:**
  - PR `#2736`, `#2755`, `#2822`, `#2890`, `#2893`, `#2898`, `#2900`, `#2904` (this series, `ic:prime-split-graph-secant-lane1`);
  - knowledge-base leads `LEAD-ICE-generic-oracle-arity-cost-floor` (`source:fb25034d0e7afe55e6ab8f7483fea9cb`), `LEAD-ICP-generic-table-decomposition` (`source:f79857b34aaea8b63405d16c7cb8b427`), `LEAD-ICP-coincidence-harvest-structured-base` (`source:b6de75a5ea11b1ade5f9032b2b1dbdb6`);
  - `problems/prime-field-gluing-clifford-residual-obstruction.md` (the Prym and gluing route, closed separately).
- **Next action owner:** unassigned
- **Last updated:** 2026-12-14

## Problem

We cannot yet show a prime-field index-calculus relation step whose complete cost per relation grows more slowly than the group order `r`, because every decomposition oracle built so far either costs about as much as enumerating the candidate tuples or, if it is a generic pair table, only reaches the square-root regime from above. A cost per relation linear in `r` loses to Pollard rho (`about sqrt(r)` group steps) as `r` grows.

Instances and workload: the split-graph factor base of `2d` abscissae (`d = 3..6`), arity `m = 4` with all `16 * C(2d, 4)` signed distinct-abscissa tuples, on public toy prime fields `p <= 16381` (frozen cells of PR `#2822`, seeds sha256 `18f5485c...`). Acceptance criterion for the original goal: an end-to-end cold cost below matched rho's, robust at growing `r`.

## Evidence and uncertainty

- **Observed:** PR `#2900` (record `benchmarks/records/20261214T2057Z-prime-m4-scaling-r1.json`), `12` cells, exhaustive ground truth, all solvers exact `[pcc:unverified]`:
  - the pruned pair-shift solver (PR `#2893`) costs about `23` field ops per signed tuple at every `d = 3..6` (`22` to `26`); its log-log slope in `d` is `4.84` against `5.04` for the tuple count;
  - a generic pair-table reference (non-IC) has slope `2.13`; the pruned solver is `9.6x` the table at `d = 3` and `63x`-`67x` at `d = 6`;
  - the cubic-quotient solver of PR `#2822` has slope `7.95`;
  - unique relations per target match `16 * C(2d, 4) / r` within `0.78x`-`1.38x` for `p >= 1009`, so the cost per relation is about `23 * r` field ops (`471k` at `probe-p16381-d6`, against `7.5k` for the generic table and `8.4k` for the whole matched rho solve).
  - PR `#2898` (record `20261214T2036Z-prime-m4-qq-profile-r1`): the pseudo-gcd is `71%`-`79%` of one `qq` evaluation, and only `1.37%` of gcds are non-trivial at `p = 4099`; every non-trivial gcd was a real relation.
  - PR `#2904` (record `20261214T2156Z-prime-base-relations-r1`): the split-graph base has exactly one structured relation (Abel, from the divisor of `y - h(x)`) and is otherwise random (relation excess `1.008` over `3,882` identity-summing pairs).
  - Constant-factor work did help: PR `#2893` cut relation-solver ops `1.25x`-`4.94x` against PR `#2822` with identical relations and `S`, and tiered DLP field ops `4.12x` (`p = 4099`) and `9.02x` (`p = 16381`), but the tiered arity-4 tier stayed `1.5x`-`1.9x` above the `m <= 3` hybrid and far above rho in field ops.
- **Derived (scope: a decomposition oracle that costs `c` field ops per target, a yield `y = T / r` relations per target with `T = 16 * C(2d, 4)`, and `n` relations needed; walk steps and linear algebra ignored; this is arithmetic on the measured cost model, not a proof about all algorithms):**
  - total cost is at least `n * c / y`, and at least `c / y` even if every base logarithm were known for free, because the target still needs one relation;
  - an enumeration-like oracle has `c = kappa * T` with `kappa` about `23`, so `c / y = kappa * r`;
  - a generic pair table has `c` about `n^(m/2)`; balancing the table build against `n * c / y` gives `n = r^(1/(m-1))` and a total of `r^(m / (2(m-1)))`, which is `r^(2/3)` at `m = 4` and approaches `r^(1/2)` only as `m` grows, as in `LEAD-ICE-generic-oracle-arity-cost-floor`;
  - free relations among base points (Abel from `y = h(x)`, collinear triples) are at most a constant fraction of the `n` needed, so they do not change the exponent.
- **Suspected explanation:** the algebra (Horner quotient, gcd, root extraction) solves the decomposition of a single shifted target in time polynomial in `d`, but the number of shifted targets to examine grows with the number of tuples, so the per-tuple cost cannot fall. Conjecture, not tested beyond `d = 6`.
- **Missing capability:** a decomposition oracle whose cost per target is far below the number of tuples it covers, for example a decision test for `R = sum of m base points` that does not enumerate, which none of the constructions here provide.
- **What this evidence does not establish:** nothing is shown for `d > 6`, `p > 16381`, arities other than `4` at scale, factor bases without the split-graph form (small-`x`, window, label-GAP), or algorithms outside the stated oracle model. Four values of `d` support the fits; no confidence intervals are given. The matched-rho comparison uses one field-op accounting; in group steps the tiered solver reaches `S = 0.70` against matched rho `1.82` on `probe-p16381-d6`, which is not the cost that decides the question here.

## What would unblock it

An oracle for the decomposition of a target over a prime-field factor base whose measured cost per signed tuple falls with `d`, rather than staying flat.

- [ ] On the `12` frozen cells of PR `#2900` (`d = 3..6`, `16` targets each), with exact bijection against exhaustive ground truth and `0` F4 matrices, the log-log slope of ops per signed tuple against `d` is at most `-1.5` (the generic table is about `-2.9`: slope `2.13` in ops per target less `5.04` for the tuple count; the pruned solver is `-0.21`), and its ops per target are below the table's at `d = 6`.
- [ ] A complete charged end-to-end DLP on `probe-p4099-d5` and `probe-p16381-d6` whose field ops are below the matched negation rho's (`2,993` and `8,416`), independently replayed.

Meeting the first condition would show the per-tuple cost is no longer enumeration-like; it is necessary for any exponent below `1` in `r`. Meeting the second would be the original goal at toy scale. Neither shows an asymptotic gain at cryptographic sizes.

## Next discriminating step

- **Action or proof obligation:** extend the fit window of the generic pair-table DLP of PR `#2922` beyond `r = 2^20`, which needs prime-order curves over larger fields (a point-counting routine; `fresh_select_curve` scans all `p` points), and refine `n` between the grid points. This continues the open step of `LEAD-ICE-generic-oracle-arity-cost-floor`.
- **Inputs and controls:** the `12` frozen cells and SEEDS of PR `#2822`; the pruned algebraic arm and matched negation rho as references; the pair table reported as a non-IC generic reference, never ranked as an algebraic solver.
- **Execution limits and stop condition:** toy cells `p <= 16381` only, under a preregistered protocol and `benchrec`; stop when the fitted exponent of total charged cost in `r` has an interval.
- **Outcomes and next actions:** an exponent near `2/3` confirms the cost model and closes the generic-table route as an index-calculus track; an exponent near `1/2` would reopen the question; an inconclusive fit calls for more cells before any claim.
- **Recheck trigger:** a new decomposition oracle with sub-enumeration cost, or measurements at `d > 6` or `p > 16381`.

A planned step is not a completed experiment. Apply the existing execution, review, budget, and archival rules before acting on it.

## Resolution and history

- 2026-12-14: opened after Stages 1-8 of this series. Evidence above is merged in PR `#2900` and `#2904`; the oracle model and its arithmetic are derived here, not proved. Unresolved `[pcc:unverified]`.
- 2026-12-15: the generic pair-table DLP was run end to end (PR `#2922`, record `20261215T0157Z-prime-table-ic-e2e-r1`; six fresh prime-order curves, `p` from `1031` to `1048583`, `8` instances each) `[pcc:unverified]`. It always recovered the scalar and cost `7.3x`-`11.1x` matched rho in charged field ops (the ratio grew `1.5x` and was not monotone). The fitted exponent of total ops in `r` was `0.573` (bootstrap interval `[0.558, 0.588]`, `n` selected on the same data) against `0.525` for rho, below the `0.65`-`0.90` the model predicted, and dense elimination was only `4%`-`9%` of ops against a predicted `25%` or more. The window is too small to confirm or refute the asymptotic `r^(2/3)`-`r^(3/4)`; the sub-range slopes rise (`0.53` lower four cells, `0.62` upper four). The algebraic solvers' cost per relation (about `23 * r`) is unaffected. Next: extend the window as above. Unresolved.
