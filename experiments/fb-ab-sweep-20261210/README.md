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
4. `experiments/fb-ab-sweep-20261210/ab_patterns.py` — row-analysis glue
   over the stored rows: per-base yield, decomposable-s set structure
   (negation/doubling closure, low-weight bias), scalar distributions.

## Results (producer numbers; replay-verified: `koblitz_ab_relation_replay`
re-derives every target from the probe scalars alone and re-checks the group
sum — exhaustive: 2,010/2,010, random: 1,210/1,210, probe-log cross-checks
all consistent)

| n | mode | bases | probes | relations | yield | planted control |
|---|------|-------|--------|-----------|-------|-----------------|
| 15 | random | 16 | 2,944 | 1,210 | ~41% | 352/352 pass |
| 15 | exhaustive (all s in 1..210 per base) | 22 (base, m) cells | 4,830 | 2,010 | exact below | — |
| 45 | random | 19 | 3,200 | 0 | 0% | 384/384 pass |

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

## Interpretation limits

- The yield collapse from n=15 (41% sampled) to n=45 (0%) at base dimension
  <= 8 is consistent with the basic heuristic F^m / (r * m!) shrinking as n
  grows (r ~ 2^n while enumerable bases cap at F ~ 2^8). The exact
  psi-quotient prediction (`experiments/pdp-degree-heuristics/relations.py::
  predicted_yield`) has not been run at n=45.
- The coset quantization is measured at n=15 only; whether an analogous H
  exists at n=45/57/131 is untested (the exhaustive mode is infeasible
  there; targeted invariance probes are the cheap test).
- No claim yet about the n=131 cell beyond structure: it needs the large
  base (l=28) and the algebraic descent solver (m=5), i.e. the build tracked
  in the problem file.
