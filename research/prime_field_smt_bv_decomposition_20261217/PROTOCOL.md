# Experiment S2 — Bit-vector decomposition systems: native SMT(QF_BV) versus a Rust bit-blaster feeding CDCL (tool-blocked arm: no SMT solver on the host)

**Lane:** SAT/SMT · **Status:** partly blocked · **Repository:** isogeny-labs/cryptanalysis · **Directory:** `research/prime_field_smt_bv_decomposition_20261217/`
**Origin:** prime_field_ic_lab_20261205: low-weight base + SMT (z3) 'unknown' at 60 s at b = 16/20; msolve 0.9.4 is the algebraic reference on the same systems (#2794).
**Depends on:** Depends on the systems of #2794 (merged) for cells and references.

## Question
Does an SMT decision procedure over bit-vectors (modular add/mul as native theory) or its bit-blasted CNF approximation solve point-decomposition systems faster than msolve's F4 on the #2794 cells?

## Mechanism
Encode the m = 2 and m = 3 systems of #2794 (Kummer tower, QRS, flat, random base) with F_p elements as ceil(log2 p)-bit vectors: modular addition and multiplication circuits (schoolbook multiplier, reduction by the prime), the squaring chain and Semaev/QRS equations as equality constraints over the bit-vectors. Arm A (blocked): z3 / cvc5 / bitwuzla on QF_BV. Arm B (runnable): a Rust bit-blaster emits DIMACS for the same circuits; cadical, kissat, cryptominisat solve.

## Instances (frozen before any measurement)
p in {1279, 3329, 8191, 12289}, |V| in {16, 32, 64}, m in {2, 3}, 10 SAT + 10 UNSAT targets per cell taken from #2794's committed cells.
Ordinary non-special prime-order curves `y^2 = x^3 + 3x + b` (smallest `b`, `n != p`, `j != 0, 1728`) at the toy primes of the merged studies (`p in {1279, 2017, 3329, 8191, 12289, 65537, 262147}` as the cell needs); frozen `SEEDS.json` (experiment-seeds/v1) before any measurement; 10 seeds per cell unless stated; every arm compared on identical targets and factor bases.

## Arms
msolve -g 2 -v 2 (reference); arm A when a solver exists; arm B with three SAT solvers.

## Metrics
wall time, conflicts, peak RSS; solving degree D of msolve on the same cell for reference.

## Pre-registered predictions
- P1: arm B's conflicts grow at least as fast as msolve's nnz proxy with |V| at m = 2.
- P2: arm B is slower than msolve on every cell at |V| >= 32.
- P3: arm B agrees with msolve on SAT/UNSAT (bijection).

## Falsifiers (a fired falsifier is a lead, not a failure; say so and stop)
- Arm B (or arm A) faster than msolve by >= 2x at |V| = 64, m = 2 on two primes.

## Decision rule
Closure (SAT/SMT dominated by F4) if P1-P3 hold; open lead otherwise; the blocked arm stays 'pending tool' (z3 >= 4.12 or cvc5 or bitwuzla).

## Cost and tools
Cost: Arm B: under an hour single-thread for the panel. · Tools: Rust bit-blaster; cadical/kissat/cryptominisat (installed); BLOCKED: an SMT solver (z3, cvc5 or bitwuzla) is not installed.

## Lean obligation
`Bitblast.lean`: the schoolbook multiplier-plus-reduction circuit computes multiplication in `ZMod p` for p < 2^w (for a fixed small w, e.g. w = 13); record the gap for general w.

## Standing and rules
Every number is an unverified assertion tagged `[pcc:unverified]`; no `PCC-*` id is minted without a coordinate-input evaluator; data files over the policy threshold go to `isogeny-labs/artifacts` (S3 is not relied on); Rust only; cost unit charged in the same binary for candidate and reference (group ops, and field mul/inv separately); 1 thread, `taskset` off CPUs 0-3/32-35, < 4 GB RSS.
Retrospective/exploratory if protocol and results are first published together; every timeout and censored cell is retained.
