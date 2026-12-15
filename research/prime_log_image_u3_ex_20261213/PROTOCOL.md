# PROTOCOL (frozen before the measurement run; amendments are dated and listed at the end)

Frozen: 2026-12-13, before any statistic of this branch was computed. Seeds: `SEEDS.json` (root written first).
All numbers produced under this protocol are `[pcc:unverified]` assertions. No `PCC-*` id is minted (no coordinate-input
evaluator is built here). Toy sizes only: group order `N <= ~8200`.

## Disclosure
A throw-away prototype (`prime-field-ic-resumption-20261213/track3_gowers_u3`) was run on one curve per prime before this
protocol was written; its z-scores are known to the author (p=2017 planted U3 z=+3.61, p=3329 Kummer z=+2.79, CM j=0 p=1999 E^x z=+44.43).
This protocol does not treat those as independent samples: the frozen run uses new seeds (`SEEDS.json`), three
curves per prime, and a replication rule fixed below. Where the protocol changes the prototype it says so ("Changes").

## Question
Do the discrete-log images `A = log_G(V)` in `Z/N` (N prime, `|G| = N`) of constructible negation-closed factor bases `V` on
ordinary prime-order curves show (i) quadratic-phase structure (Gowers `U^3`), (ii) linear structure (`U^2`, additive energy
`E^+`), or (iii) multiplicative structure (`E^x`), relative to size-matched random negation-closed subsets of `F_N^*`?
(Closes IDEA-20261109-6a9a3d: "nothing computes U^3 of a factor-base log image".)

## Hypotheses and mechanism
* H0 (closure): for every ordinary family at every prime, every statistic is statistically indistinguishable from the random
  negation-closed null (`|z| < 3`).
* H1 (positive controls fire): (a) a set planted on a quadratic Bohr structure `{k : 17 k^2 mod N` among the smallest `size/2` values over `k <= (N-1)/2}`
  (negation-closed, size `~sqrt(p)` rounded to even, at least 20) raises `U^3`; (b) a CM-orbit-closed base on a `j=0` (resp. `j=1728`)
  curve is a union of cosets of the multiplicative subgroup `mu_6 = <-lambda>` (resp. `mu_4 = <lambda>`) of `F_N^*`, so `E^x`
  and the product-set doubling `kappa^x` move while `E^+` and `U^2` stay flat.
* Mechanism for (b): `[omega](P) = lambda P` with `lambda^2+lambda+1 = 0 (mod N)`; the log of an orbit `{P, omega P, omega^2 P}`
  is `{k, lambda k, lambda^2 k}`. The orbit closure is computed from the curve endomorphism `(x,y) -> (beta x, y)` (resp.
  `(x,y) -> (-x, i y)`) and the logs are read from the complete log table, so the coset structure is verified, not assumed.

## Statistics (exact, one binary)
For `A subset Z/N \ {0}`, `f = 1_A - alpha`, `alpha = |A|/N`:
* `U2 = ||f||_{U^2}^4 = N^-3 sum_s (f*f)(s)^2`  (cyclic convolution on `Z/N`, via zero-padded FFT of length `next_pow2(2N)` and folding).
* `U3 = ||f||_{U^3}^8 = N^-1 sum_h ||Delta_h f||_{U^2}^4`, `Delta_h f(x) = f(x) f(x+h)`; uses `||Delta_h||=||Delta_{-h}||` and two real transforms per complex FFT.
  Cross-check: brute force `O(N^4)` at `N=31` and `U^2` brute force `O(N^3)`, `|diff| < 1e-11` (unit test).
* `E^+(A) = #{a+b=c+d}`, `E^x(A) = #{ab=cd in F_N^*}`, both exact integers, `O(|A|^2)`.
* `|A+A|`, `|A.A|`, `kappa^+ = |A+A| / (|A|(|A|+1)/2)`, `kappa^x` likewise.
* Every statistic is invariant under `A -> cA`, `c in F_N^*` (checked by a unit test), so the choice of generator `G` is irrelevant; `G` is the first point with `y != 0` in increasing `x`.
* z-score against the null of independent random negation-closed subsets of identical size: `z = (obs - mean) / sd` (sample sd, n-1), plus the exceedance count `#{null >= obs}`. A degenerate null (sd = 0) is reported as such, never as `z = 0`.

## Instances
* Ordinary: `y^2 = x^3 + 3x + b`, `p in {1279, 2017, 3329, 4099, 8191}`; the first three `b >= 1` with `N = #E` prime, `N != p`, `j not in {0,1728}`
  are the three independent replicate curves `c0, c1, c2`. (`p = 8191` curves are scored only if the time budget allows all three; otherwise the number actually scored is reported and the replication rule below applies to what was scored.)
* CM j=0: `y^2 = x^3 + b` at `p = 1999` (primary) and `p = 2017` (replicate), smallest `b` with prime `N != p`.
* CM j=1728: `y^2 = x^3 + a x`, `p = 1 mod 4`. Prime total order is impossible ((0,0) is 2-torsion), so the group is the prime-order subgroup of order `N = #E/h`, `h in {2,4}`; points outside it are never in `V`. First prime `p > 1900`, `p = 1 mod 4`, smallest `a` for which this holds.

