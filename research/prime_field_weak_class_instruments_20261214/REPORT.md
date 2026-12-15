# REPORT — weak-class coordinate instruments at 16–18 bits with 200 curves per class

Study `PRIME-FIELD-WEAK-CLASS-INSTRUMENTS-20261214`, lead `LEAD-EXO-weak-class-instrument-calibration`,
PR #2883. Public synthetic toy instances only. Every number in this report is an unverified assertion by
the session that produced it; each paragraph that carries one is tagged `[pcc:unverified]`. No `PCC-*`
id is minted: the study builds no coordinate-input scalar evaluator, so under the Coordinate-Input Gate
it earns zero claims.

## Decision

**Decision word: open lead — diagnosed post hoc as a subgroup-order artefact, not a trace-class instrument.**
By the pre-registered rule the lead opens: 17 of the 180 natural-class cells are Holm-significant at
`p < 0.01` (all in the anomalous class `A`), the 36 A/A cells are clean and the planted positive control
passes, so `PROTOCOL.md` §10 returns `positive`; by the lead brief's rule P1 is falsified, because the
anomalous class is separated from the ordinary reference with a two-sided AUC of 0.80 to 0.91 at
`T = 4096`, replicating at all three bit sizes and at 8 of 8 primes [pcc:unverified]. The post-hoc
diagnostic of this report (§5) shows *what* the instruments see: the readings of every class are a
function of the subgroup order `r` (Spearman −0.86 to −0.97 with `log2 r` at `T = 4096`), and the
anomalous class is the only class whose subgroup is always the whole curve (`r = p`). Once the
reference is restricted to curves with a comparably large subgroup, the anomalous class is not
separated at all (two-sided AUC 0.51 to 0.60, permutation `p ≥ 0.033` in all 24 cells at
`T ∈ {1024, 4096}`) [pcc:unverified]. The known-easy `K1` and supersingular `S` classes and the
small-trace class `B` are never separated from `O` [pcc:unverified]. The reading for the lead is
therefore: the standing "instrument-blind" verdict stands for the trace class; the one quantity these
coordinate statistics do measure, sample reuse in a small subgroup, is public information (it is `r`).
The recommended follow-up is a protocol that matches `r` between classes and samples without
replacement; it is not run here.

## 1. What was measured

Panel: 3600 curves, 6 classes × 200, at 24 primes (8 each at 16, 17, 18 bits), `y² = x³ + ax + b`,
`j ∉ {0, 1728}`, found by scanning 799,237 candidates and keeping the first 25 per class per prime;
every trace was confirmed by an independent `O(p)` Legendre count after the measurement (0 mismatches
in 3600, Hasse slack `max |t| / (2√p) ≤ 0.98`) [pcc:unverified]. Classes: `A` anomalous (`t = 1`,
600 of 600 measured traces equal +1), `K1` (`t = 2`), `S` (`t = 0`), `B` (`3 ≤ |t| ≤ ⌈p^{1/4}⌉`),
`O` reference (`|t| > ⌈p^{1/4}⌉`), `O2` a second `O` draw (A/A control and planted-signal carrier)
[pcc:unverified]. Instruments, all functions of the sampled abscissae only: I1 `u_max` (maximum over 16
shifts of `|Σ χ(x_i + c)|/√T`), I2 `z_chi2` (32-bucket chi-square, standardized), I3 `d_auto`
(Legendre autocorrelation of consecutive-pair differences); `T ∈ {64, 256, 1024, 4096}` as nested prefixes
of one 4096-point sample per curve; 10,000 permutations per test, Holm over the 60 tests of a bit size
[pcc:unverified]. Points are `P_i = [k_i]G` with `k_i` uniform in `[1, r−1]` and `G` of prime order
`r ≥ 2^{⌈b/2⌉}`; this sampling is the origin of the artefact of §5 [pcc:unverified].

