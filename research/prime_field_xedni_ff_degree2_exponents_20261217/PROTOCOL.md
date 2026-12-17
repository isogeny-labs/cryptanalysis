# Experiment XEDNI-FF-DEG2 — Function-field Xedni: prescribed-fibre lift exponents for degree-2 and dimension-surplus section families by exact count at p <= 13 (LEAD-TRF-function-field-xedni-lift)

**Lane:** atlas · **Status:** runnable · **Repository:** isogeny-labs/cryptanalysis · **Directory:** `research/prime_field_xedni_ff_degree2_exponents_20261217/`
**Origin:** Atlas: 'exhaustive count at p = 5, 7, 11, 13 gives prescribed-fibre lift probability exactly p^-3 (alpha = 3.0000) for the linear (a, x, y) section shape; reopen only with a family with exponent below 1/2 derived before measuring.'
**Depends on:** none.

## Question
Does a degree-2 (or dimension-surplus) section family of the elliptic surface y^2 = x^3 + a(t) x + b(t) over F_p(t) achieve prescribed-fibre lift probability p^-alpha with alpha < 1/2?

## Mechanism
Exact enumeration at p in {5, 7, 11, 13}: for each section family (linear; quadratic in t with bounded coefficients; two-parameter families), count the fraction of sections whose fibre at a prescribed t lands on a prescribed point; fit alpha.

## Instances (frozen before any measurement)
p in {5, 7, 11, 13}.
Ordinary non-special prime-order curves `y^2 = x^3 + 3x + b` (smallest `b`, `n != p`, `j != 0, 1728`) at the toy primes of the merged studies (`p in {1279, 2017, 3329, 8191, 12289, 65537, 262147}` as the cell needs); frozen `SEEDS.json` (experiment-seeds/v1) before any measurement; 10 seeds per cell unless stated; every arm compared on identical targets and factor bases.

## Arms
three families.

## Metrics
alpha with exact counts.

## Pre-registered predictions
- P1: alpha >= 1 for every family with polynomial coefficients of degree <= 2 (the count of sections through a point is at most p^{deg}) 

## Falsifiers (a fired falsifier is a lead, not a failure; say so and stop)
- alpha < 1/2 for some family (derive why before measuring).

## Decision rule
Closure for the tested families or a lead.

## Cost and tools
Cost: < 1 CPU-h. · Tools: Rust.

## Lean obligation
`SectionFibre.lean`: a section of the surface is a pair of rational functions (x(t), y(t)) satisfying the equation identically; the fibre map is a ring homomorphism F_p(t) -> F_p at t0 (evaluation); prove the evaluation map is well defined away from poles.

## Standing and rules
Every number is an unverified assertion tagged `[pcc:unverified]`; no `PCC-*` id is minted without a coordinate-input evaluator; data files over the policy threshold go to `isogeny-labs/artifacts` (S3 is not relied on); Rust only; cost unit charged in the same binary for candidate and reference (group ops, and field mul/inv separately); 1 thread, `taskset` off CPUs 0-3/32-35, < 4 GB RSS.
Retrospective/exploratory if protocol and results are first published together; every timeout and censored cell is retained.
