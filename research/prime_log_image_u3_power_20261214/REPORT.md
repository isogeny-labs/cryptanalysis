# Minimum detectable quadratic-phase correlation of the Gowers-`U^3` panel — power study for #2796

Every number in this report is an unverified assertion tagged `[pcc:unverified]`; no `PCC-*` id is minted (no
coordinate-input evaluator is built here). Study `prime_log_image_u3_power_20261214`, PR isogeny-labs/cryptanalysis#2829,
qualifying isogeny-labs/cryptanalysis#2796 (closes `IDEA-20261109-6a9a3d`). Conductor `T-739`. Protocol frozen
before any measurement (`PROTOCOL.md`, amendments dated there); everything computed after the outcome is labelled
**post-outcome**. Every figure and table is produced by `native/u3-power` from the committed receipts
(`results-summary.json` holds the machine-derived form of every verdict below).

## 1. Decision

**Decision: the closure of `6a9a3d` stands as a statement about its own instrument, with the instrument's reach
measured, and `rho_min` is not a function of `(N, beta)`.**

* `[pcc:unverified]` Under #2796's own rule (`U^3` `z >= +3` against a fresh 25-draw null) the 50 % power
  threshold for #2796's planted quadratic-phase control lies at `Gamma_17 in [0.50, 1.00]` and is reached in 8 of
  15 cells; it is never reached in the other 7 (including every cell at `N = 3407`); 80 % power is reached in 7 of
  15 cells, at `Gamma_17 in [0.50, 0.90]`. The rule's false-positive rate at dial `theta = 0` is 0.83 % (4 of 480),
  not its nominal 0.1 %. **The closure is valid for `rho >= rho_min` in that sense and underpowered below.**
* `[pcc:unverified]` Every real x-interval base of #2796 has `Gamma_17 in [0.026, 0.627]`, below the lower end of its
  cell's 50 % bracket in all 45 cells. By `PROTOCOL.md` P5 the closure is therefore **uninformative** at these
  sizes: the `U^3` rule could not have detected quadratic-phase correlation below `Gamma_17 ~ 0.5-1.0`.
