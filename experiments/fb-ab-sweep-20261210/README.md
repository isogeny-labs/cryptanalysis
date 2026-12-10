# Factor-base (a,b) relation sweep — ECC2K-130 study

Tracking: branch `research/ecc2k130-fb-ab-sweep-20261210`, PR #2583 (stacked
on #2575), `docs/ACTIVE.md`.

## Question

What do the probe scalars (a, b) of index-calculus relations
[a]G + [b]Q = P_1 + ... + P_m look like across divisor factor bases, and how
does relation yield scale with field degree?  The degree trend is what
extrapolates toward the l=28, m=5, n=131 cell (the only structurally
feasible ECC2K-130 cell; the n=131 algebraic path itself is tracked in
`problems/ecc2k130-index-calculus-relation-yield.md`).

## Pipeline

1. `suite/examples/koblitz_sweep_degrees_probe.rs` — which odd n <= 63 admit
   a usable `KoblitzCurve::new(1, n)` and how many dim-3..6 bases each
   supports.  (Result: n = 13, 21, 25, 27, 31-41, 49, 53, 55, 63 rejected;
   richest usable cell past n=15 is n=45.)
2. `suite/examples/koblitz_ab_relation_sweep.rs` — sweeps divisor factor
   bases of x^n - 1; probes [a]G + [b]Q with Q = [0x1234567]G; decomposes
   with the exhaustive oracle (m = 2, 3); group re-checks every relation.
   Outputs: relations JSONL (successes with coef_a, coef_b, witness),
   per-(base, m) stats JSONL, and a probe-log JSONL (every probe with its
   effective scalar s = (a + b * 0x1234567) mod r and ok flag).
3. `suite/examples/koblitz_ab_planted_control.rs` — plants known m-sum
   targets per base and requires the same oracle to find them.  Gates any
   zero-yield run (oracle broken vs genuine yield collapse).
4. `suite/examples/koblitz_ab_exact_yield.rs` — computes the decomposable
   set S exactly for m = 2, 3 without probing: [r]P_i precomputed per base
   point, multiset sums enumerated, subgroup membership by additions, hit
   scalars by BSGS.  Cross-validated at n=15 against the exhaustive probe
   mode (every |S| agrees).  Answers "is S empty, or just missed?" and
   tests the coset quantization at a second degree.
5. `suite/examples/koblitz_ab_relation_replay.rs` — independent replay
   verifier: re-derives every stored target from the probe scalars alone,
   re-checks the group sum, cross-checks the probe log.
6. `experiments/fb-ab-sweep-20261210/ab_patterns.py` — row-analysis glue
   over the stored rows: per-base yield, decomposable-s set structure
   (negation/doubling closure, low-weight bias), scalar distributions.

## Results (producer numbers; replay-verified: `koblitz_ab_relation_replay`
re-derives every target from the probe scalars alone and re-checks the group
sum — exhaustive: 2,010/2,010, random: 1,210/1,210, probe-log cross-checks
all consistent)

| n | mode | bases | probes | relations | planted control |
|---|------|-------|--------|-----------|-----------------|
| 15 | random | 16 | 2,944 | 1,210 (~41%) | 352/352 pass |
| 15 | exhaustive (all s in 1..210 per base) | 22 (base, m) cells | 4,830 | 2,010 | — |
| 15 | exact sums | 22 cells | ~1M multiset sums | agrees with probe mode on every \|S\| | — |
| 45 | random | 19 | 28,800 | 0 | 384/384 pass |
| 45 | exact sums | 24 cells | ~2M multiset sums | S = empty, exactly | — |
| 51 | exact sums | 8 cells | ~0.1M multiset sums | S = empty | — |
| 57 | exact sums | 2 cells | ~0.01M multiset sums | S = empty | — |

Determinism: the sweep is seeded (`StdRng::seed_from_u64(0xC0FFEE_AB)`);
n=15 reproduced bit-identically across runs (1,210/1,210 rows, same order).

Raw data lives outside the repo: `~/runs/ecc2k130-fb-ab-sweep-20261210/`
(no AWS creds -> S3 artifact push blocked; git transport for checkpoints).

## The a/b pattern (n=15, exact)

