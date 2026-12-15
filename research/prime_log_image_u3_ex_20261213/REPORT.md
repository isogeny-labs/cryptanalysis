# REPORT: Gowers U^3 and multiplicative energy of factor-base log images (Lead C, closes IDEA-20261109-6a9a3d)

Status: complete (negative-for-this-protocol). Every number below is a `[pcc:unverified]` assertion; no `PCC-*` id is minted (no coordinate-input evaluator is built here). Toy sizes only: group order N <= 8219. This is a statistics lead, not an attack; nothing here bears on NIST-size curves or on Pollard rho.

## Question
Do discrete-log images `A = log_G(V)` in `Z/N` of constructible negation-closed factor bases on ordinary prime-order curves show quadratic-phase (`U^3`), linear (`U^2`, `E^+`) or multiplicative (`E^x`) structure beyond size-matched random negation-closed subsets? Frozen protocol: `PROTOCOL.md` (sha256 `de1024fb...bfb1`, after the amendments listed there), seeds `SEEDS.json` (sha256 `c0e1f69e...44bf`, root `b50e440fd4a072efdf16198c3dadab21`).

## Related work (not re-implemented)
Research KB: `LEAD-EXO-quadratic-phase-small-x-leakage` (crypto-autoresearcher, source:95dfbaa9c208f22bccb4efae37e04f9c; the U^3 lead this closes at toy scale), `IDEA-20260905-ab4a6e` (CM-orbit-structured box base, source:aff64d0fbcc6ff5d95ae24929df0b0e9; consistent with the CM positive control here). Sibling PR `isogeny-labs/crypto#8125` (Riemann-Roch rational-graph bases) is adjacent and not duplicated.

## Inputs
* Ordinary curves `y^2 = x^3 + 3x + b`, three independent prime-order curves per prime (`b`, N): p=1279: (8,1291) (15,1289) (18,1307); p=2017: (2,2027) (18,1993) (44,2087); p=3329: (17,3407) (28,3347) (33,3347); p=4099: (11,4027) (33,4091) (41,4079); p=8191: (2,8219) (5,8179) (13,8161). All 15 were scored.
* CM j=0: `y^2 = x^3 + 3` at p=1999 (N=2089). No prime-order j=0 curve exists at p=2017 (all `b` in 1..p-1 scanned), so the planned second j=0 replicate does not exist: infeasible as specified, not substituted.
* CM j=1728: prime total order is impossible ((0,0) has order 2); used `y^2 = x^3 + 3x` at p=1901, total order 1954 = 2 x 977, prime-order subgroup N=977.
* Null: 25 random negation-closed subsets per ordinary cell, 40 per CM cell, seeds derived from the root by SHA-256 (`SEEDS.json`). Permutation null, not a proof of randomness.
* Source/data hashes: artefact hashes in `SHA256SUMS`.

## Results (single frozen run, commit e725fd902; invalid first run excluded, see Errors)
Machine-derived verdicts are in `results-summary.json` (`P1`, `P2`, `AA`).

Per family over the 15 ordinary curves (kummer/dickson only where `p-1` / `p+1` allow), z-scores vs null; `U2` and `E^+` have identical z because `U2^4 = E^+/N^3 - alpha^4` exactly (checked: max error `5.6e-19`):