Frozen outputs: `cells.csv`, `power.csv`, `results-summary.json` (verdict block), `REPORT.svg`;
raw per-curve rows `per-curve-readings.jsonl` (5,896,185 bytes, sha256 `12b7329900d5ead1…`) in the
`isogeny-labs/artifacts` store with a tracked pointer; `rho-reference.json` for the matched Pollard-rho
arm [pcc:unverified]. Post-hoc outputs: `auc.csv`, `auc-prime-b{16,17,18}.csv`,
`subgroup-diagnostic.csv`, `subgroup-matched.csv`, `single-shift-power.csv`, `fullcount-control.csv`,
`analysis-summary.json`, `AUC.svg` [pcc:unverified]. `weakclass analyse` replays the measurement and
refuses to run unless `cells.csv`, `power.csv`, `results-summary.json`, `REPORT.svg` and the stored raw
rows are byte-identical to the replay (all five identical; the only masked fields are the 24 per-prime
`scan_seconds` and the total `wall_seconds`) [pcc:unverified].

## 2. Supersession: the first WIP measurement was mis-paired

The measurement committed in `8a788871c` (verdict `positive`, 8 Holm detections) was computed with a
defect: readings were stored in ascending-prime order while the panel is laid out in draw order, and
the cell tables zipped the two index by index, so every reading was paired with another curve's class
label [pcc:unverified]. The raw rows were never affected (they are written with the correct
instance/reading pair inside the loop) and are byte-identical before and after the fix; the four derived
tables were recomputed and replace the WIP ones [pcc:unverified]. The defect was found by the post-hoc
diagnostic disagreeing with an independent read of the raw rows: the WIP table gave class `A` a mean
`z_chi2` of 17.42 at (16 bits, `T = 4096`) where the raw rows give 0.30 [pcc:unverified]. The corrected
frozen verdict is `positive` with 17 Holm detections (WIP: 8, of which 1 in `K1`), A/A 0 of 36 at the raw
0.01 level (minimum raw `p = 0.0435`), positive control passing [pcc:unverified]. The committed Lean file
`WeakClassTilt.lean` of the same WIP did not build (`ring` is not a tactic of core Lean 4.35.0; every
theorem fell to `sorryAx`); it now builds with the same statements (`grind`), on the standard axioms
[pcc:unverified].

## 3. The frozen result

Corrected `cells.csv`, class `A` versus `O` [pcc:unverified]:

| bits | T | I1 `u_max` A / O | I2 `z_chi2` A / O | Holm `p` (I1, I2) |
| --- | --- | --- | --- | --- |
| 16 | 64 | 2.066 / 2.134 | −0.049 / 0.571 | 1.0, 0.0060 |
| 16 | 256 | 2.077 / 2.526 | 0.017 / 2.135 | 0.0060, 0.0060 |
| 16 | 1024 | 2.135 / 3.358 | 0.047 / 8.228 | 0.0060, 0.0060 |
| 16 | 4096 | 2.172 / 5.378 | 0.297 / 32.441 | 0.0060, 0.0060 |
| 17 | 1024 | 2.120 / 2.737 | 0.106 / 3.322 | 0.0060, 0.0060 |
| 17 | 4096 | 2.062 / 3.976 | 0.238 / 13.283 | 0.0060, 0.0060 |
| 18 | 1024 | 2.126 / 2.712 | −0.060 / 3.211 | 0.0060, 0.0060 |
| 18 | 4096 | 2.093 / 3.804 | −0.028 / 12.112 | 0.0060, 0.0060 |

The anomalous class sits at the theoretical null at every `T` (the maximum of 16 half-normal
statistics has mean ≈ 2.08; a standardized chi-square has mean 0); the reference class inflates with `T`
[pcc:unverified]. Classes `K1`, `S`, `B` have 0 Holm detections in 108 cells (raw `p < 0.01` in 2, 2 and
2 cells, the null expectation for 108 tests at 0.01 being about 1) [pcc:unverified]. I3 never separates
anything (largest two-sided pooled AUC 0.57 over all 180 cells) [pcc:unverified]. The frozen
`delta_min(T)` for I1 at 80% per-curve detection is not reached at `T = 64`, is 0.40 at `T = 256` and
`T = 1024`, and 0.40, 0.40, 0.20 at `T = 4096` (16, 17, 18 bits), so `delta_min·√T` ranges over 6.4 to
25.6 and the frozen prediction P4 (constant within a factor 1.5) is falsified as measured; §6 explains
why and gives the clean reading [pcc:unverified]. Frozen predictions scored: P1 falsified (17
corrected detections in `A`); P2 holds (0 of 36 A/A cells Holm-significant); P3 holds; P4 falsified
as measured; P5 holds at `T = 256` and `T = 1024` (bracket 0.40 at every bit size) and fails at
`T = 4096` (0.40, 0.40, 0.20); P6 falsified for the frozen I1 instrument (`delta_min(T = 4096)` = 0.40,
0.40, 0.20 against the 2026-11-04 floor of about 0.13) although it holds for the post-hoc single-shift
statistic with its theoretical threshold (0.10, 0.10, 0.10); P7 holds (§7) [pcc:unverified].

