# Common support 16 forces exactly one extra large miss

Suppose 37 of the 57 scaled singleton forms on the thirteen split F13 summation fibers have elementary degree ten. Of the 20 lower-degree forms, let K serve all eight large fibers, n serve exactly seven, and r serve six or fewer. Let F count entries serving all thirteen fibers. The K common supports use the [original numbering](../multiset_twenty_20261214/README.md). [pcc:unverified]

**If common support 16 occurs, either one degree-ten form misses one large fiber or one of the r lows serves exactly five large fibers.** In the first case all r lows serve six. In the second case all degree-ten forms serve eight and the other r − 1 lows serve six. [pcc:unverified]

To see this, let H be the number of large misses on degree-ten forms, and E the sum of the shortfalls from six selections among the r lows. The 18 large misses give n + 2r + H + E = 18. Substitution of r = 20 − K − n gives [pcc:unverified]

    H + E = n + 2K − 22.

The [new ledger](ledger.csv) allows support 16 only at (K, n) = (4, 15) or (5, 13). Both give H + E = 1. Every pack contains exactly one of supports 9 and 16. In particular, when K = 4 and n = 14 the pack must be {8, 9, 15, 17} or {9, 15, 17, 19}. [pcc:unverified]

## Exclusions from the previous ledger

The [previous ledger](../multiset_twelve_20261214/ledger.csv) contained 162 triples of pack, n and F in 31 intervals. The [twelve trees](trees.json) remove 12 triples including two complete intervals. The 150 surviving triples occupy 29 intervals across 19 packs. Grouping by occupied common memberships, n and F gives 126 classes. These are necessary conditions. [pcc:unverified]

| Common supports | n | F removed | Leaves in F order |
|---|---:|---|---|
| 8, 15, 16, 17 | 14 | 9, 10, 11 | 6, 22, 9 |
| 15, 16, 17, 19 | 14 | 8, 9, 10, 11 | 2, 12, 34, 33 |
| 8, 9, 15, 17 | 14 | 7, 12 | 11, 16 |
| 1, 8, 9, 15, 17 | 13 | 11 | 18 |
| 6, 8, 9, 15, 17 | 13 | 5 | 5 |
| 7, 8, 9, 14, 17 | 13 | 5 | 5 |

At K = 4 and n = 14 the entire miss budget is committed. All degree-ten forms serve eight large fibers and the remaining two lows serve six. This permits the [price shift](../multiset_twelve_20261214/README.md) with 16 lows outside the pack. Raising the price of each large miss and the seven-large adjustment by t and each low reward by 2t changes the residual budget by 18t + 14t − 16·2t = 0. The final [schedules](charges.txt) are checked on all inherited scopes. [pcc:unverified]

The three n = 13 tests use the ordinary [joint count rule](../multiset_joint_counts_20261214/README.md). The final two packs occupy identical memberships by the [common support exchange](../multiset_site93_20261214/README.md). Both are checked with their actual rows. Across all 173 leaves, the largest available budget minus required rewards is −3,555 in the corresponding integer units. The allowance for omitted memberships is included. [pcc:unverified]

The minimum remains **37–39**. The [39-entry construction](../multiset_completion_20261214/README.md) retains minimum widths, exact regularity two, 15,005 equation terms and 26,196 coefficients overall. [pcc:unverified]

## Replay

Run `./replay.sh` for the recursive rebuild. The [checker](test_four_min.py) assigns complete schedules to at most three workers. Each batch checks all streams. Five controls drop or duplicate a tree, alter a common support, change a full count and reverse a branch adjustment. Compare `lean FourMin.lean` with [lean-axioms.txt](lean-axioms.txt). Lean proves the conditional arithmetic implications. Support enumeration, interval reconstruction and pricing run externally.
