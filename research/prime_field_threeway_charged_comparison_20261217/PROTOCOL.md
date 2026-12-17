# Experiment THREEWAY — The three-way charged comparison on one frozen toy set: structural smoothness representation vs descent vs generic k-SUM oracle

**Lane:** new idea · **Status:** runnable · **Repository:** isogeny-labs/cryptanalysis · **Directory:** `research/prime_field_threeway_charged_comparison_20261217/`
**Origin:** Cross-lane assessment crypto research/cross_lane_lead_assessment_20261210 section C.1/D(a): three programmes converge on one missing primitive and 'have never been put head-to-head'.
**Depends on:** incumbents of #2794, #2795, #2828.

## Question
On one frozen toy set, which of the three families gives the cheapest exact decomposition per target, fully charged: (i) structural smoothness representations (the UFD/GJ/lattice family), (ii) descent/elliptic-quotient constructions (cover route where it applies), (iii) generic k-SUM (MITM)?

## Mechanism
Freeze 10 instances (ordinary prime-order, p = 100003, 131071, 262147); run the lab's best incumbent of each family with the common cold-cost ledger; record the cheapest family per instance.

## Instances (frozen before any measurement)
As listed.
Ordinary non-special prime-order curves `y^2 = x^3 + 3x + b` (smallest `b`, `n != p`, `j != 0, 1728`) at the toy primes of the merged studies (`p in {1279, 2017, 3329, 8191, 12289, 65537, 262147}` as the cell needs); frozen `SEEDS.json` (experiment-seeds/v1) before any measurement; 10 seeds per cell unless stated; every arm compared on identical targets and factor bases.

## Arms
three families; A/A copies.

## Metrics
C_cold per solved target; rank.

## Pre-registered predictions
- P1: generic k-SUM is cheapest on every ordinary instance; P2: descent applies (weak class) on 0 of 10.

## Falsifiers (a fired falsifier is a lead, not a failure; say so and stop)
- a structural or descent arm cheaper than k-SUM on >= 2 instances.

## Decision rule
Recorded ranking; no exponent claim.

## Cost and tools
Cost: <= 6 CPU-h. · Tools: Rust; msolve.

## Lean obligation
none (comparison); the ledger identities are accounting checks in tests.

## Standing and rules
Every number is an unverified assertion tagged `[pcc:unverified]`; no `PCC-*` id is minted without a coordinate-input evaluator; data files over the policy threshold go to `isogeny-labs/artifacts` (S3 is not relied on); Rust only; cost unit charged in the same binary for candidate and reference (group ops, and field mul/inv separately); 1 thread, `taskset` off CPUs 0-3/32-35, < 4 GB RSS.
Retrospective/exploratory if protocol and results are first published together; every timeout and censored cell is retained.