* `[pcc:unverified]` `rho_min(N)` has no measurable rate (brief's P2 answered in the negative). The `U^3` statistic
  at these densities is 58-90 % the additive-energy term `2 E(A) - |A|^2`, and whether the planted control fires
  depends on the Legendre class of its frequency modulo `N` (decisive in 6 of 14 extension cells; e.g. `z = 147.2`
  vs `0.54` at `N = 4194599`), i.e. on incidental additive structure of the instance, not on its phase correlation
  (`Gamma_17 = 1.000` in every class). The brackets in section 5 are properties of single instances.
* `[pcc:unverified]` The retraction condition ("planted controls of the intended kind are not detected at any `N`
  reached") is **not** met: the control is detected at `N >= 262027` in both Legendre classes.
* `[pcc:unverified]` (post-outcome) A frequency-agnostic phase-correlation rule read from the same receipts,
  `Gamma* = max_a |sum_x (1_A - alpha)(x) e(a x^2 / N)| / |A|` at `z >= +3` against its own 200-draw null, fires at
  `theta = 1` in 15 of 15 cells, reaches 50 % power at `Gamma_17 in [0.15, 0.85]`, and places all 63 real ordinary
  bases of #2796 at `|z| <= 2.99`. For pure-square phases the closure is informative at that level.

## 2. Question, inputs, provenance

Question (`LEAD_H_U3POWER`): the minimum detectable quadratic-phase correlation of the `U^3` panel as a function of
`N` and density; why #2796's planted control missed in 8 of 15 cells; whether the null-vs-planted separation grows
with `N`.

* `[pcc:unverified]` Seeds `SEEDS.json`, root `104453410d961e4be71ac74531d69753` (splitmix64, child streams by
  SHA-256), written before any run. Source hashes in `SHA256SUMS`; `stats.rs`, `ec.rs`, `families.rs`, `sha256.rs`
  are byte-identical to #2796's crate, so the main arm measures #2796's own instrument.
* `[pcc:unverified]` Main arm: #2796's 15 ordinary curves `y^2 = x^3 + 3x + b`, group orders `N` = 1291, 1289, 1307,
  2027, 1993, 2087, 3407, 3347, 3347, 4027, 4091, 4079, 8219, 8179, 8161; sweep on `c0` per prime at `beta` = 0.40,
  0.50, 0.60 (`|A|` = #2796's own `xint(beta)` sizes: 16/34/72, 20/44/96, 24/56/128, 26/64/146, 36/90/222); 200-draw
  null pool and 24 replicates per dial point per cell; dial `theta in {0, 2/16, ..., 1}` mixing #2796's
  `PLANTED_quadBohr` with uniform fill (`theta = 1` reproduces it exactly, unit-tested).
* `[pcc:unverified]` Extension arm (amendment 3): six ordinary prime-order curves found by `findcurves`,
  `(p, b, N)` = (2039, 10, 2053), (8191, 2, 8219), (65537, 73, 65983), (262147, 16, 262027), (1048583, 6, 1047667),
  (4194319, 22, 4194599); `beta in {0.30, 0.40, 0.50}`; 40 nulls, 40 replicates per `(family, theta)`; families (a)
  `quadInterval2796` = `{k : 17 k^2 mod N smallest}`, (b) `quadBohrTrue` = `{k : ||(17 k^2 + 5 k)/N|| smallest}`, (c)
  `cubic` = `{k : ||17 k^3 / N|| smallest}`; `>= 95 %` of 40 criterion; 14 cells measured, 4 censored for cost
  (`262027/0.50`, `1047667/0.50`, `4194599/0.40`, `4194599/0.50`, recorded as `not_measured`).
* `[pcc:unverified]` Raw receipts over 64 KiB live in the `isogeny-labs/artifacts` store (study
  `20261214-prime-log-image-u3-power`, pointers in `.artifacts.json`): `power-nulls.csv` (275,137 bytes),
  `power-replicates.csv` (553,410), `ext-freqsweep-nulls.csv` (67,051).

## 3. Checks that gate every number below

| check | result `[pcc:unverified]` |
|---|---|
| Parity gate: recompute every deterministic row of #2796's `cells.csv` (`parity.csv`) | 88 match, 34 seed-dependent (not compared), 0 mismatch; worst relative difference over all compared `U2`, `U3`, `Eadd`, `Ex` values `0.0` (`parity.csv`) |
| `cargo test --release` (23 tests) | all pass: `U^3` sparse = `O(N^4)` brute force at `N = 31`; sparse = #2796's dense FFT at `N = 2027` (rel `1e-9`), `101`, `1291`, `3407` (`1e-8`); Gauss sum `|g_a| = sqrt(N)` to `1e-9` and multiplicativity; `S_a` by phase sum = histogram evaluation; `Gamma*` dilation invariance; dial endpoint = `PLANTED_quadBohr`; bitwise reproducibility of the sparse code across instances |
| Deterministic replay (`replay-check`, the brief's `--replay-check`) | main arm, 12 of 15 cells (`N <= 4027`): `power-summary.csv` 145 lines, `power-replicates.csv` 3,457 lines, `power-nulls.csv` 2,401 lines, `thresholds.csv` 17 lines, logs without timings: **byte for byte identical** to the committed receipts; the three `N = 8219` cells (63 min) are not replayed (amendment 2). Extension arm, 6 cells (`N in {2053, 8219}`): identical within relative `2.4e-14` (the committed files come from a hash-ordered first run; the committed code now sums in sorted order and is bitwise reproducible). Receipt `replay-check.json`. |
| Degeneracy (`diagnose`, `ext-degeneracy.csv`) | the null of `65983/0.30` takes 3 distinct values in 40 draws (`z`-rule uncalibrated there); `262027/0.30`, `1047667/0.30`, `4194599/0.30` take 5 (coarse); all other cells 37-40 distinct values |
| Lean (`lake build`, `tools/lean/proof-gate.sh`, `#print axioms`) | PASS: 46 theorems audited, 0 failing, 0 trusted; axioms only `propext`, `Classical.choice`, `Quot.sound`; 0 `sorry`/`admit`/`axiom` (section 8) |

## 4. Main arm: #2796's own instrument at its own sizes

Figure `power.svg`. Firing rates under #2796's rule (`z_25`), quadratic dial `[pcc:unverified]`:

| curve | `N` | `beta` | `|A|` | rate at `theta=0` | rate at `theta=1` (`z_25`) | (`z_200`) | `U^2` rate at `theta=1` | `Gamma_17` at `theta=1` | 50 % crossing (`theta`) | `Gamma_17` at 50 % | 80 % crossing | `Gamma_17` at 80 % |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| p1279/c0 | 1291 | 0.40 | 16 | 0.000 | 0.667 | 1.000 | 0.542 | 0.9991 | [14/16, 16/16] | [0.852, 0.999] | never | — |
| p1279/c0 | 1291 | 0.50 | 34 | 0.000 | 0.000 | 0.000 | 0.000 | 0.9971 | never | — | never | — |
| p1279/c0 | 1291 | 0.60 | 72 | 0.000 | 1.000 | 1.000 | 0.000 | 0.9906 | [14/16, 16/16] | [0.874, 0.991] | [14/16, 16/16] | [0.874, 0.991] |
| p2017/c0 | 2027 | 0.40 | 20 | 0.000 | 0.000 | 0.000 | 0.000 | 0.9994 | never | — | never | — |
| p2017/c0 | 2027 | 0.50 | 44 | 0.042 | 0.375 | 0.000 | 0.000 | 0.9979 | never | — | never | — |
| p2017/c0 | 2027 | 0.60 | 96 | 0.000 | 1.000 | 1.000 | 0.000 | 0.9936 | [12/16, 14/16] | [0.735, 0.861] | [12/16, 14/16] | [0.735, 0.861] |
| p3329/c0 | 3407 | 0.40 | 24 | 0.000 | 0.000 | 0.000 | 0.000 | 1.0007 | never | — | never | — |
| p3329/c0 | 3407 | 0.50 | 56 | 0.000 | 0.000 | 0.000 | 0.000 | 1.0008 | never | — | never | — |
| p3329/c0 | 3407 | 0.60 | 128 | 0.000 | 0.000 | 0.000 | 0.000 | 0.9995 | never | — | never | — |
| p4099/c0 | 4027 | 0.40 | 26 | 0.000 | 0.000 | 0.000 | 0.000 | 0.9998 | never | — | never | — |
| p4099/c0 | 4027 | 0.50 | 64 | 0.042 | 0.583 | 1.000 | 0.000 | 0.9989 | [10/16, 12/16] | [0.648, 0.760] | [10/16, 12/16] | [0.648, 0.760] |
| p4099/c0 | 4027 | 0.60 | 146 | 0.083 | 1.000 | 1.000 | 0.000 | 0.9966 | [12/16, 14/16] | [0.750, 0.866] | [12/16, 14/16] | [0.750, 0.866] |
| p8191/c0 | 8219 | 0.40 | 36 | 0.000 | 1.000 | 1.000 | 1.000 | 0.9999 | [10/16, 12/16] | [0.675, 0.774] | [12/16, 14/16] | [0.774, 0.897] |
| p8191/c0 | 8219 | 0.50 | 90 | 0.000 | 1.000 | 1.000 | 0.000 | 0.9996 | [12/16, 14/16] | [0.748, 0.866] | [12/16, 14/16] | [0.748, 0.866] |
| p8191/c0 | 8219 | 0.60 | 222 | 0.000 | 1.000 | 1.000 | 0.000 | 0.9979 | [8/16, 10/16] | [0.497, 0.612] | [8/16, 10/16] | [0.497, 0.612] |

* **P1 (false-positive rate).** `[pcc:unverified]` At `theta = 0` the rule fires in 4 of 480 replicates (0.83 %):
  `p2017/c0 beta=0.50` (1/24), `p4099/c0 beta=0.50` (1/24), `p4099/c0 beta=0.60` (2/24). The nominal one-sided
  3-sigma rate is 0.135 %; #2796's single flags are cheaper than a Gaussian reading assumes (a 25-draw sample `sd` is
  itself noisy).
* **P2 (power floor).** `[pcc:unverified]` 50 % power at `Gamma_17` brackets [0.852, 0.999], [0.874, 0.991],
  [0.735, 0.861], [0.648, 0.760], [0.750, 0.866], [0.675, 0.774], [0.748, 0.866], [0.497, 0.612] (8 cells); never in
  7. 80 % power in 7 cells, at [0.874, 0.991], [0.735, 0.861], [0.648, 0.760], [0.750, 0.866], [0.774, 0.897],
  [0.748, 0.866], [0.497, 0.612]. **A plant with `Gamma_17 = 0.998` (#2796's own control at `N = 2027`, `|A| = 44`)
  fires in 0 of 24 replicates against the 200-draw pool:** the phase correlation alone does not make a set `U^3`-visible
  at these sizes. The pure plant (#2796's control, `theta = 1`) fires at rate `>= 0.5` in 8 of 15 cells, which
  reproduces #2796's "7 of 15" single draws within binomial error.
* **P3 (monotonicity).** `[pcc:unverified]` Firing rate non-decreasing in `theta` up to 3 sd in all 20 rows.
* **P4 (specificity).** `[pcc:unverified]` Linear-Bohr plant at `beta = 0.50`, `theta = 1`: `U^3` fires 1.000 and
  `U^2` fires 1.000 in all 5 cells, 50 % crossing already at `theta in [2/16, 6/16]`. Quadratic plant at `theta = 1`:
  `U^3` fires `>= 0.5` in 8 cells, of which `U^2` fires in 2 (`p1279/c0 beta=0.40`: 0.542; `p8191/c0 beta=0.40`:
  1.000). P4 holds in a majority (6 of 8) of the firing cells.
* **P5 (closure placement).** `[pcc:unverified]` Real ordinary x-interval bases: `Gamma_17 in [0.026, 0.627]`
  (45 rows, `locate.csv`); 24 lie in cells that reach 50 % power and are all below the lower end of that cell's
  50 % bracket; 21 lie in cells that never reach 50 % power. No real base is at or above its cell's 50 % threshold:
  the closure is **uninformative in all 45 x-interval cells**. `Gamma*` of the real bases against the 200-draw null
  of the same size: worst `|z| = 2.99` (`p4099/c0 xint0.60`, 2 of 200 null draws exceed), `2.72`
  (`p3329/c2 xint0.50`, 2 of 200); by family `|z| <= 2.99` (x-interval), `1.56` (Kummer), `1.19` (Dickson) over 63
  ordinary rows. #2796's own committed `U^3` `z` of its real bases: `|z| <= 2.36` over the 45 x-interval rows
  (`p4099/c1 xint0.40`), none `>= 3`; **one ordinary Kummer row carries `U3 z = +3.66`** (`p3329/c0 kummer32`,
  `N = 3407`, `|A| = 42`) with `U2 z = Eadd z = +3.71` in #2796's `cells.csv`, i.e. an additive-energy flag on one
  curve; the other two curves of that prime do not fire (`Gamma*` `z` = 0.00, 0.11). It is not a quadratic-phase
  flag (section 6 explains why `U^3` and `U^2` coincide there) and the brief's falsifier (two independent curves)
  is not met; it is recorded in section 11.

## 5. Extension arm: sparse exact `U^3` up to `N ~ 2^22`

Figure `ext-power.svg`. Pure planted `z` (theta = 1, against the cell's 40-draw null) and the `>= 95 %`-of-40
crossing `rho_min` as a bracket on the frozen `theta` grid `[pcc:unverified]`:

| `N` | `beta` | `|A|` | null mean | null cv | distinct levels | `z` (a) | `z` (b) | `z` (c) | `rho_min` (a) | `rho_min` (b) | `rho_min` (c) |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 2053 | 0.30 | 16 | 8.00e-11 | 0.100 | 38 | 0.17 | 0.60 | -0.67 | never | never | never |
| 2053 | 0.40 | 20 | 1.28e-10 | 0.070 | 40 | 2.02 | 0.98 | -1.23 | never | never | never |
| 2053 | 0.50 | 44 | 8.63e-10 | 0.054 | 40 | 1.84 | 1.52 | -1.37 | never | never | never |
| 8219 | 0.30 | 16 | 3.11e-13 | 0.049 | 10 | 1.33 | 7.68 | -0.48 | never | [12/16, 14/16] | never |
| 8219 | 0.40 | 36 | 1.74e-12 | 0.045 | 40 | 9.82 | 10.61 | -1.41 | [12/16, 14/16] | [10/16, 12/16] | never |
| 8219 | 0.50 | 90 | 1.58e-11 | 0.033 | 40 | 3.66 | 15.77 | -0.51 | [12/16, 14/16] | [8/16, 10/16] | never |
| 65983 | 0.30 | 26 | 2.03e-16 | 0.010 | **3** | -0.31 | 4.64 | 4.64 | never | [14/16, 16/16] | [14/16, 16/16] |
| 65983 | 0.40 | 84 | 2.33e-15 | 0.015 | 40 | 1.67 | 2.15 | 5.10 | never | never | [12/16, 14/16] |
| 65983 | 0.50 | 256 | 3.32e-14 | 0.011 | 40 | 1.31 | 4.87 | 3.09 | never | [14/16, 16/16] | [14/16, 16/16] |
| 262027 | 0.30 | 42 | 2.18e-18 | 0.0098 | 5 | 7.62 | 5.10 | 7.94 | [12/16, 14/16] | [14/16, 16/16] | [2/16, 4/16] |
| 262027 | 0.40 | 146 | 2.81e-17 | 0.0076 | 38 | 22.90 | 5.06 | 5.50 | [6/16, 8/16] | [14/16, 16/16] | [10/16, 12/16] |
| 1047667 | 0.30 | 64 | 2.00e-20 | 0.0048 | 5 | 127.86 | 108.12 | 6.91 | [4/16, 6/16] | [2/16, 4/16] | [14/16, 16/16] |
| 1047667 | 0.40 | 256 | 3.38e-19 | 0.0054 | 37 | 103.55 | 116.15 | 0.87 | [2/16, 4/16] | [2/16, 4/16] | never |
| 4194599 | 0.30 | 96 | 1.76e-22 | 0.0022 | 5 | 147.16 | 248.71 | 0.54 | [4/16, 6/16] | [2/16, 4/16] | never |

Censored for cost (`not_measured`, never reported as a pass): `262027/0.50` (`|A| = 512`), `1047667/0.50`
(`1024`), `4194599/0.40` (`444`), `4194599/0.50` (`2048`). Null `sd` in `ext-thresholds.csv`.

* **Brief P1 (the misses are a power property).** `[pcc:unverified]` #2796's control has pure `z < 3` in 7 of the 14
  cells: all of `N = 2053`, `8219/0.30`, and all of `N = 65983`; in those cells the plant's additive energy sits
  inside the null (`z_E2` in `[-0.31, 2.15]`, `ext-freqsweep.csv`) although `Gamma_17 = 1.000`. P1 holds.
* **Brief P2 (`rho_min` decreasing in `N`).** `[pcc:unverified]` Not measurable as a rate. Family (a):
  never, never, never, never, [12/16, 14/16], [12/16, 14/16], never, never, never, [12/16, 14/16], [6/16, 8/16],
  [4/16, 6/16], [2/16, 4/16], [4/16, 6/16] along the measured cells - non-monotone in `N` and `beta`. Section 6
  shows why: the bracket is a property of one instance.
* **Brief P3 (x-interval bases stay `|z| < 3`).** `[pcc:unverified]` At #2796's sizes: worst `|U^3 z| = 2.36` over
  45 x-interval cells (above). At the extension orders (`extreal`, `ext-real-bases.csv`): 14 cells scored on the
  extension curve of each order, `z` in `[-1.90, 1.31]` (worst `1.31` at `1047667/0.40`, `-1.90` at `65983/0.50`),
  `Gamma_17 in [0.040, 0.338]`. P3 holds at every `N` reached; the falsifier (`|z| >= 3` on two independent
  curves) is not triggered on any curve, so no second curve was needed.
* **Cubic control (c).** `[pcc:unverified]` The brief expected it to be `U^3`-large; it fires (`z >= 3`) in 6 of 14
  cells as frozen, and in 0-10 of 10 alternative cubic-residue classes per cell (one class only when `3` does not
  divide `N - 1`: `8219`, `4194599`). A Bohr set of a cubic phase is not reliably `U^3`-visible at these densities.

## 6. Why: at toy density the `U^3` statistic is an additive-energy detector (post-outcome)

The frozen receipts showed the pure-plant `z` of family (a) rising and falling with `N` while `Gamma_17 = 1.000`
everywhere, and two families sharing identical `z` at `65983/0.30`. `posthoc.rs` therefore scores the same cell, the
same null and the same family at other phase coefficients, grouped by dilation class (`ext-freqsweep*.csv`).

* `[pcc:unverified]` **Dilation classes.** Two plants of family (a) with coefficients `c, c'` are dilations of each
  other iff `c'/c` is a square mod `N`, so `U^3` (a dilation invariant) can only depend on the Legendre class of the
  coefficient; numerically the `U^3` values within a class agree to `<= 2.3e-10` relative (10 coefficients, 2 classes
  per cell). Family (c) depends only on the cubic-residue class (3 classes, or 1 when `3 ∤ N - 1`); family (b) has a
  linear term and its 10 plants are genuinely distinct.
* `[pcc:unverified]` **The Legendre class decides detection.** Family (a), `z` of the residue class vs the
  non-residue class (frozen coefficient 17 is a residue at `N` = 2053, 8219, 1047667, 4194599 and a non-residue at
  `65983`, `262027`):

| `N`, `beta` | `Legendre(17/N)` | `z` residue class | `z` non-residue class | fires? | AP core (res / non-res) |
|---|---|---|---|---|---|
| 2053, 0.30 / 0.40 / 0.50 | +1 | 0.17 / 2.02 / 1.84 | 0.17 / -0.51 / -0.17 | no / no | 3, 4, 6 / <= 3 |
| 8219, 0.30 | +1 | 1.33 | 1.33 | no / no | 3 / <= 1 |
| 8219, 0.40 | +1 | 9.82 | 0.15 | **yes / no** | 6 / <= 2 |
| 8219, 0.50 | +1 | 3.66 | -1.24 | **yes / no** | 8 / <= 3 |
| 65983, 0.30 / 0.40 / 0.50 | -1 | 47.49 / 40.85 / 44.14 | -0.31 / 1.67 / 1.31 | **yes / no** (x3) | 5, 9, 16 / <= 7 |
| 262027, 0.30 / 0.40 | -1 | 39.22 / 85.25 | 7.62 / 22.90 | yes / yes | 6, 12 / <= 5 |
| 1047667, 0.30 / 0.40 | +1 | 127.86 / 103.55 | 20.35 / 39.68 | yes / yes | 8, 15 / <= 7 |
| 4194599, 0.30 | +1 | 147.16 | 0.54 | **yes / no** | 8 / <= 3 |

  The class decides in 6 of 14 cells. At `N = 4194599` the frozen control reaches `z = 147.2` only because 17 is a
  quadratic residue there; with a non-residue frequency the same family, same size, same `Gamma_17 = 1.000`, has
  `z = 0.54`.
* `[pcc:unverified]` **Mechanism.** By the Lean-proved expansion (`lean/U3Power.lean`), for `f = 1_A - alpha`
  `N^4 ||f||_{U^3}^8 = sum_h sum_s (P_h + Q_h + K_h)(s)^2`, and the dominant part is `sum_h E(S_h)` with
  `S_h = A cap (A - h)` and `E(S) = sum_s C_S(s)^2` the additive energy, of which `2 E(A) - |A|^2` is the
  `h`-summed trivial contribution. Measured on 560 null sets: that term is 72-87 % of `N^4 ||f||_{U^3}^8` (cell
  means; range 0.715-0.903), and 58-90 % on the frozen plants. The phase content of a Bohr set of density `theta`
  contributes `~ theta^7`-sized terms (heuristic, not proved), invisible against the counting terms at
  `theta < 0.01`. So the statistic fires when the plant carries incidental additive structure: a residue-class
  plant `A_c = t^{-1} A_1` (`t^2 = c`) inherits the arithmetic progression `{j t^{-1} : j^2 <= |A|}` from the
  integer square roots below the cut (column "AP core": length `floor(sqrt(|A|))`, e.g. 16 at `65983/0.50`,
  15 at `1047667/0.40`), a non-residue plant does not; the remaining scatter is the Poisson fluctuation of the
  plant's own additive coincidences. For family (b) the rank correlation of `z_U3` with the plant's additive-energy
  `z_E2` across its 10 plants is 0.96-1.00 in every cell, and `z_U3 = z_E2` to two decimals in 11 of 14 cells.
* `[pcc:unverified]` **Consequence for #2796.** The `U^3` flag at `p3329/c0 kummer32` (`U3 z = U2 z = Eadd z +3.7`
  within 0.05) is the same phenomenon: at these densities `U^3` and `U^2`/additive energy are nearly the same
  statistic, and neither reads a flag as quadratic-phase structure without a phase correlation to point at.

## 7. A better instrument from the same receipts: the `Gamma*` rule (post-outcome)

`Gamma*(A) = max_{a = 1..N-1} |sum_x (1_A - alpha)(x) e(a x^2 / N)| / |A|` is dilation invariant (Lean,
`QuadPhaseDilation.lean`), costs `O(N |A|)`, and is already tabulated for every null draw and replicate of the main
arm. Scoring it at `z >= +3` against the 200-draw null `Gamma*` pool of the same cell `[pcc:unverified]`:

| `N`, `beta` | `Gamma_17` at 50 % (U^3 rule) | `Gamma_17` at 50 % (`Gamma*` rule) | at 80 % (`Gamma*`) |
|---|---|---|---|
| 1291, 0.40 / 0.50 / 0.60 | [0.852, 0.999] / never / [0.874, 0.991] | [0.721, 0.852] / [0.554, 0.630] / [0.218, 0.381] | [0.852, 0.999] / [0.554, 0.630] / [0.381, 0.511] |
| 2027, 0.40 / 0.50 / 0.60 | never / never / [0.735, 0.861] | [0.584, 0.805] / [0.375, 0.533] / [0.245, 0.359] | [0.584, 0.805] / [0.533, 0.651] / [0.359, 0.465] |
| 3407, 0.40 / 0.50 / 0.60 | never / never / never | [0.560, 0.652] / [0.377, 0.491] / [0.268, 0.364] | same / same / same |
| 4027, 0.40 / 0.50 / 0.60 | never / [0.648, 0.760] / [0.750, 0.866] | [0.695, 0.773] / [0.361, 0.522] / [0.248, 0.359] | same / same / same |
| 8219, 0.40 / 0.50 / 0.60 | [0.675, 0.774] / [0.748, 0.866] / [0.497, 0.612] | [0.400, 0.519] / [0.294, 0.389] / [0.146, 0.259] | [0.519, 0.675] / same / same |

* `[pcc:unverified]` 50 % and 80 % crossings in 15 of 15 cells; `Gamma_17` at 50 % in [0.146, 0.852], at 80 % in
  [0.146, 0.999]; the pure plant fires in 15 of 15 cells; `theta = 0` rate 2 of 360 (0.56 %, two cells at 1/24).
* `[pcc:unverified]` Real bases: all 63 ordinary rows at `|z| <= 2.99` (section 4). For pure-square quadratic phases
  (and their dilations) the negative closure is therefore informative down to `Gamma_17 ~ 0.15-0.85`.
* Limit: `Gamma*` does not see a linear term (`e(a x^2 + b x)`); family (b) is built on such a phase, and because the
  sets are negation-closed its correlation with its own phase is halved (`Gamma_{17,5} in [0.30, 0.66]` at
  `theta = 1`, `ext-summary.csv`). The `(a, b)`-search is the next test (section 11).

## 8. Lean (`lean/U3Power.lean`, `lean/QuadPhaseDilation.lean`, core Lean 4 `v4.35.0`, no Mathlib)

* `[pcc:unverified]` `lake build` passes; `tools/lean/proof-gate.sh` PASS: 46 theorems audited, 0 failing, 0 trusted
  (`lean/axiom-audit.txt`); `#print axioms` on the headline theorems gives only `propext`, `Classical.choice`,
  `Quot.sound`; 0 `sorry`, 0 `admit`, 0 user `axiom`.
* Proved: `pointwise_expand` and `corr_expand` (the seven-term expansion of `C_{Delta_h f}(s)` the sparse algorithm
  accumulates, over `Int` with free generators, hence in every commutative ring); `m_eq_ca` (`m_h = C_a(h)`, the
  identity that makes the `h`-aggregate closed-form); `gowers_identity_unnormalised`,
  `cube8_eq_u2sq`, `SZ4_congr` (the brief's identity `N^4 ||f||_{U^3}^8 = sum_h N^3 ||Delta_h f||_{U^2}^4` as the
  un-normalised equality of the cube average and the derivative form over the full index list of `Z/n`, by a
  pointwise identity and a quadruple-sum congruence; the primality of `n` is not needed); in
  `QuadPhaseDilation.lean`, `hist_dilation`/`quad_dilate` (generator independence of `Gamma*`) and the parity of
  the histogram bins of a negation-closed set.
* **Recorded gap:** the normalised statement over `ZMod N` and `R`/`C` and the two Cauchy-Schwarz steps that make
  the cube average a norm (`||f||_{U^2} <= ||f||_{U^3}`, non-degeneracy for prime `N`) are not formalised - core
  Lean 4.35 has neither `ZMod`, `Finset` nor `Real` - and are checked numerically instead (brute force at `N = 31`,
  dense FFT at `N = 2027`). The formalisation is partial by that gap; the written proof of the identity is the
  one-line rearrangement above.

## 9. Costs (single thread, `taskset -c 18`, statistics only; no discrete log is solved, no `C_cold`, no matched-rho
comparison; the gap to Pollard rho is unknown, never zero) `[pcc:unverified]`

| run | wall | notes |
|---|---|---|
| main arm `power` (15 cells, 200 nulls + 24 x 9 replicates x 1-2 dials each) | 7,175 s | per cell 9.3 s (`1291/0.60`) to 2,793 s (`8219/0.50`); FFT butterflies 6.6e9 to 6.4e11 per cell (`power-run.log`) |
| extension arm `extpower` (14 cells) | 4,157 s | per cell 0.3 s to 2,062 s (`1047667/0.40`, `|A| = 256`); 4 cells censored |
| `freqsweep` (post-outcome, 14 cells x 3 families x 10 coefficients + 14 null pools) | 352 s | |
| `extreal` (14 cells) | 10 s | |
| `replay-check` (12 main cells + 6 extension cells) | 687 s + 40.5 s | receipt `replay-check.json` |
| `cargo test --release` | 3 s | `lake build` 4 s |

Sparse `U^3` cost is `O(E2 + |A|^3 + N)` with `E2 = sum_s C_a(s)^2` (`sparse.rs` header); the brief's target
`O(sum_h |A cap (A-h)|^2 + N)` is met except for the `|A|^3` cross term, which is reported, not hidden.

## 10. Limits and claim scope

* Toy sizes only (`N <= 4194599`, `|A| <= 256` in the sparse arm, `<= 222` in the dense arm); public synthetic
  curves; no ECDLP instance is touched. No sub-rho, ECDLP-advance or NIST-size claim is made or implied.
* The extension arm's `z`-rule is uncalibrated where the null is discrete (`65983/0.30`), coarse where it has 5
  levels (`beta = 0.30` at `N >= 262027`); those cells' brackets are reported but not interpreted.
* The frozen extension instances are single draws per cell (sections 5-6); their `rho_min` brackets are not
  transferable to other frequencies, primes or curves.
* `Gamma*` covers pure-square phases up to dilation; quadratic phases with a linear term are not searched.
* The main arm's three `N = 8219` cells were not replayed; the extension arm's committed receipts are reproduced to
  `2.4e-14`, not byte for byte (hash-ordered first run).

## 11. Open leads and next tests

1. `(a, b)` quadratic-phase search on the real bases: for each `a`, the DFT of `f(x) e(a x^2/N)` gives all `b` in
   `O(N log N)`; `O(N^2 log N)` ~ 9e8 operations at `N = 8219`, cheap. Decides whether the `Gamma*` closure extends
   to phases with a linear term.
2. `p3329/c0 kummer32` (`U3 z = +3.66`, `U2 z = Eadd z = +3.71`, one curve): compute its `Gamma*` (`z = 0.61`,
   `locate.csv`, not a quadratic flag) and its additive-energy excess on the two other curves of the prime before
   reading it as anything; by section 6 it is an additive-energy flag, which the Kummer construction may produce
   by design.
3. Run the extension panel with the `Gamma*` rule in place of `U^3` (same nulls, `O(N |A|)` per set) to get a
   `rho_min(N)` that is a function of `(N, beta)` for pure-square phases.
4. If a `U^3`-type instrument is still wanted, use it on denser sets (`beta >= 0.6`) where the counting terms no
   longer dominate, or normalise by the additive energy (report `U^3` conditional on `E(A)`).

## 12. The exact paragraph to add to #2796's report (posted as a comment, that PR not edited)

> **Power of the `U^3` instrument (isogeny-labs/cryptanalysis#2829).** Re-running this report's `PLANTED_quadBohr`
> control as a graded dial (24 replicates per dial point, this report's exact rule `z >= +3` against a fresh 25-draw
> null, same 15 ordinary cells) measures the rule's reach `[pcc:unverified]`: at dial 1 (this report's control,
> `Gamma_17 = 1.000`) it fires in 8 of 15 cells and in none at `N = 2027/44` or `N = 3407`; 50 % power needs
> `Gamma_17 >= 0.50-1.00` (8 of 15 cells, never reached in the other 7) and 80 % needs `Gamma_17 >= 0.50-0.90`
> (7 of 15); its false-positive rate at dial 0 is 0.83 % (4/480), not 0.1 %. Every real x-interval base here has
> `Gamma_17 in [0.03, 0.63]`, below the 50 % floor of its cell, so the negative closure of `IDEA-20261109-6a9a3d`
> is uninformative at these sizes: the `U^3` rule could not have seen quadratic-phase correlation below
> `Gamma_17 ~ 0.5-1.0`. The cause is structural: at `|A|/N < 0.03` the `U^3` statistic is 58-90 % the additive
> energy of the base, and whether a planted control fires depends on the Legendre class of its frequency modulo `N`
> (6 of 14 larger cells; `z = 147` vs `0.5` at `N = 4194599`), not on its phase correlation. A frequency-agnostic
> phase-correlation rule from the same receipts, `Gamma* = max_a |sum_x (1_A - alpha)(x) e(a x^2/N)| / |A|` at
> `z >= +3` against its own null, fires in 15/15 cells, has 50 % power from `Gamma_17 >= 0.15-0.85`, and places
> all 63 ordinary bases of this report at `|z| <= 2.99` (x-interval `<= 2.99`, Kummer `<= 1.56`, Dickson `<= 1.19`);
> for pure-square phases the closure is informative at that level. One ordinary cell of this report,
> `p3329/c0 kummer32` (`N = 3407`, `|A| = 42`), carries `U3 z = +3.66` with `U2 z = Eadd z = +3.71` in `cells.csv`,
> i.e. an additive-energy flag on one curve (`Gamma*` `z = 0.61`; the two other curves of the prime do not fire) -
> not a quadratic-phase flag, and the one lead this study leaves open. Suggested edit: replace "fired in 7 of 15
> cells" by the power statement above and state the `Gamma*` result next to the `U^3` one.

## 13. Files

| path | what |
|---|---|
| `PROTOCOL.md`, `SEEDS.json` | frozen before measurement (amendments dated inside) |
| `SHA256SUMS` | hashes of every source, protocol and receipt file |
| `ref-2796-cells.csv`, `parity.csv` | #2796's committed cells; the parity gate row by row |
| `native/u3-power/` | the crate: copied instrument (`stats.rs`, `ec.rs`, `families.rs`, `sha256.rs`), `phase.rs`, `sparse.rs`, `main.rs`, `posthoc.rs` (post-outcome diagnostics, `replay-check`), `summary.rs` (`results-summary.json`), `figs.rs` |
| `power-summary.csv`, `thresholds.csv`, `power-run.log` | main arm receipts (`power-nulls.csv`, `power-replicates.csv` in the store) |
| `locate.csv` | real bases on the `Gamma` axis |
| `ext-summary.csv`, `ext-thresholds.csv`, `ext-nulls.csv`, `ext-run.log`, `ext-degeneracy.csv` | extension arm receipts |
| `ext-freqsweep.csv`, `ext-freqsweep-summary.csv`, `ext-freqsweep.log` (`ext-freqsweep-nulls.csv` in the store) | post-outcome frequency sweep by dilation class |
| `ext-real-bases.csv`, `ext-real-bases.log` | x-interval bases at the extension orders (brief P3) |
| `replay-check.json` | deterministic replay receipt |
| `results-summary.json` | machine-derived verdicts (`u3-power.results/v2`) |
| `power.svg`, `ext-power.svg` | figures |
| `lean/` | `U3Power.lean`, `QuadPhaseDilation.lean`, `AuditAxioms.lean` (copy of the gate), `axiom-audit.txt` |
