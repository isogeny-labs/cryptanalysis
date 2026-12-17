# Experiment S1 — k-first CNF for the scalar: staged assumptions and propagation-ordered encodings (follow-up to B3, crypto#8111)

**Lane:** SAT/SMT · **Status:** runnable · **Repository:** isogeny-labs/cryptanalysis · **Directory:** `research/prime_field_sat_kfirst_cnf_20261217/`
**Origin:** crypto#8111 (B3): CDCL on the direct double-and-add CNF has fitted exponent s = 1.8-2.7 (worse than exhaustive) because the solver wanders in point space before the k bits are fixed; with k pinned the same instance solves in ~1.5 s vs ~90 s free at p = 65537.
**Depends on:** Builds on crypto#8111's encoding notes (read first; do not re-run its panel beyond the reference arm).

## Question
Does exposing the scalar bits as the primary decision variables (assumption-staged prefixes, propagation-ordered 'shadow' encodings) let CDCL recover k from Q = [k]G with fewer than 2^{b/2} conflicts?

## Mechanism
(a) STAGED: fix the top j bits of k as solver assumptions (cadical/kissat support assumption interfaces via IPASIR), solve the remaining b-j bits, record conflicts per stage for j = 0, b/4, b/2, 3b/4; (b) SHADOW: emit the circuit so internal wires are defined by unit-equivalences in topological order and k bits are the only unconstrained inputs; (c) ORDERED: add redundant clauses linking k bits directly to the first-round point coordinates.

## Instances (frozen before any measurement)
The B3 panel: p = 65537 and p = 262147 toy prime-order curves, b in {8, 12, 16, 20}, 3 seeds per cell; solvers cadical 2.1.3, kissat 4.0.3, CryptoMiniSat 5.11.21 (present on the host).
Ordinary non-special prime-order curves `y^2 = x^3 + 3x + b` (smallest `b`, `n != p`, `j != 0, 1728`) at the toy primes of the merged studies (`p in {1279, 2017, 3329, 8191, 12289, 65537, 262147}` as the cell needs); frozen `SEEDS.json` (experiment-seeds/v1) before any measurement; 10 seeds per cell unless stated; every arm compared on identical targets and factor bases.

## Arms
exhaustive k-search (cost 2^b point additions); B3's free-CNFC encoding (reference); STAGED; SHADOW; ORDERED; SHADOW+STAGED.

## Metrics
conflicts, decisions, propagations and wall time to first SAT per arm; per-stage conflicts; fitted exponent s in 2^{s b} across b.

## Pre-registered predictions
- P1: per-stage conflicts of STAGED grow as at least 2^{0.9 (b-j)} (no gain over exhaustive per stage).
- P2: SHADOW and ORDERED reduce conflicts by less than 2x against the B3 encoding at b >= 16.
- P3: all arms recover the correct k (verified by [k]G = Q).

## Falsifiers (a fired falsifier is a lead, not a failure; say so and stop)
- A staging or encoding whose TOTAL conflicts are below 2^{0.5 b} at b = 16 and 20 on two curves: a lead (report the exact encoding; no sub-rho claim).

## Decision rule
Closure of the k-first family if P1 and P2 hold; open lead if the falsifier fires; inconclusive if timeouts censor b = 20 on all arms.

## Cost and tools
Cost: Minutes of single-thread CPU per cell; under 1 GB RAM. · Tools: cadical, kissat, cryptominisat (installed); a Rust CNF emitter for the doubling chain.

## Lean obligation
`KFirstCnf.lean`: one step of the affine doubling/addition circuit over a field equals the affine formula (for `ZMod p` with `2` and `3` invertible); axioms audit; 0 sorry.

## Standing and rules
Every number is an unverified assertion tagged `[pcc:unverified]`; no `PCC-*` id is minted without a coordinate-input evaluator; data files over the policy threshold go to `isogeny-labs/artifacts` (S3 is not relied on); Rust only; cost unit charged in the same binary for candidate and reference (group ops, and field mul/inv separately); 1 thread, `taskset` off CPUs 0-3/32-35, < 4 GB RSS.
Retrospective/exploratory if protocol and results are first published together; every timeout and censored cell is retained.
