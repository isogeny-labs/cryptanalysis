# Experiment S3 — MaxSAT repair of partial relations (runs LEAD-SMOOTH-maxsat-partial-relations; no MaxSAT solver on the host)

**Lane:** SAT/SMT · **Status:** blocked · **Repository:** isogeny-labs/cryptanalysis · **Directory:** `research/prime_field_maxsat_residual_repair_20261217/`
**Origin:** third lead batch crypto research/prime_field_smoothness_leads_20261209: repair a residual into an exact relation; #2828 (L) showed 1-LP/2-LP partial relations are 21x more numerous than full relations but yield 0.001x-0.104x the rank per charged op.
**Depends on:** #2828 for instances and the LP harvester.

## Question
Given a target and a partial relation with one residual point, does a MaxSAT solver find a minimal set of factor-base swaps that makes the relation exact, more cheaply than a direct full-relation search?

## Mechanism
Soft clauses: one per candidate FB point ('point i is used'); hard clauses: the group-sum circuit constraint on the selected multiset (weight <= 4) with the target; the solver minimizes disagreement with the partial selection. Instances at p = 262147 and 1047297, m = 3, x-interval bases as in #2828.

## Instances (frozen before any measurement)
As #2828 (16-20 bits, 2000 targets per cell).
Ordinary non-special prime-order curves `y^2 = x^3 + 3x + b` (smallest `b`, `n != p`, `j != 0, 1728`) at the toy primes of the merged studies (`p in {1279, 2017, 3329, 8191, 12289, 65537, 262147}` as the cell needs); frozen `SEEDS.json` (experiment-seeds/v1) before any measurement; 10 seeds per cell unless stated; every arm compared on identical targets and factor bases.

## Arms
FULL-m3 (MITM) reference; MaxSAT repair from 1-LP partials; a Rust binary-search-over-cardinality SAT fallback (sorting-network counter) if no MaxSAT solver is installed.

## Metrics
rank gained per 10^6 charged ops including SAT-solver conflicts priced as field ops via a calibrated constant (state it).

## Pre-registered predictions
- P1: repair finds an exact relation for fewer than 2% of partials.
- P2: yield per charged op < 0.1x FULL.

## Falsifiers (a fired falsifier is a lead, not a failure; say so and stop)
- >= 1.2x FULL (the L9 close threshold).

## Decision rule
Closure of the MaxSAT-repair lead if P1/P2; else open lead.

## Cost and tools
Cost: Blocked until a MaxSAT solver exists; fallback hours. · Tools: BLOCKED: open-wbo, MaxHS or RC2 (none installed); optional Rust cardinality fallback.

## Lean obligation
`MaxsatRepair.lean`: the hard-constraint encoding is satisfiable exactly for multisets of FB points whose signed sum is the target (soundness and completeness of the selection encoding for weight <= 4).

## Standing and rules
Every number is an unverified assertion tagged `[pcc:unverified]`; no `PCC-*` id is minted without a coordinate-input evaluator; data files over the policy threshold go to `isogeny-labs/artifacts` (S3 is not relied on); Rust only; cost unit charged in the same binary for candidate and reference (group ops, and field mul/inv separately); 1 thread, `taskset` off CPUs 0-3/32-35, < 4 GB RSS.
Retrospective/exploratory if protocol and results are first published together; every timeout and censored cell is retained.