## 4. The lead brief's P1: AUC of each class against the reference

Pooled 200-vs-200 AUC with 20-seed bootstrap intervals (`auc.csv`); the two-sided reading
`max(AUC, 1 − AUC)` is used because the anomalous class sits *below* the reference, and the brief's
threshold is 0.60 [pcc:unverified]. For class `A` at `T = 4096`: I1 0.859 / 0.855 / 0.803 (16 / 17 / 18
bits; raw AUC 0.141, 0.145, 0.197 with intervals [0.111, 0.209], [0.118, 0.167], [0.154, 0.240]), I2
0.908 / 0.857 / 0.869 (raw 0.091, 0.143, 0.131; intervals [0.053, 0.127], [0.103, 0.185], [0.094,
0.178]); at `T = 1024`: I1 0.757 / 0.715 / 0.690, I2 0.861 / 0.749 / 0.801 [pcc:unverified]. Per prime
(25 vs 25) the two-sided AUC of `A` exceeds 0.60 at 8 of 8 primes in every one of those cells, with
per-prime minima 0.62 to 0.85 at `T ≥ 1024` [pcc:unverified]. The shift in the instrument's own
standardized unit `u` (class mean minus reference mean, 20-seed bootstrap interval) is, for `A` at
16 bits, with I1: −0.45 [−0.55, −0.38] at `T = 256`, −1.22 [−1.49, −1.05] at `T = 1024`, −3.21
[−3.38, −2.62] at `T = 4096`; with I2: −2.12 [−2.47, −1.75], −8.18 [−9.66, −7.23], −32.14 [−37.84,
−24.79] [pcc:unverified]. `K1` reaches the threshold only in two cells (I2, 17 bits, above the
reference: `T = 1024`: 0.604 [0.548, 0.651]; `T = 4096`: 0.640 [0.580, 0.681]) and not at 16 or 18
bits; `S` never exceeds 0.58 and `B` never exceeds 0.57 [pcc:unverified]. The A/A copy `O2` has 3 of
240 unadjusted intervals off 0.5 (expected about 12 at 95%), the largest two-sided value being 0.558
[pcc:unverified]. **P1 is falsified**: an instrument (I1 and I2) separates the anomalous class with a
two-sided AUC ≥ 0.60 at `T ≤ 2^14` (in fact from `T = 256`), replicating on every prime [pcc:unverified].
Under the brief's replication rule ("on two primes") 172 of 240 cells would be flagged, which shows that
rule is vacuous at 25 curves per prime; the rule used here is pooled ≥ 0.60 with the interval off 0.5
and the median prime ≥ 0.60, which flags 22 cells (20 for `A`, 2 for `K1`) [pcc:unverified].

Figure: `AUC.svg` — AUC against `T`, one panel per (bit size, instrument), class `A` falling to
0.09–0.20 in the I2 panels while `K1`, `S`, `B`, `O2` stay at 0.5 [pcc:unverified].

## 5. Diagnosis: the instruments measure the subgroup order

