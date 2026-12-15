# PROTOCOL (frozen before any measurement of this branch; amendments are dated and listed at the end)

Frozen: 2026-12-14, before any statistic of this branch was computed. Seeds: `SEEDS.json` (root written first).
All numbers produced under this protocol are `[pcc:unverified]` assertions. No `PCC-*` id is minted: no coordinate-input
evaluator `f(E, G, x(Q), y(Q))` is built here, so by the `AGENTS.md` "Coordinate-Input Gate" this study is entitled to zero
`PCC-*` ids. Toy sizes only: group order `N <= 8219`. This is an instrument-calibration study, not an attack.

## Disclosure (what the author already knew before freezing)
This study is the named "Next discriminating test" of `isogeny-labs/cryptanalysis#2796`
(`research/prime_log_image_u3_ex_20261213/REPORT.md`), and that report is public to the author. Known in advance:

* #2796 decided `negative-for-this-protocol` for ordinary x-interval, Kummer, Dickson and split-graph bases.
* Its `U^3` positive control **partly failed**: `PLANTED_quadBohr` reached `U3 z >= +3` in **7 of 15** ordinary cells, in none
  of the three `p = 1279` cells, and strongest at `p = 8191` (`+4.94, +7.15, +18.05`).
* Its per-cell `U^3` z values for the planted and ordinary families are committed in its `cells.csv`.

Because the direction of the answer at `theta = 1` is therefore already known, the deliverable of this study is **not** "does the
planted control fire" but the *shape and the threshold* of the power curve below `theta = 1`, plus where the real bases sit
relative to it. The `theta = 1` agreement with #2796 is used only as a parity gate on the port (below), never as a result.

## Question
What is the smallest quadratic-phase correlation that the `U^3` instrument of #2796 detects, under #2796's own decision rule,
as a function of group order `N` and factor-base density exponent `beta`; and does #2796's negative closure hold above that
threshold, i.e. are the real factor-base log images' quadratic-phase correlations above or below the detection floor?

## Statistic and decision rule under test (both taken from #2796, unchanged)
For `A subset Z/N \ {0}` negation-closed, `f = 1_A - alpha`, `alpha = |A|/N`:
`U3 = ||f||_{U^3}^8 = N^-1 sum_h ||Delta_h f||_{U^2}^4`, computed by the zero-padded FFT folding of
`native/u3-power/src/stats.rs`, which is `research/prime_log_image_u3_ex_20261213/native/log-image-u3-ex/src/stats.rs`
copied **verbatim** (sha256 `8259e760618c3716e26aa85d642a54c3b7104ef69a5e734142a68c6a822389dd`). `U2` and the energies
`E^+`, `E^x` come from the same file. `ec.rs`, `families.rs` and `sha256.rs` are copied verbatim likewise (hashes in
`SHA256SUMS`). Nothing in the statistic is re-implemented, so the power measured here is the power of #2796's instrument and
not of a look-alike.

