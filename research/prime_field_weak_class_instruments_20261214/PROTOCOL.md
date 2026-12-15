# PROTOCOL — weak-class instrument calibration at 16–18 bits

Study ID: `PRIME-FIELD-WEAK-CLASS-INSTRUMENTS-20261214`
Frozen: 2026-12-14, **before any measurement**. Branch `research/prime-weak-class-instruments-20261214`, PR #2883.
Lead: `crypto-autoresearcher:knowledge/leads/ecdlp/exotic/LEAD-EXO-weak-class-instrument-calibration.yaml`
(research-kb `source:cd7d59f24a01b474392467035036f2a1`), whose `next_action` records
"Remaining, optional: a larger-p calibration with a non-saturated QTT size, and natural weak
classes for the sumset yield at more curves per class." This protocol runs that remaining step.

Amendments to this file after the first measurement are forbidden; a dated `AMENDMENT-<date>.md`
beside it is the only permitted change, and only before outcomes exist for the amended cell.

## 1. Hypothesis

**H1 (the lead's hope).** Some coordinate statistic computed from at most `T` sampled points of a
prime-field curve separates a class whose ECDLP is known to be easy (anomalous `#E = p`;
embedding degree 1, `#E = p-1`; supersingular `#E = p+1`, embedding degree 2) from ordinary
reference curves, with a Holm-corrected two-sample p-value below 0.01 at 16–18 bits.

**H0 (the prior).** No such statistic separates them. The x-coordinate set of `E(F_p)` obeys the
Weil bound uniformly in the trace, so first- and second-order character and interval statistics of
sampled abscissae carry no trace information beyond `O(T^{-1/2})` noise, and the detectable effect
is governed by `T` alone, not by `p` and not by the class.

**What would change the conclusion.** A single corrected detection in class A, K1 or S with a clean
A/A control in the same cell and a passing positive control refutes H0 and opens the lead. A clean
A/A control plus a passing positive control with no natural-class detection confirms H0 *for these
instruments at these sizes* and converts the lead's qualitative "blind" verdict into a quantitative
sensitivity bound `delta_min(T, p)`.

## 2. Mechanism

For a curve `E_{a,b}/F_p : y^2 = x^3 + a x + b` with a cyclic subgroup `<G>` of prime order `r`,
draw `T` scalars `k_1..k_T` from a frozen stream and form `P_i = [k_i] G`. Every instrument is a
function of `(p, x(P_1), y(P_1), ..., x(P_T), y(P_T))` only; no instrument receives `k_i`, `r`, the
trace `t`, the class label, `a`, or `b`. Three instruments, all `O(T)`:

- **I1 `u_max` — shifted Legendre maximum.** `u = max_{c in C} |sum_i chi_p(x_i + c)| / sqrt(T)`
  over a frozen set `C` of 16 shifts (`c_1 = 0`, the other 15 drawn from the `instrument` stream).
  Terms with `x_i + c == 0 (mod p)` are skipped and the divisor is the number of non-skipped terms.
  This is the lead's instrument (ii), the character-sum maximum against a negation-symmetric null;
  `x(-P) = x(P)` makes the abscissa sample negation-symmetric by construction.
- **I2 `z_chi2` — abscissa interval uniformity.** 32 equal half-open buckets of `[0, p)`,
  `chi2 = sum_k (O_k - T/32)^2 / (T/32)`, reported standardized as `z = (chi2 - 31) / sqrt(62)`.
  This is the additive/ordering counterpart of I1 and the non-saturated replacement for the
  rank-saturated digit-QTT instrument (i) named in the lead.
- **I3 `d_auto` — pair-difference Legendre autocorrelation.** With `M = floor(T/2)` disjoint
  consecutive pairs, `d = |sum_{i<M} chi_p(x_{2i+1} - x_{2i})| / sqrt(M)`; terms with
  `x_{2i+1} == x_{2i}` are skipped and the divisor is the non-skipped count. Second order: it
  probes multiplicative structure of abscissa *differences*, the quantity a two-summand
  (`m = 2`) x-keyed decomposition consumes, and so stands in for the lead's instrument (iv).

## 3. Instances

Public synthetic toy parameters only. Nothing here is a production key or a third-party target.

**Primes.** For each bit size `b in {16, 17, 18}` (meaning `p in [2^(b-1), 2^b)`), 8 primes:
`p_{b,j} = nextprime(2^(b-1) + (H("prime|b=<b>|j=<j>") mod 2^(b-1)))`, `H` the `curve` child
stream (§6), `j = 0..7`, rejecting a repeat. 24 primes total. The realized list is written to
`SEEDS.json` by `weakclass freeze-primes` and committed before any curve is searched.

**Classes.** 6 classes, each 25 curves per prime, so 200 curves per class per bit size and
**3600 curves** in total. With `N = p + 1 - t`:

| id | definition | ECDLP status |
| --- | --- | --- |
| `A` | `t = 1`, `N = p` | **easy**: Smart/Satoh–Araki/Semaev anomalous attack, polynomial time |
| `K1` | `t = 2`, `N = p - 1` | **easy**: embedding degree 1, Frey–Rück/MOV into `F_p^*`, subexponential |
| `S` | `t = 0`, `N = p + 1`, supersingular | **easy**: embedding degree 2, MOV into `F_{p^2}`, subexponential |
| `B` | `3 <= |t| <= ceil(p^(1/4))`, ordinary | small trace; **no known weakness** |
| `O` | `|t| > ceil(p^(1/4))`, ordinary | reference |
| `O2` | same definition as `O`, disjoint draw | A/A control and planted-signal carrier |

Classes `S` (and `K1`, `A`) are the intended weak/CM controls of this protocol; the repository's
default "ordinary non-special `j != 0, 1728`" rule is therefore relaxed only in so far as the
supersingular class is deliberately included. **`j = 0` and `j = 1728` are excluded from every
class**, so the twist count is always exactly 2 and the canonical-model rule below is uniform.

**Curve selection and canonical model.** For each prime, scan `j` values drawn from the `curve`
stream, skipping `j in {0, 1728}` and repeats. For each `j` build
`a_j = 3 j (1728 - j) mod p`, `b_j = 2 j (1728 - j)^2 mod p`, which has `j`-invariant `j`; compute
`|t|` once by order finding (§4). The two quadratic twists of `j` have traces `+|t|` and `-|t|`;
the **measured model** is the one of `E_{a_j,b_j}` and `E_{a_j d^2, b_j d^3}` (`d` the least
quadratic non-residue mod `p`) whose trace is the class's required sign, `t = +|t|` for `B`, `O`,
`O2`, `t = 0` for `S`. Assignment: `|t| = 0 -> S`; `|t| = 1 -> A`; `|t| = 2 -> K1`;
`3 <= |t| <= ceil(p^(1/4)) -> B`; otherwise alternate by scan parity between `O` and `O2`.
The first 25 accepted per class per prime are used, in scan order. The scan length per prime is
recorded. A class short of 25 at a prime is a **censored cell**, recorded with its realized count,
never silently topped up from another prime.

**Subgroup.** `r` = largest prime factor of `N` (trial division; `N < 2^18`). A curve is accepted
only if `r >= 2^ceil(b/2)`; rejects are counted per class. `G = [N/r] P` for seeded random `P`,
redrawn while `G = O`. `r`, the cofactor `N/r`, `G` and `(a, b, j, t)` are frozen in
`INSTANCES.json` by `weakclass freeze-curves`, committed before any instrument is evaluated.

## 4. Arithmetic and order finding

Affine Weierstrass over `F_p`, `p < 2^18`, `u64` arithmetic, zero external dependencies.
`#E(F_p)` is found by baby-step/giant-step over the Hasse interval `[p + 1 - 2 sqrt p,
p + 1 + 2 sqrt p]` on a seeded point, disambiguated with further points until a unique `N` in the
interval annihilates all sampled points and `N` is confirmed by `[N]P = O` on three fresh points.
`|t| = |p + 1 - N|`. Supersingularity is `t = 0`. Every field operation is counted: additions,
multiplications and inversions are tallied separately by a counting field wrapper.

## 5. Reference arms (same unit, same process, same binary)

1. **Matched same-target negation-map Pollard rho.** One target per (class, bit size) — 18 solves.
   Same curve, same `G`, target `Q = [d]G` for a frozen `d` held in evaluator custody and released
   only in the receipt after the solve; `r`-adic walk with the negation map (`|y|` class
   representative) and 2-cycle fruitless-cycle escape; stops when the scalar is recovered and
   `[x]G = Q` is verified. Group operations, field muls and field inversions are reported in the
   same counters as the instruments. This is the cost the instruments are charged against: an
   instrument is only interesting if it costs materially less than simply solving the DLP.
2. **Strongest existing native baseline for this question.** `crypto-autoresearcher` reports
   `weakclass-20261104`, `weakclass-i1-20261104`, `paired-anomaly-20261104` and
   `anomalous-qtt-20261104` (36 curves per class, `p <= 2^14`, minimum detectable shift about
   `0.13` in `u` at 50% power). This study must strictly dominate that sensitivity or say it does not.

## 6. Seeds

`SEEDS.json`, schema `experiment-seeds/v1`. PRNG `splitmix64` v1. Root is the SHA-256 of the
committed pre-image string recorded in `SEEDS.json`; every child stream is
`SHA256("<stream-name>" || root)` and every draw inside a stream is
`SHA256("<stream-name>" || root || "|" || <label>)` reduced to the needed range by rejection, so a
draw depends on its logical label and never on worker identity, scheduling order or wall clock.
Streams: `curve`, `factor_base`, `targets`, `plant`, `instrument`, `rho`, `null_permutations`.
Held-out material (the rho challenge scalars `d`) is derived **only after** the freeze commits.

## 7. Statistics

For each `(b, class in {A, K1, S, B, O2}, T in {64, 256, 1024, 4096}, instrument in {I1, I2, I3})`:
a two-sample **permutation test** against class `O` of the same `(b, T, instrument)`, statistic
= difference of class means, 10,000 permutations from the `null_permutations` stream, two-sided
p-value `(1 + #{|stat*| >= |stat|}) / (1 + 10000)`. `T` values are **nested prefixes** of one
4096-point sample per curve, so the four `T` rows of a curve are the same experiment truncated, not
four experiments.

- **Multiplicity.** Holm–Bonferroni over the 60 tests of one bit size (5 classes x 4 `T` x 3
  instruments). Raw and corrected p-values are both reported.
- **A/A control.** `O2` vs `O` with no planted signal is a null cell: it must come out
  non-significant. A significant A/A cell invalidates every detection in that `(b, T, instrument)`.
- **Per-curve detection rate.** For I1, the `O` class of the same `(b, T)` supplies an empirical
  99th percentile `q99`; the detection rate of a class is the fraction of its curves with
  `u > q99`. Null expectation 0.01.

**Positive control and the power curve.** On the `O2` curves, points are re-drawn with a
`delta`-tilt from the `plant` stream: a candidate point is accepted with probability
`(1 + delta * chi_p(x)) / 2`, so an abscissa with `chi_p(x) = +1` is accepted with probability
`(1 + delta)/2` and one with `chi_p(x) = -1` with probability `(1 - delta)/2`, until `T` points are
accepted. For a balanced population this plants a Legendre mean of exactly `delta`
(Lean, §9). `delta in {0.00, 0.02, 0.05, 0.10, 0.20, 0.40}`; `delta = 0` *is* the A/A control.
`delta_min(T, b)` is the smallest swept `delta` whose per-curve detection rate reaches 0.8, with
the bracketing `delta` values reported; no interpolation is claimed between swept points.

## 8. Cost accounting boundary

`C_cold = C_base + C_setup + N_attempts*(C_locate + C_miss + C_witness) + C_rank + C_LA + C_descent
+ C_recovery + C_check`. This study has no relation collection, no linear algebra and no descent, so
`C_rank = C_LA = C_descent = 0` **by construction, not by omission**, and is reported as such.
`C_base` = prime selection; `C_setup` = curve search (including every rejected candidate and every
order-finding attempt), factoring `N`, and generator search; `N_attempts*(C_locate + C_miss)` = the
`T` scalar multiplications plus, for the planted arm, every rejected candidate point; `C_witness` =
instrument evaluation; `C_recovery + C_check` = the rho reference's recovery and its `[x]G = Q`
verification. Group operations, field multiplications and field inversions are reported separately
for every line. A counter that is not implemented makes its total **unknown**, never zero.

## 9. Lean obligation

The tilt identity of §7 is a mathematical claim and is formalized in
`lean/WeakClassTilt.lean` (toolchain `leanprover/lean4:v4.35.0`, zero dependencies, `0 sorry`,
`#print axioms` receipt): for a `+-1` population with counts `(n_plus, n_minus)` and tilt
`delta = dn/dd`, the accepted sample's Legendre mean is `(d*dd + m*dn) / (m*dd + d*dn)` with
`m = n_plus + n_minus`, `d = n_plus - n_minus`; it equals `delta` exactly when `d = 0`; and two
tilts compose as `(delta_1 + delta_2) / (1 + delta_1 delta_2)`. The composition law is what bounds
the interaction between a natural class bias `d/m` and the planted `delta`, so the power curve
cannot be inflated by an unnoticed natural bias.

## 10. Success / stop / falsifier

- **Positive** — H1: a Holm-corrected `p < 0.01` for `A`, `K1` or `S` versus `O`, with the same
  cell's A/A control non-significant and the positive control detected at that `T`. The lead opens.
- **Negative for this protocol** — H0 with power: no natural-class detection, A/A clean, positive
  control detected; publish `delta_min(T, b)` as the sensitivity bound and close the lead's
  remaining step.
- **Obstructed**: the positive control is not detected at the largest `delta` and `T`. The
  instrument is then uncalibrated and no blindness conclusion is drawn.
- **Inconclusive**: censored cells leave a class below 100 curves at a bit size.
- **Stop**: the grid completes, or 6 h wall clock, or peak RSS above 3.5 GB, whichever is first.
- **Falsifier of the lead's standing "blind" verdict**: any single corrected detection above.

## 11. Claim limits fixed in advance

Toy sizes, 16–18 bits. Nothing here is evidence at NIST size, nothing here is an ECDLP speedup, a
sub-rho result or an index-calculus improvement, and a blind instrument is **not** evidence that the
classes are hard — `A`, `K1` and `S` are known-easy by construction. No `PCC-*` id is minted: this
study builds no coordinate-input scalar evaluator `f(E, G, x(Q), y(Q))` over all nonzero scalars on
a 10-bit control curve, so under the repository's Coordinate-Input Gate it earns zero claims and
every number carries the literal tag `[pcc:unverified]`.
