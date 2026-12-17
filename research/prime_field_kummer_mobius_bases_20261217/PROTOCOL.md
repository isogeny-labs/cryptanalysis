# Experiment KUMMOB — Kummer-Mobius bases: a family of structured bases on one curve (Mobius-conjugated cosets with conjugated chains)

**Lane:** new idea · **Status:** runnable (after F2) · **Repository:** isogeny-labs/cryptanalysis · **Directory:** `research/prime_field_kummer_mobius_bases_20261217/`
**Origin:** #2827's section 8 shape-vs-algebra arm, promoted to a lead: the image of a Kummer coset under a Mobius map is not a multiplicative coset but keeps a conjugated squaring chain.
**Depends on:** #2983 (F2).

## Question
On one curve (p with 2^t | p-1), do several Mobius-conjugate bases give more independent relation rank per charged op than one coset, and does the conjugated chain keep the tower's first-Gröbner-basis advantage (F2's P4)?

## Mechanism
Four Mobius parameters; the conjugated chain presentation; m = 2 and 3 QRS systems; relation harvest with MITM; independent rank per 10^6 ops; msolve first-GB width per base.

## Instances (frozen before any measurement)
p = 786433, 5767169; |V| in {16, 32, 64}.
Ordinary non-special prime-order curves `y^2 = x^3 + 3x + b` (smallest `b`, `n != p`, `j != 0, 1728`) at the toy primes of the merged studies (`p in {1279, 2017, 3329, 8191, 12289, 65537, 262147}` as the cell needs); frozen `SEEDS.json` (experiment-seeds/v1) before any measurement; 10 seeds per cell unless stated; every arm compared on identical targets and factor bases.

## Arms
coset; four conjugates; random base.

## Metrics
rank gain per op; first-GB width.

## Pre-registered predictions
- P1: conjugates track the coset in width (F2 P4); P2: rank gain per op within 10 % across bases (no gain from diversity).

## Falsifiers (a fired falsifier is a lead, not a failure; say so and stop)
- a conjugate with >= 25 % fewer first-basis columns than the coset at three sizes.

## Decision rule
Closure or lead.

## Cost and tools
Cost: <= 3 CPU-h. · Tools: Rust; msolve.

## Lean obligation
shared with F2's `MobiusTower.lean`.

## Standing and rules
Every number is an unverified assertion tagged `[pcc:unverified]`; no `PCC-*` id is minted without a coordinate-input evaluator; data files over the policy threshold go to `isogeny-labs/artifacts` (S3 is not relied on); Rust only; cost unit charged in the same binary for candidate and reference (group ops, and field mul/inv separately); 1 thread, `taskset` off CPUs 0-3/32-35, < 4 GB RSS.
Retrospective/exploratory if protocol and results are first published together; every timeout and censored cell is retained.