**Decision rule (#2796's).** A cell fires iff `U3 z >= +3`, where `z = (obs - mean) / sd` (sample sd, `n-1`) against
`n_null = 25` independent uniformly random negation-closed subsets of `{1..N-1}` of identical size.

## Effect size: the quantity the threshold is reported in
For `a in F_N^*` let `g_a = sum_{x in Z/N} e(a x^2 / N)` (a quadratic Gauss sum, `|g_a| = sqrt(N)`) and

* `S_a(A) = sum_{x in A} e(a x^2 / N) - alpha * g_a = sum_{x in Z/N} f(x) e(a x^2 / N)`,
* `Gamma_a(A) = |S_a(A)| / |A|`  (dimensionless; `Gamma = 1` would put `A` on a single phase level),
* `Gamma_17(A)` at the planted frequency `a = 17`, and `Gamma*(A) = max_{a = 1..N-1} Gamma_a(A)` (the frequency-agnostic
  effect size, what an analyst who does not know the planted frequency would measure),
* chance level for a single fixed `a`: `Gamma_rand = 1 / sqrt(|A|)`, since `E|S_a|^2 = |A|(1 - alpha)` for a uniform set;
  the chance level of `Gamma*` is higher (a maximum over `N-1` frequencies) and is **measured**, never assumed, from the
  same null pool.

`Gamma` is the effect size because it is exactly the correlation that a `U^3` inverse theorem is about, it is computable in
`O(N|A|)`, and it is invariant under the change of generator (Lean, below). Thresholds are reported in `Gamma_17` (the
planted axis) and the real bases are placed by both `Gamma_17` and `Gamma*`.

## The dial: graded quadratic-phase planting
`plant_quad(N, size, theta)`, `theta = theta_num / 16`, `theta_num in {0,2,4,6,8,10,12,14,16}` (frozen in `SEEDS.json`):

1. Let `Q = planted_quad_bohr(N, size)` of the copied `families.rs`: score `k in 1..(N-1)/2` by `17 k^2 mod N` ascending and
   take the `size/2` smallest `k`, in that order.
2. Take the first `n_plant = round(theta * size / 2)` of those `k` (the most strongly phase-aligned ones).
3. Fill the remaining `size/2 - n_plant` pairs with `k` drawn uniformly without replacement from
   `{1..(N-1)/2}` minus the already-chosen `k`, from stream `plant_fill`.
4. Return `{k, N-k}` over the union (negation-closed, exact size `size`).

So `theta = 1` reproduces #2796's `PLANTED_quadBohr` **exactly and deterministically**, and `theta = 0` is a draw from the
null distribution itself. The dial is monotone in construction, which is the hypothesis P3 below tests empirically.

**Linear-phase control dial.** `plant_lin(N, size, theta)` is identical with step 1 replaced by scoring `k` by
`min(17k mod N, N - 17k mod N)` ascending (a linear Bohr set). It is a *specificity* control: a linear plant must move `U2`
as well as `U3`, whereas a quadratic plant must move `U3` with `U2` comparatively flat. It is not part of the threshold.

## Panel
* Group orders: the 15 `N` of #2796's ordinary curves (`SEEDS.json` `instances`). The power sweep needs only `N`, because
  both the plant and the null live in `Z/N`.
* Density exponents `beta in {0.40, 0.50, 0.60}`, `size = floor(p^beta)` rounded down to even, at least 16 - #2796's
  `xint(beta)` sizing rule, so a power cell and the corresponding real-basis cell have identical `|A|`.
* Power cells: to stay inside the single-thread budget the sweep runs on **one curve per prime** (`c0`: `N` = 1291, 2027,
  3407, 4027, 8219) x 3 `beta` = **15 power cells**; the other two curves per prime enter through the real-basis placement
  and the parity gate, which are cheap. This is declared here, before measurement, as a budget limitation, not a result.
* Per power cell: a reference null pool of `n_pool = 200` independent uniformly random negation-closed sets of that size
  (stream `null_pool`), and `R = 24` independent planted replicates at each of the 9 `theta` values (stream `plant_fill`).

## Two z's per replicate (no extra `U^3` cost)
* `z_200`: against the mean and sample sd of the whole 200-draw pool - a low-noise estimate of the instrument's intrinsic power.
* `z_25`: against a fresh random 25-member subset of the same pool (stream `null_subsample`), **reproducing #2796's exact rule
  including the noise of a 25-draw null**. Power is reported under both; `z_25` is the one that qualifies #2796.

## Hypotheses
* **P1 (calibration / false-positive rate).** At `theta = 0` the firing rate equals the false-positive rate of the
  `z >= +3`-against-25-draws rule. It is **measured and reported**, not assumed to be 0.1%: with `n = 25` the sample sd is
  itself noisy and the one-sided rate of a `U^3` statistic is not normal. A rate materially above the pooled estimate from
  the A/A arm would mean #2796's single flags are cheaper than it assumed, and is reported as an instrument finding.
* **P2 (power floor).** For each cell there is a `theta` below which the firing rate is at or below the `theta = 0` rate.
  The reported threshold is the bracketing interval `[theta_lo, theta_hi]` of grid points containing the 50% and 80%
  crossing, converted to `Gamma_17`; no parametric curve is fitted and no crossing is reported inside a bracket.
* **P3 (monotonicity).** The firing rate is monotone non-decreasing in `theta` up to binomial error at `R = 24`
  (`sd <= 0.102`). A violation larger than `3 sd` between adjacent grid points means the dial is not ordered and the cell's
  threshold is void.
* **P4 (specificity).** A quadratic plant at the 80%-power `theta` raises `U3` while `U2` stays below its own `z >= +3`
  rule in a majority of replicates; the linear plant raises both. If a quadratic plant moves `U2` just as much, `U^3` is
  adding nothing over `U^2` here and the "quadratic-phase" reading of any `U^3` flag is withdrawn.
* **P5 (closure placement).** For each real ordinary family of #2796, `Gamma_17` and `Gamma*` of its log image are compared
  with the cell's measured `Gamma` threshold and with the null pool's own `Gamma*` distribution. #2796's closure is
  **informative** for a cell iff the real basis' correlation lies at or above the 80% threshold, and **uninformative**
  (the instrument could not have seen it) iff it lies below the 50% threshold.

## Parity gate on the port (must pass before any power number is interpreted)
The copied modules must reproduce #2796's committed observations exactly:
`parity` recomputes, for all 122 rows of #2796's `cells.csv`, the **observed** `U2`, `U3`, `Eadd`, `Ex` (these need no null and
no seed, so they are deterministic), and requires a relative difference `< 1e-9` on every deterministic family
(`xint*`, `kummer*`, `dickson*`, `PLANTED_quadBohr`, `CM_orbit`). `split_graph12` and `AA_control` are seed-dependent and this
root differs from #2796's, so those rows are reported as `seed-dependent, not compared`, with their count. A parity failure
on any deterministic row makes the whole run **invalid** and it is kept as such.