Mechanism. A curve contributes `T` points drawn with replacement from the `r − 1` non-identity points
of its subgroup, which have only `(r − 1)/2` distinct abscissae. A shifted character sum over such a
sample is `T·m_c + noise`, where `m_c` is the character sum over the subgroup's abscissa set divided by
its size, of typical size `r^{-1/2}`; its standardized value therefore grows like `√(T/r)`, and the
32-bucket chi-square like `1 + T/r` times its degrees of freedom [pcc:unverified]. The anomalous class
has `r = p` for every curve (`log2 r` from 15.31 to 15.95 at 16 bits), while the reference's `r` ranges
from `2^{8.01}` to `2^{15.95}` with median `2^{10.99}` (17 bits: `A` 16.46–16.99, `O` median 12.40;
18 bits: `A` 17.04–17.94, `O` median 12.46) [pcc:unverified].

Evidence, all post hoc (`subgroup-diagnostic.csv`, `subgroup-matched.csv`) [pcc:unverified]:

1. *Within-class rank correlation of the reading with `log2 r`, at `T = 4096`.* I2: −0.97, −0.95, −0.94
   in `O` at 16, 17, 18 bits; −0.95/−0.91/−0.85 in `K1`, −0.94/−0.86/−0.90 in `S`, −0.97/−0.95/−0.93 in
   `B`, −0.97/−0.96/−0.94 in `O2`; I1: −0.91, −0.86, −0.87 in `O`. In class `A`, whose `r` hardly
   varies, |ρ| ≤ 0.22 for I1 and I2 at every `T`. I3, the pair-difference statistic, has |ρ| ≤ 0.14
   everywhere and is the one instrument that separates nothing.
2. *One law for all classes.* The within-`O` regression of the reading on `log2 r` (r² 0.54 to 0.69 at
   `T = 4096`) predicts the class means of `K1`, `S` and `B` within |z| ≤ 3.3, mostly ≤ 2: at
   (16 bits, 4096, I2) observed 31.83 / 28.69 / 32.59 against predicted 35.86 / 26.42 / 31.02
   [pcc:unverified]. These classes behave exactly like the reference once `r` is accounted for.
3. *`r`-matched comparison.* Restricting the reference to non-anomalous curves with `log2 r` at least
   half a unit below the smallest anomalous `r` (floors 14.8, 16.0, 16.5; 135, 39, 42 curves), the
   two-sided AUC of `A` is 0.51 to 0.60 with two-sided permutation `p ≥ 0.033` in all 24 cells at
   `T ∈ {1024, 4096}` (at `T = 4096`: I1 0.531 / 0.579 / 0.519, I2 0.554 / 0.600 / 0.506) — the 17
   Holm detections do not survive matching on `r` [pcc:unverified].
4. *`r` alone inside one trace class.* Splitting `O` at its median `log2 r` gives a two-sided AUC of
   low-`r` against high-`r` of 0.94 to 0.99 at `T = 4096` and 0.85 to 0.97 at `T = 1024` — a far
   larger separation than `A` versus `O`, obtained with no class difference at all [pcc:unverified].

Consequence for the reading: "the instrument separates the anomalous class" is true and vacuous for
ECDLP purposes — it separates the class whose subgroup is large from classes whose subgroups are
sometimes small, and `r` is a public parameter of the instance [pcc:unverified].

## 6. The lead brief's P2 and the sampling-bound reading

The brief's I2 (single-shift character sum `u0 = |Σ_i χ(x_i)|/√T`, here on the sampled points rather
than the smallest abscissae) was computed post hoc on the same samples, plain and planted
(`single-shift-power.csv`) [pcc:unverified]. The planted δ-tilt delivers exactly the standardized
effect the tilt lemma (`WeakClassTilt.lean`) predicts: the mean of `u0` is δ√T to within 0.3 (25.62 at
δ = 0.40, `T = 4096`; 6.39 at δ = 0.20, `T = 1024`; 3.21 at δ = 0.40, `T = 64`) [pcc:unverified].
With the theoretical per-curve threshold `z_{0.99} = 2.326`, the observed detection rate tracks the
normal-model prediction `Φ(δ√T − z_{0.99})`: 0.800 against 0.809 (δ 0.40, `T = 64`), 0.770 against
0.809 (δ 0.20, `T = 256`), 0.275 against 0.234 (δ 0.20, `T = 64`), 0.190 against 0.234 (δ 0.20,
`T = 64`, 17 bits) [pcc:unverified]. Deviations are upward at large `T` and small δ√T (0.415 against
0.148 at δ 0.02, `T = 4096`; the δ = 0 per-curve rate above the theoretical threshold rises from 0.03 at
`T = 64` to 0.32 at `T = 4096` at 16 bits), which is the subgroup-order inflation of §5 adding to the
null [pcc:unverified].

