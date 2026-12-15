# Six to eleven full selections

Suppose 37 of the 57 scaled singleton forms on the thirteen split F13 summation fibers have elementary degree ten. **At least six and at most eleven forms serve all thirteen fibers.** This narrows the [previous count](../multiset_full_interval_20261214/README.md) by one at each end. Existence at 37 remains open. [pcc:unverified]

## Who misses the last large fiber?

There are 20 forms of degree at most nine. Let K of them serve all eight large fibers, n serve exactly seven and r = 20 − K − n serve six or fewer. Let H count large misses by degree-ten forms. Let E count misses beyond the first two for each of the r remaining lower-degree forms. The [large-fiber budget](../multiset_four_min_20261214/README.md) gives n + 2r + H + E = 18. [pcc:unverified]

At five or twelve full selections the previous ledger requires K = 4 and n = 15. Thus r = 1 and H + E = 1. Each pack needs two separate certificates. The same calculation applies to any other pack with K = 4 and n = 15. [pcc:unverified]

| Case | Degree-ten forms | Remaining lower-degree form |
|---|---|---|
| H | One serves seven large fibers, 36 serve eight | Serves six |
| E | All 37 serve eight large fibers | Serves five |

The [verifier](test_one_miss.py) always checks degree-ten forms serving eight large fibers and the explicit lists for lower degrees serving seven or six. Case H also checks degree-ten forms serving seven, including the 40 explicit scopes. Case E requires a full unit of charge for every lower-degree form serving five. The generic cover recursion minimizes the cost in each component over disjoint covers with a heavy membership. It relaxes the support condition, so a lower bound holds for every admissible cover. The check on forms serving six is redundant in case E. [pcc:unverified]

## Integer exclusions

Each leaf applies the [joint price inequality](../multiset_joint_counts_20261214/README.md) with exact counts n and F, where F counts full selections. Each tree split prices an integer count on both sides of a threshold with opposite sign restrictions. The maximum excess in each tree is strictly negative, even allowing the unused memberships in the price budget. Support numbers follow the [common support enumeration](../multiset_twenty_20261214/README.md). [pcc:unverified]

| Common supports | n | F | H leaves | H maximum | E leaves | E maximum |
|---|---:|---:|---:|---:|---:|---:|
| 8, 9, 15, 17 | 15 | 5 | 1 | −58,150 | 21 | −48,353 |
| 8, 9, 15, 17 | 15 | 12 | 13 | −16,978 | 1 | −48,414 |
| 9, 15, 17, 19 | 15 | 5 | 1 | −50,387 | 2 | −48,380 |
| 9, 15, 17, 19 | 15 | 12 | 37 | −11,952 | 2 | −48,406 |

For the pack containing both 14 and 16, the same split also excludes seven full selections. Case H needs one leaf with excess −60,541 and case E needs 14 with maximum excess −48,363. [pcc:unverified]

Six more trees use the unrestricted verifier. For the pack consisting of i, 9, 15, 17 and 19, the following entries give leaf count and maximum excess. [pcc:unverified]

| n | F | i = 0 | i = 1 |
|---|---:|---:|---:|
| 13 | 6 | 4, −27,751 | 3, −48,412 |
| 14 | 8 | 2, −48,409 | 3, −48,415 |
| 14 | 11 | 3, −48,477 | 2, −48,442 |

Six further unrestricted checks narrow the intervals for five more packs. In particular, the pack containing both 14 and 16 now requires eight or nine full selections. [pcc:unverified]

| Common supports | n | F | Leaves | Maximum excess |
|---|---:|---:|---:|---:|
| 0, 15, 16, 17, 19 | 13 | 7 | 4 | −48,425 |
| 1, 15, 16, 17, 19 | 13 | 7 | 4 | −40,309 |
| 14, 16, 17, 19 | 15 | 6 | 2 | −48,403 |
| 14, 16, 17, 19 | 15 | 10 | 7 | −48,386 |
| 8, 9, 14, 17 | 15 | 11 | 4 | −33,316 |
| 9, 14, 17, 19 | 15 | 6 | 7 | −40,459 |

The [ledger](ledger.csv) retains 123 of 140 triples of pack, n and F. Grouping by occupied large memberships and both counts leaves 102 classes. Every interval is reconstructed from the surviving triples. [pcc:unverified]

## Replay

Run `./replay.sh` to rebuild the parent and check all 138 integer schedules. Five controls reject missing and duplicate triples, a missing branch, an altered seven-fiber count and an inverted charge sign. Run `lean OneMiss.lean` for the arithmetic implications. Lean takes the exclusions as hypotheses. The Python and inherited stream checks establish the finite exclusions. [pcc:unverified]