## Success, stop, falsifier
* **Success:** a measured power surface - firing rate vs `theta` and vs `Gamma_17` for every reached cell - with P1, P3 and
  the parity gate satisfied, and a stated `Gamma` threshold interval per cell, plus the P5 placement of every real family.
* **Falsifier of the study (not of #2796):** the parity gate fails, or P3 fails in a majority of cells. Either voids the
  thresholds and the run is reported invalid.
* **Falsifier of #2796's closure reading:** a real ordinary family whose `Gamma_17` or `Gamma*` is at or above the cell's
  measured 80% threshold while #2796 recorded `|z| < 3` there would mean its closure is self-inconsistent. (Not expected;
  stated so the measurement can produce it.)
* **Stop condition:** 3 h single-thread wall clock total. A cell not reached is written to the receipts as
  `not_measured`, which **blocks** that cell's threshold row; it is never reported as a pass or as zero.
* **Censoring:** every replicate, including non-firing and anomalous ones, is written to the per-cell receipts. Nothing is
  dropped on outcome.

## Cost accounting boundary
Statistics only: no discrete logarithm is solved, so there is **no** `C_cold` and **no** matched-rho comparison. The gap to
Pollard rho is not measured here and is `unknown`, never zero. Reported costs: wall seconds and exact FFT butterfly and
pair-product counts per cell (same counters as #2796), single thread, `taskset -c` on one of CPUs 10..31,36..61, under
`exp compute`. Setup (curve construction, `N`-step log table) is reported separately. No `bench.record/v1` is opened: this is
a statistics experiment, not a performance benchmark, and no benchmark launcher is used.

## Independent checks required before the report
1. Parity gate above (122 rows of #2796's `cells.csv`).
2. Brute-force `U^3` at `N = 31` and `U^2` at `N = 101` - the copied unit tests must still pass in this crate.
3. `Gamma` cross-check: `S_a` by the `O(N)` phase sum against an independent `O(N^2)` histogram evaluation (unit test), and
   the Gauss-sum magnitude `|g_a| = sqrt(N)` to `1e-9` (unit test).
4. `Gamma*` dilation invariance `Gamma*(cA) = Gamma*(A)` (unit test), matching the Lean theorem.
5. A/A arm: the `theta = 0` row is itself the A/A control.
6. Deterministic replay: `replay` re-derives every cell from `SEEDS.json` and compares the receipts byte for byte.

## Lean obligation
The identity this protocol relies on is that `Gamma*` does not depend on the choice of generator `G`, i.e. is invariant under
`A -> cA` for a unit `c`. `lean/QuadPhaseDilation.lean` formalises its combinatorial core over `Z/N`: the quadratic-phase
histogram satisfies `hist(cA, a) = hist(A, a c^2)` pointwise, the same holds for the full group (so the Gauss-sum term moves
with it), and every histogram bin of a negation-closed `A` is even. The passage from the histogram identity to the complex
sum `S_a` needs `Complex` and `Finset` reindexing (Mathlib) and is recorded as an explicit gap, checked numerically by
independent check 4 instead.

## Amendments
All amendments below are dated and were written **before any statistic of this branch was computed** (the only thing run
beforehand was `u3-power calibrate`, which times one `U^3` evaluation per group order on a fixed planted set and produces
no z-score, no firing rate and no `Gamma`).

1. **2026-12-14, pre-outcome - panel of the linear-phase specificity control.** The protocol fixes the quadratic dial's
   panel but left the linear-Bohr control's panel unstated. It is fixed now, before measurement: the linear dial runs at
   `beta = 0.50` only, with the same `theta` grid and the same `R = 24`, on all five sweep orders. Reason: budget. The
   `calibrate` run measures one `U^3` evaluation at 0.023 / 0.036 / 0.161 / 0.203 / 2.568 s for `N` = 1291 / 2027 / 3407 /
   4027 / 8219, so the quadratic sweep alone is about 73 min on one thread and a linear dial at all three densities would
   add about 50% to that. The control is a specificity check (P4), not part of the threshold, so one density carries it.
2. **2026-12-14, pre-outcome - scope of the deterministic replay (independent check 6).** A byte-for-byte replay of the
   whole sweep would double the 73 min run and the `N = 8219` cells alone are 63 min of it. The replay is therefore run
   with `--primes 1279,2017,3329,4099` into a separate output directory and compared byte for byte, covering **12 of the
   15 power cells** (every cell except the three at `N = 8219`), at a cost of about 10 min. The three `N = 8219` cells are
   **not** replayed and the report says so; their determinism rests on the same seeded code path as the replayed cells and
   is asserted, not demonstrated. `parity` and `locate` are deterministic and are compared against #2796's committed
   receipts, which is a stronger check than self-replay.
3. **2026-12-14, pre-outcome - the EXTENSION PANEL (`extpower`), added to close the gap between this protocol and the
   task brief.** When this protocol was frozen it answered a narrower question than `LEAD_H_U3POWER` asks. The brief
   additionally requires (i) an exact **sparse** `U^3` validated against the dense method and brute force, (ii) orders
   from `~2^11` to `~2^22` rather than `N <= 8219`, (iii) densities `beta in {0.3, 0.4, 0.5}`, (iv) a genuine
   quadratic-phase Bohr family with a linear term and a **cubic**-phase positive control, and (v) `rho_min(N)` at a
   `>= 95% of 40 replicates` criterion. The original panel above is **kept and run unchanged** (it is the arm that
   qualifies #2796, because it uses #2796's own dense code on #2796's own group orders). This amendment adds a second,
   clearly separate arm, frozen here before any value of it was computed:

   * **Statistic:** `native/u3-power/src/sparse.rs`, an exact sparse evaluation of the same
     `||f||_{U^3}^8 = N^{-1} sum_h ||Delta_h f||_{U^2}^4`, with the algebraic expansion of `Delta_h f` documented in the
     module header. It is checked equal to the `O(N^4)` brute force at `N = 31` and to #2796's dense FFT code at
     `N = 2027` (the brief's required check) and at `N = 101, 1291, 3407`, to a relative `1e-9`.
     Measured cost `O(E2 + |A|^3 + N)` with `E2 = sum_s C_a(s)^2`; the brief's stated target was
     `O(sum_h |A cap (A-h)|^2 + N)`, and the `|A|^3` cross term is reported, not hidden.
   * **Curves:** six ordinary (`j not in {0,1728}`) prime-order curves `y^2 = x^3 + 3x + b`, found by `findcurves`:
     `(p, b, N)` = (2039, 10, 2053), (8191, 2, 8219), (65537, 73, 65983), (262147, 16, 262027),
     (1048583, 6, 1047667), (4194319, 22, 4194599).
   * **Densities:** `beta in {0.30, 0.40, 0.50}`, `size = floor(p^beta)` rounded down to even, at least 16.
   * **Cost censoring, declared now:** `beta = 0.30` is scored at all six orders, `beta = 0.40` up to `N = 1047667`,
     `beta = 0.50` up to `N = 65983`. Every larger cell is written to `ext-thresholds.csv` with
     `status = censored-cost` and `rho_min = not_measured`, which **blocks** that cell's conclusion and is never
     reported as a pass. The measured single-evaluation costs that set these limits are
     0.024 / 1.572 / 117.1 s at `N = 1048583` for `beta` = 0.30 / 0.40 / 0.50.
   * **Planted families:** (a) `quadInterval2796` = `{k : 17 k^2 mod N smallest}`, #2796's own control;
     (b) `quadBohrTrue` = `{k : ||(17 k^2 + 5 k)/N||_{R/Z} smallest}`, a genuine quadratic phase with a linear term;
     (c) `cubic` = `{k : ||17 k^3 / N||_{R/Z} smallest}`, a cubic-phase control (`U^4` is the norm guaranteed to see
     it, so its `U^3` response is the measurement, not an assumption).
   * **Null:** 40 random negation-closed sets per cell (the brief's number), stream `ext_null`.
   * **Dial and criterion:** the same `theta` grid, 40 replicates per `(family, theta)` (stream `ext_plant`), and
     `rho_min` = the smallest `theta` whose firing rate reaches **0.95** (that is `>= 38/40`), reported as a bracket
     between grid points. The `theta = 1` z-score of each family is recorded per cell to test prediction P1 of the
     brief (that #2796's own control is itself a weak `U^3` set at small `N`).
   * **Effect size:** each family is scored at **its own** phase - `Gamma_17` for (a) and (c), `Gamma_{17,5}`
     (`gamma_quad`) for (b), since a pure-square `Gamma` provably cannot see a linear term.