**P2 (detectable effect scales as `T^{-1/2}`): confirmed.** Reading `δ_min` at 80% per-curve power by
log-linear interpolation of the rate in δ, `δ_min·√T` is 3.20, 3.50, 3.56, 4.05 at `T = 64, 256, 1024,
4096` (16 bits), 3.59, 3.63, 3.96 at `T = 256…4096` (17 bits; `T = 64` not reached within the sweep) and
3.14, 3.36, 3.41, 3.94 (18 bits); the least-squares slope of `log2 δ_min` on `log2 T` is −0.448 (16 bits)
and −0.450 (18 bits) against the predicted −0.5, the 10% shortfall being the same slow inflation with
`T` [pcc:unverified]. On the coarse factor-2 grid of the frozen sweep the bracketing `δ_min·√T` jumps
between 3.2 and 6.4, which is why the frozen P4 looked falsified [pcc:unverified].

**The sampling bound.** `lean/WeakClassPower.lean` (core Lean 4.35.0, zero dependencies, `0 sorry`,
standard axioms only, receipts `lean/WeakClassPower-lean-receipt.json` and
`lean/WeakClassTilt-lean-receipt.json`) isolates three layers [pcc:unverified]:

| claim | Lean declaration | status |
| --- | --- | --- |
| variance of the average of `T` uncorrelated, identically distributed samples is `Var(X)/T` | `second_moment_sum`, `var_avg` | proved |
| `[−1,1]`-valued statistic: second moment ≤ 1, variance ≤ 1; `±1`-valued: variance `= 1 − mean²` | `Prob.second_moment_le_one`, `Prob.var_le_one`, `Prob.var_pm_one` | proved |
| any rational `s` with `s² ≥ 1/T` majorizes the variance | `var_avg_le`, `var_avg_le_majorant` | proved |
| level ≤ `1/(ε²T)`, power ≥ `1 − 1/(κ²T)` for a gap `δ ≥ ε + κ`, no approximation | `level_chebyshev`, `power_chebyshev`, `sampling_bound_chebyshev` | proved |
| with the normal approximation `Φ`: level `(1 − Φ z)` test has power exactly `Φ((δ − z·s₀)/s₁)` | `power_exact_normal` | conditional on `hn₁` (unproved) |
| power ≥ `Φ(δ/s − z)`; for `T = k²` and `s = 2/k`: power ≥ `Φ(δ√T/2 − z)` (the brief's bound); for `s = 1/k`: power ≥ `Φ(δ√T − z)` | `sampling_bound_normal`, `sampling_bound_avg_normal`, `brief_bound_conservative`, `brief_bound_tight` | conditional on `hn₀`, `hn₁` (unproved) |
| Chebyshev's one-sided inequality; the uniform law on a finite population is a `Prob` | `Prob.chebyshev_one_sided`, `uniformProb` | proved |

The brief states its bound as "power at most Φ(δ√T/2 − z_{1−α})"; in the normal model the power equals
`Φ(δ/s − z)` when the standard deviation equals its majorant and is *at least* that for any smaller
one, so the proved direction is `≥` and the `≤` of the brief's sentence is false for a statistic of
below-maximal variance; the constant `1/2` is the conservative majorant `s = 2/√T`, the tight one is
`1/√T` [pcc:unverified]. Reading the data against the bound at α = 0.01 and 80% power: the tight
one-sample bound is `δ_min·√T = z_{0.99} + z_{0.80} = 3.168`, the brief's conservative form `6.336`;
the measured 3.1 to 4.1 brackets the tight value and is far below the conservative one [pcc:unverified].
Gaps recorded in the file: independence enters as the hypothesis `PairwiseUncorrelated` (the `T`-fold
product law is not constructed); the normal approximation is an idealization and appears only as
hypotheses; `√T` is literal only for perfect squares. Out of scope and cited, not proved: the trace
identity `#E = p + 1 + Σ_x χ(f(x))`, equivalently `Σ_x χ(f(x)) = −t`, with the Weil bound
`|Σ_x χ(f(x))| ≤ 2√p` (Hasse) [pcc:unverified].

## 7. The lead brief's P3 and costs

**P3 (the full count separates the anomalous class perfectly): holds.** An independent `O(p)` Legendre
count of all 3600 frozen curves reproduces every frozen trace (0 mismatches, signed and absolute);
read off that count, the class-defining indicator separates `A`, `K1`, `S` and `B` from `O` with AUC
1.000 each, and the `O2` copy from `O` with AUC 0.500 (`fullcount-control.csv`) [pcc:unverified].

Cost (`results-summary.json` §cost, `rho-reference.json`): sampling `T = 4096` points costs 25,807
group operations per curve (92,906,705 over the panel) plus 89,760 character lookups per curve for the
instruments; the matched same-target negation-map Pollard rho solves each of the 18 targets in 14 to 383
steps and 788 to 2,059 group operations, all verified and all recovering the challenge scalar
[pcc:unverified]. The instrument costs 13 to 33 times the solve it would screen for (frozen P7 holds
with the predicted factor 10) [pcc:unverified]. Curve search: 799,237 candidates, 176,020,916 group
operations, 0 order or generator failures, 1,090 subgroup-floor rejections (`B`, `O`, `O2` only)
[pcc:unverified]. `C_rank`, `C_LA`, `C_descent` are zero by construction.

## 8. Deviations from the lead brief, recorded

The session that froze the protocol did not follow the brief's design; the deviations are listed so the
lead can judge them [pcc:unverified].

| brief | what was done |
| --- | --- |
| primes 65537, 262147, 1047297 (or nearest) | 24 primes drawn from the seeded `curve` stream, 8 per bit size, conditioned on `p ± 1` having a large prime factor (`AMENDMENT-20261214.md`); none of the three named primes |
| classes ANOMALOUS, SMALL-TRACE, SUPERSINGULAR, PRIME-ORDER, RANDOM | `A`, `S`, `B` as in the brief, plus `K1` (`t = 2`, embedding degree 1); PRIME-ORDER replaced by `O`/`O2` (`|t| > p^{1/4}`, subgroup order ≥ 2^{⌈b/2⌉} but not necessarily prime `N`) |
| `a ∈ {1..20}`, order by `O(p)` Legendre count | curves from scanned `j`-invariants; order by baby-step/giant-step; the Legendre count was run afterwards as the P3 control |
| I1 point count among `x < T`, I2 character sum over `x < T`, I3 random-subset control, I4 y-distribution / parity of `x` | I1 max-shifted Legendre sum, I2 bucket chi-square, I3 pair-difference autocorrelation on sampled points; the brief's I2 on sampled points was added post hoc as `u0`; I1, I3 and I4 of the brief were not run |
| `T ∈ {2^10, 2^12, 2^14, 2^16}` | `T ∈ {64, 256, 1024, 4096}` |
| AUC and `u` with 200-vs-200 bootstrapped intervals, 20 seeds | permutation tests with Holm correction (frozen); AUC with 20-seed bootstrap intervals added post hoc |
| Lean `WeakClassPower.lean` only | `WeakClassTilt.lean` (protocol §9) and `WeakClassPower.lean` (brief) |

## 9. Claim limits

Toy sizes, 16 to 18 bits. Nothing here is evidence at NIST size, nothing is an ECDLP speedup, a
sub-rho result or an index-calculus improvement, and an instrument that is blind to the trace class is
not evidence that the classes are hard — `A`, `K1` and `S` are known-easy by construction [pcc:unverified].
The panel is conditioned on `p ± 1` both having a large prime factor; the conclusion is stated for such
primes only. The post-hoc tables of §4 to §6 were designed after the measurement existed and were not
pre-registered; they are readings of a frozen measurement, replayed byte for byte, not new measurements
[pcc:unverified]. Independent verification: none beyond the replay and the self-checks of the same
binary; a verifier the producing session did not write has not checked any number here.
