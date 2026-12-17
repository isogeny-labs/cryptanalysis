# Experiment GRAEFFE-FILTER — Graeffe numeric membership as a pre-filter in algebraic decomposition (depends on #2884)

**Lane:** new idea · **Status:** runnable (after X) · **Repository:** isogeny-labs/cryptanalysis · **Directory:** `research/prime_field_graeffe_sieve_filter_20261217/`
**Origin:** #2884 (X): G^t(C) = (x - c)^m decides membership of all roots of C in a tower base in O(t m^2) field ops.
**Depends on:** #2884, #2794.

## Question
Does testing candidate section parameters with the Graeffe membership test (no root-finding) before the full m = 3 solve cut the charged cost per relation of the QRS/QRS-Split solver of #2794?

## Mechanism
In the split branches of #2794, candidates for the factor C_+ (degree k) are produced before root recovery; apply the Graeffe test at depth t-1 to each candidate quotient polynomial; count ops saved (root-finding avoided) vs added.

## Instances (frozen before any measurement)
The #2794 cells at m = 3, t in {4, 5}.
Ordinary non-special prime-order curves `y^2 = x^3 + 3x + b` (smallest `b`, `n != p`, `j != 0, 1728`) at the toy primes of the merged studies (`p in {1279, 2017, 3329, 8191, 12289, 65537, 262147}` as the cell needs); frozen `SEEDS.json` (experiment-seeds/v1) before any measurement; 10 seeds per cell unless stated; every arm compared on identical targets and factor bases.

## Arms
with and without the filter.

## Metrics
charged field ops per target; relations unchanged (bijection).

## Pre-registered predictions
- P1: relations identical; P2: ops per target fall by >= 20 %.

## Falsifiers (a fired falsifier is a lead, not a failure; say so and stop)
- no saving (< 5 %): the root-finding share is too small.

## Decision rule
Component result.

## Cost and tools
Cost: < 2 CPU-h. · Tools: Rust; msolve.

## Lean obligation
Graeffe identity of #2884 (reuse).

## Standing and rules
Every number is an unverified assertion tagged `[pcc:unverified]`; no `PCC-*` id is minted without a coordinate-input evaluator; data files over the policy threshold go to `isogeny-labs/artifacts` (S3 is not relied on); Rust only; cost unit charged in the same binary for candidate and reference (group ops, and field mul/inv separately); 1 thread, `taskset` off CPUs 0-3/32-35, < 4 GB RSS.
Retrospective/exploratory if protocol and results are first published together; every timeout and censored cell is retained.