## Factor-base families (negation-closed; size matched in the null)
1. `xint(beta)`: points `(x, +-y)` for increasing `x` (and, on a CM curve with cofactor, only if in the subgroup), `|V| = p^beta` rounded down to even (at least 16), `beta in {0.40, 0.50, 0.60}`.
2. `kummer(d)`: points with `x in s * mu_d` for the largest `d in {128, 64, 32}` dividing `p-1`, `s in 1..199` chosen to maximise the number of on-curve points; kept if `|V| >= 12`.
3. `dickson(t)`: all `x` with `D_{2^t}(x) = c_top` (iterated `x -> x^2 - 2`) over a value `c_top` having exactly `2^t` preimages, `t = min(v2(p+1), 7)`, requires `v2(p+1) >= 5`; the `c_top` with the most on-curve points; kept if `|V| >= 12`.
4. `split_graph(12)`: monic degree-12 `h` over `F_p` interpolating 12 chosen points `(x_i, y_i)` of the curve, accepted when `h^2 - f` has exactly 12 distinct roots in `F_p` (24 points); at most 4000 candidate draws (stream `factor_base`). If none accepted, the best draw is reported with its true size and marked `partial`.
5. `PLANTED_quadBohr`: see H1(a).
6. `CM_orbit` (CM curves only): fill whole endomorphism orbits (both signs) in increasing `x` until `|V| >= 72`.
7. `AA_control` : an independent random negation-closed set of the size of the `xint(0.50)` base, scored exactly like a family (A/A check on the z-statistic).

## Null
`n_null = 25` per ordinary cell, `40` per CM cell, independent random negation-closed subsets of `{1..N-1}` of identical size, drawn from stream `null_permutations`. It is a permutation (resampling) null: it shows the family is not distinguishable from a uniformly random negation-closed set by these statistics; it is not a proof of randomness.

## Predictions, decision and replication rule
* P1 (positive controls fire): `PLANTED_quadBohr` has `U3 z >= +3` in every ordinary cell; `CM_orbit` has `E^x z >= +10` with `E^+ |z| < 3` and `U2 |z| < 3`. The fraction of cells where each fires is reported; a partial firing is a power statement (the null result only excludes structure at least as strong as the planted one where the planted control fires).
* P2 (ordinary closure): every ordinary family, prime and replicate has `|z| < 3` on `U2, U3, E^+, E^x`.
* Falsifier of P2 and replication rule (fixed now): a cell (family, statistic) with `|z| >= 3` is a *flag*. A flag is replicated on the other two curves of the same prime (already in the panel) and on the other primes with that family. A flagged (family, statistic) is an **open lead** iff it has `|z| >= 3` with the same sign on at least 3 independent curves (distinct `(p, b)`), the flag is not explained by the A/A control or by a size/degeneracy artefact, and it survives a fresh-seed rerun. Flags on fewer than 3 independent curves are reported as unreplicated and the decision stays "negative-for-this-protocol". A family with `z >= 3` in the null-matched but `|B|`-confounded way (e.g. discrete `E^x`) is checked against the kappa statistics.
* Multiplicity note: the panel has several hundred `(cell, statistic)` z-values; with a 25-sample null the expected number of chance `|z| >= 3` is of order one, which is why one flag is not a lead.
* Decision: `negative-for-this-protocol` if P2 holds or all flags are unreplicated and P1 fires; `open lead` per the rule above; `obstructed` if a control cannot be built; `inconclusive` if P1 fails everywhere (no power).

## Independent checks
Brute-force cross-checks (unit tests); dilation invariance test; energy self-consistency (`E^+ >= |A|^4 / N`, `E^x >= |A|^4/(N-1)`); A/A control; planted control; CM positive control; deterministic replay (`replay` re-derives every cell from `SEEDS.json` and must reproduce `results-summary.json` byte for byte).

## Cost accounting boundary
Statistics only: no DLP is solved here, so there is no `C_cold` and no matched-rho comparison. Reported costs: wall seconds per cell (single thread, `taskset -c 18`), and exact operation counts of the statistic code (FFT butterflies for `U2/U3`, pair-products for `E^+, E^x`). Setup (curve search, log-table build by `N` affine additions, each with one `F_p` inversion by Fermat exponentiation) is reported separately. This experiment makes no claim about index-calculus cost; any statement about attacks is out of scope ("gap to rho" is not measured: unknown, not zero).

## Changes from the prototype (all before any frozen outcome)
1. `split_graph`: the prototype drew random `h` and kept the best (a degree-24 polynomial essentially never splits); here `h` is constructed by interpolation through 12 chosen curve points (guaranteeing >= 12 roots) and accepted at exactly 12.
2. `U3`: two real transforms per complex FFT, half the shifts, exact twiddle table (same value as the prototype to rounding; the unit test fixes `1e-11`).
3. Three curves per prime (replication), a fourth prime `p = 4099` and the `j=1728` control with a prime-order subgroup.
4. A/A control and exceedance counts added.

## Amendments
1. 2026-12-14 (before the valid run, after an invalid one): the first full run (commit 98521c3c1) used a wrong root because `root_of` returned the text after the closing quote of the root instead of the root; its outputs are kept in `invalid-run-root-parse-bug/` and are not used for any claim (its seeds are not the frozen ones). The parser now asserts 32 hex digits and a unit test pins the SEEDS.json root. The author saw the invalid run's z-scores in its log; the valid run uses different null and split-graph seeds, so there is no outcome-dependent choice, but the first-run numbers are disclosed here. The valid run is the single frozen run; no rerun is selected on outcome.
2. 2026-12-14 (before the valid run): Kummer families are scored for every `d in {32,64,128}` dividing `p-1` (largest is primary), and the CM curves are also scored on every other applicable family (xint, planted, split_graph, kummer/dickson where applicable), not only the orbit family.
3. Note: `U2 = E^+/N^3 - alpha^4` exactly for fixed `|A|`, so the z-scores of U2 and E^+ coincide; they are one statistic, and the binary checks the identity (max error reported).