| family | cells | stat | min z | mean z | max z |
|---|---|---|---|---|---|
| xint0.40 | 15 | U3 / Ex | -1.30 / -1.27 | +0.16 / -0.19 | +2.36 / +1.57 |
| xint0.50 | 15 | U3 / Ex | -1.17 / -2.07 | +0.21 / -0.07 | +2.09 / **+3.00** |
| xint0.60 | 15 | U3 / Ex | -1.89 / -1.57 | -0.14 / -0.02 | +1.37 / +2.27 |
| kummer32 (p=2017, 3329) | 6 | U3 / Ex | -1.35 / -1.31 | +0.67 / +0.62 | **+3.66** / +1.74 |
| kummer64, kummer128 (p=3329) | 3 + 3 | U3 / Ex | -0.87 .. +1.24 | +1.17, +1.60 / -0.32, +0.40 | +2.54, +2.10 / +1.80, +1.16 |
| dickson7 (p=1279, 8191) | 6 | U3 / Ex | -1.73 / -1.23 | +0.31 / -0.18 | +2.65 / +1.89 |
| split_graph12 | 15 | U3 / Ex | -1.48 / -1.54 | -0.17 / +0.18 | +1.44 / +1.93 |
| AA_control (random set) | 15 | U3 / Ex | -1.74 / -2.12 | +0.07 / +0.18 | +1.13 / +1.62 |
| PLANTED_quadBohr | 15 | U3 / Ex | -1.57 / +1.00 | +3.24 / +16.7 | +18.05 / +65.8 |

* **P2 (ordinary closure).** 312 ordinary (cell, statistic) z-values (U2 and E^+ are the same statistic, so about 234 distinct); 4 have `|z| >= 3`, from two events: (i) `kummer32` at p=3329/c0, `U2=E^+` z=+3.71, `U3` z=+3.66 (exceedance 0/25; the other two p=3329 curves give +1.53, +0.56, and kummer64/128 on the same curve +2.37/-0.09 ...), and (ii) `xint0.50` `E^x` at p=8191/c1, z=+3.00. Neither replicates on 3 independent curves (kummer32: 1 of 6 curves flagged; xint0.50 Ex: 1 of 15), so no open lead (`open_leads_ge_3_curves_same_sign` is empty). The expected number of chance `|z| >= 3` events at this panel size is of order 1-2. The earlier prototype's borderline `p=3329` Kummer `z=+2.79` is therefore not confirmed as structure: on three new curves the kummer32 U-statistic z values are +3.66, +1.55, +0.56.
* **A/A control.** 0 of 17 independent random sets reach `|z| >= 3` on any statistic.
* **P1 (positive controls).**
  * `PLANTED_quadBohr` raises `U^3` to `z >= +3` in only **7 of 15** ordinary cells (none of the three p=1279 cells; strongest at p=8191: +4.94, +7.15, +18.05). It raises `E^x` to `z >= +3` in 14 of 15 (the planted set `{k : 17k^2 mod N small}` is also multiplicatively structured, because it is a union of square-class pieces). So P1 for U^3 is **partly failed**: at the sizes with `|B| ~ sqrt(p)` and N <= 4100 the U^3 detector has limited power, and the closure result there excludes only structure at least as strong as the planted one in cells where it fired (p=8191 all three; p=3329 two of three; p=2017 one borderline; p=4099 one).
  * `CM_orbit` fires on `E^x` exactly as predicted: j=0 p=1999, |B|=72: `E^x` z=+52.5, product set 432 (a generic 72-set has up to 2628 products; the null product-set size is not recorded), `U2=E^+` z=-0.52, `U3` z=-0.61. j=1728 p=1901 (subgroup N=977): `E^x` z=+21.0, `U2=E^+` z=+0.59, `U3` z=+0.43. On the same j=0 curve the x-interval bases give `E^x` z in [-1.35, +0.23]. Both CM cells pass (`E^x >= +10` with `E^+, U2` flat). The orbit closure is checked in the unit tests (`lambda^2+lambda+1 = 0 mod N`, base closed under `lambda`).
* **Decision: negative-for-this-protocol** for ordinary x-interval, Kummer, Dickson and split-graph bases; with the explicit power caveat on `U^3`. `E^x` is validated as a detector of CM orbit bases (positive control) and sees nothing in the ordinary bases.

