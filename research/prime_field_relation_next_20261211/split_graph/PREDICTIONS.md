# Frozen predictions: degree-preserving four-branch sharing

Frozen before any build, test, or experiment run on 2026-12-11. All outcomes and predictions are `[pcc:unverified]`.

## Hypothesis

For each frozen base/target group, the first two saved secant generators `g1,g2` are identical in all four original sign branches. Computing their complete DRL F4 normal forms once, then completing each original branch from that common basis without multiplying either ordinate equation by another, will remove repeated work while preserving each branch's exact root set. Caching secant-line reconstruction and group replay by the full root `(x,z,m)` is valid only after target, curve, oriented interpolant, and signed-base equality have been checked across the four branches.

## Predictions

1. **Correctness.** Every degree-preserving branch will return exactly its frozen historical root set, or the affected run will be invalid. Every returned root will satisfy all original branch generators; every witness will group-replay; the union will have the same ordered relation-set digest, exact RREF rank, recovered logs, and scalar replay as dense, original four-branch, and the prior sign-blind product arm. All 26 historical cap extraction controls will complete without modifying their historical records. `[pcc:unverified]`
2. **Common-work reduction.** The degree-preserving arm will cost less than the original four-branch arm on the candidate geometry because the common `g1,g2` F4 work is charged once rather than four times. The size of the reduction is not predicted.
3. **Dense discriminator.** The degree-preserving candidate total, including shared setup, common-basis construction, four branch completions, all misses, original-generator verification, witness work after cache hits, RREF and recovery, will be strictly below same-base dense at F83/d3 and F101/d4 and will remain strictly below dense at F127/d5. This is a prediction, not a relaxed acceptance rule.
4. **Secant cache.** Duplicate full roots across sign branches are not presumed to occur. A zero cache-hit count is a valid outcome and no secant-work saving is predicted from degeneracy.
5. **Prior product arm.** Recomputed dense, original-four-branch, and sign-blind product totals will match the frozen r3 counters exactly. The F127 requirement is strict improvement over dense, not a requirement to match or exceed the prior product arm's 887,802-operation margin.

## Falsification and obstruction record

The candidate fails if any correctness condition fails, if the common basis or a branch completion is undetermined, or if its charged candidate total is not strictly below dense at every one of F83/d3, F101/d4, and F127/d5. In that event, report the exact failing cells and stage counters. Retain the scoped quotient-expansion obstruction for the old product arm and identify any new common-basis/completion overhead separately. Do not infer impossibility, scaling, wall-time improvement, or higher-arity behavior. `[pcc:unverified]`

## Controls and limits

The fixed F17 fixture is diagnostic only. Low-x and hash-x are reported separately and never pooled with candidate. The same frozen public inputs, deterministic shifts, DRL order, pair cap 32, FGLM cap 256, one worker, memory limit, and exact field-operation accounting apply to every arm. No new targets, random streams, paid cloud, GPU run, coordinate-cube search, pair-table recovery, higher arity, or PCC claim is permitted.
