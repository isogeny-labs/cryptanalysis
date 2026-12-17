# Experiment S4 — CDCL on CNF encodings of the tower/QRS systems: is the F4 wall visible as conflicts, and does base structure help CDCL? (SAT twin of #2827/#2983)

**Lane:** SAT/SMT · **Status:** runnable · **Repository:** isogeny-labs/cryptanalysis · **Directory:** `research/prime_field_cnf_qrs_wall_20261217/`
**Origin:** #2827 (F): at m = 2 the Kummer tower presentation has 12-34 % fewer first-Gröbner-basis columns than a random base; the same set densely presented equals random.
**Depends on:** S2 (bit-blaster), #2827 (cells), #2983 (F2).

## Question
When the m = 2 and m = 3 systems of #2827 are bit-blasted to CNF, do CDCL conflicts track the F4 degree/width, and does the tower-versus-random gap appear in CDCL?

## Mechanism
Rust bit-blaster (shared with S2) for the four arms of #2827 (KUMMER-QRS, KUMMER-FLAT, RANDOM, KERNEL) at |V| in {16, 32, 64}; three SAT solvers; conflicts/decisions/wall per cell; SAT and UNSAT targets.

## Instances (frozen before any measurement)
p in {786433, 5767169} as in #2827 (and 12289/8191 for cross-checks with #2794).
Ordinary non-special prime-order curves `y^2 = x^3 + 3x + b` (smallest `b`, `n != p`, `j != 0, 1728`) at the toy primes of the merged studies (`p in {1279, 2017, 3329, 8191, 12289, 65537, 262147}` as the cell needs); frozen `SEEDS.json` (experiment-seeds/v1) before any measurement; 10 seeds per cell unless stated; every arm compared on identical targets and factor bases.

## Arms
msolve (reference); cadical; kissat; cryptominisat.

## Metrics
conflicts to first SAT/UNSAT, decisions, wall; ratio tower/random per size.

## Pre-registered predictions
- P1: conflicts grow exponentially in |V| at m = 2 with an exponent at least that of msolve's nnz growth.
- P2: the tower/random conflict ratio is within ±10 % of 1 (CDCL does not exploit the tower) OR has the same sign as F4's gap; both readings are recorded.
- P3: SAT/UNSAT bijection with msolve.

## Falsifiers (a fired falsifier is a lead, not a failure; say so and stop)
- CDCL faster than msolve at |V| = 64, m = 2 by >= 2x on two instances.

## Decision rule
Closure (CDCL dominated by F4 on these systems) or a lead; the structure question is answered by P2 either way.

## Cost and tools
Cost: Under two hours single-thread. · Tools: cadical, kissat, cryptominisat (installed); the S2 bit-blaster.

## Lean obligation
shares S2's `Bitblast.lean`.

## Standing and rules
Every number is an unverified assertion tagged `[pcc:unverified]`; no `PCC-*` id is minted without a coordinate-input evaluator; data files over the policy threshold go to `isogeny-labs/artifacts` (S3 is not relied on); Rust only; cost unit charged in the same binary for candidate and reference (group ops, and field mul/inv separately); 1 thread, `taskset` off CPUs 0-3/32-35, < 4 GB RSS.
Retrospective/exploratory if protocol and results are first published together; every timeout and censored cell is retained.