With Q = [k]G, k = 0x1234567, the target of a probe is [s]G with
s = (a + b*k) mod r, so decomposability depends on s alone; (a, b) are
uniform and independent (random mode: means ~ (r-1)/2, |corr| <= 0.05).
The exact structure of the decomposable set S per base:

1. **Yield quantization.** Every |S| is a multiple of 30: |S| in
   {0, 30, 90, 120, 150, 180, 210} out of r-1 = 210.
2. **One invariance group explains all bases.** Decomposability is constant
   on the fibres of s -> s^30 mod 211 (7 fibres, verified for all 22 exact
   (base, m) cells), i.e. S is a union of cosets of the unique order-30
   subgroup H = <10> of (Z/211)* (generators 10, 61, 74, 77, 111, 128, 190,
   192). Every nontrivial-S base has invariance group exactly H. Which of
   the 7 cosets decompose varies by base (e.g. coset 199 alone for the
   163-point base; all 7 for the >= 251-point bases).
3. **Negation closure is structural**: -s in S whenever s in S, every base
   (the base is closed under negation since x-coordinates are unchanged).
   Doubling closure fails except trivially: [2]P_i usually leaves the base.
4. **No Hamming-weight bias**: the weight distribution of decomposable s
   matches the non-decomposable one (exact counts over all 210 scalars).

Mechanism for H (order 30, index 7) is OPEN: the Frobenius eigenvalue mod
211 is 63 (order 14), not a generator of H, so the quantization is not the
plain pi-action on <G>. Next discriminating checks: (i) targeted n=45 probes
testing s and 10*s simultaneously (invariance at a second degree), (ii)
relating H to the divisor structure of x^15 - 1.

## Yield-vs-degree trend and the n=131 extrapolation

Measured points (base dimension capped at 8, the exhaustive oracle's
enumerable range):

- n=15 (r=211): yield is coset-quantized (see above); bases with >= 251
  points decompose everything, small bases 0..6/7 cosets.
- n=45 (r = 29,264,761, 30 | r-1): **S = empty, exactly** — `koblitz_ab_exact_yield`
  enumerates every multiset sum (~2M across all 24 (base, m) cells at
  dim <= 8, F <= 281) and not one lands in <G>; 0/28,800 random probes
  agree, planted control 384/384 passes.  Even the loosest heuristic
  (F^3/h ~ 8 expected hits) over-predicts: the sums avoid <G> more strongly
  than uniform — the psi-quotient correction (`relations.py`'s T_psi/Z) is
  what decides yield, and for these bases it zeroes it out.  The coset
  quantization has no visible footprint here because S is empty; the
  H-orbit test is vacuous at this degree with dim <= 8 bases.
- n=51 (r = 2,452,358,563) and n=57 (r = 39,208,594,219): S = empty in
  every eligible cell (8 and 2 cells; n=57 has a single eligible base at
  dim 3).  Neither r-1 is divisible by 30, so no order-30 subgroup exists
  at these degrees anyway.

Net: at fixed enumerable base size (dim <= 8), decomposable density is
"often 100%" at n=15 and **exactly 0** at every n >= 45 tested.  The basic
heuristic F^m/(r m!) over-predicts even at n=15 (it says a 61-point m=3
base saturates; the exact answer is 150/210 via coset structure) and
over-predicts at n=45 (it allows ~8 hits; exact answer 0), so the
coset/psi correction, not the raw count, is what decides yield.  Extrapolating
to n=131: the l=28/m=5 cell needs F ~ 2^28 summand choices — exhaustive
enumeration is out of the question (F^4 ~ 2^112/probe) and the cell's ~4.27
expected decompositions/target (from
`experiments/pdp-degree-heuristics/results/n131_structure.json`) comes from
the exact psi-tuple count, which the n=15 data shows can be dominated by
coset structure.  Whether an analogous invariance group exists at n=131,
and whether it helps or hurts the 4.27 estimate, is untested.

Next discriminating experiments:

1. If an analogous invariance group appears at any larger degree with an
   eligible base, re-derive the n=131 psi count with the invariance
   correction before trusting the 4.27 estimate.
2. The n=131 algebraic path itself remains the build in
   `problems/ecc2k130-index-calculus-relation-yield.md` (multi-word field,
   wide-monomial Boolean system, scaling solver; walls at N=140, n<=64).