## Independent checks
* FFT `U^3` vs brute-force `O(N^4)` at N=31, `U^2` vs `O(N^3)`, `|diff| < 1e-11` (unit test); dilation invariance `A -> cA` (unit test); energy bounds; full-scale identity `U2 = E^+/N^3 - alpha^4` max error 5.6e-19 over all 122 scored sets.
* Planted control (strong planted set fires, unit test) and CM controls (unit tests + panel).
* A/A control (17 cells, 0 flags). Deterministic replay: `replay.log` (the `replay` subcommand recomputes every cell from `SEEDS.json` and compares `results-summary.json`, `cells.csv`, `nulls.csv` byte for byte).
* Lean (`lean/LogImageEnergy.lean`, core Lean v4.35.0, no Mathlib): `E^x(A) = sum_{r<N} r_A(r)^2` (`Ex_eq_sum_rep_sq`), the `r=0` term vanishes for unit products (`rep_zero_of_units`), and the product set of a union of cosets of an order-3 subgroup is invariant (`prod_orbit_invariant`). 19 declarations audited with the repo's `tools/lean/AuditAxioms.lean`, 0 failing, axioms only `propext`/`Quot.sound` (`lean/axiom-audit.txt`), 0 `sorry`. Recorded gap: the cardinality consequence (`3 | |A.A \ {0}|`) and `r_A(lambda r) = r_A(r)` need Finset bijections (Mathlib); they are measured, not proved.

## Costs
Statistics only, so no `C_cold` and no comparison with matched rho (not measured; unknown, not zero). Single thread, `taskset -c 18`, `exp compute`: total wall 2462 s, `5.14e11` FFT butterflies and `4.07e7` pair products over the whole panel (`timings.csv`, per cell). Setup (curve search, log-table build) is under 0.5 s per curve except j=1728 p=1901 (0.5 s).

## Visual
![z-score heatmap](z-heatmap.svg)

(`typst` is not installed on this host, so no PDF; the SVG is generated by the Rust binary.)

## Claim limits
Permutation null, N <= 8219, factor-base sizes 14-154, 25 null draws per ordinary cell (z-score sd noise ~14%), 3 curves per prime; multiplicity not corrected (a single flag is not evidence). The null does not prove randomness; it shows these constructions are indistinguishable from random negation-closed sets by U2/U3/E^+/E^x at these sizes. U^3 power is limited (P1 partly failed). Nothing here is an attack or a cost claim.

## Errors and deviations
* The first full run (commit 98521c3c1) used a wrong root because of a parser bug (returned `",\n "` instead of the root); discarded, kept in `invalid-run-root-parse-bug/`; parser fixed and pinned by a test; the author had seen its log z-values before the valid run (PROTOCOL.md amendment 1). The valid run is the only frozen run; it was not selected on outcome.
* Second j=0 CM replicate (p=2017) infeasible (no prime-order curve). j=1728 prime order impossible, subgroup used. `split_graph12` on j=1728 returned a partial base (14 points, `note` column).
* Benchmark records: this is a statistics experiment, not a performance benchmark; no benchmark launcher was used, so no `bench.record/v1` was opened. Timing is reported only as cost of the statistic.

## Next discriminating test (if pursued)
A power study: plant quadratic-phase structure at graded strength in `|B| ~ p^0.5` and find the smallest planted strength at which `U^3` fires at N <= 8200; only then would larger N (FFT is `O(N^2 log N)`) change the closure. Not done here.

## Reproduce
`cd native/log-image-u3-ex && cargo test --release && cargo build --release && taskset -c 18 ./target/release/log-image-u3-ex run --research-dir ../.. --out ../.. && ... replay ...` (about 41 min on one thread).

## Raw bytes
`nulls.csv` (raw null draws, 274 KB; valid run) and `invalid-run-root-parse-bug/nulls.csv` are over the data-file threshold and live in the lab artifact store (isogeny-labs/artifacts, study `20261214-prime-log-image-u3-ex`); the sha256 pointers are in the `.artifacts.json` files. Hydrate: `ARTIFACTS_REMOTE=file://<clone>/store python3 tools/artifacts/artifacts.py pull research/prime_log_image_u3_ex_20261213`. `replay` needs the hydrated `nulls.csv` to compare against.
