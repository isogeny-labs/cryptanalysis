# When can five or twelve forms serve every fiber?

Suppose exactly 37 of the 57 scaled singleton forms on the split F13 summation fibers have elementary degree ten. Of the 20 lower-degree forms, let K serve all eight large fibers and n serve exactly seven. Let F count forms serving all thirteen fibers. [pcc:unverified]

**Either extreme, F = 5 or F = 12, requires K = 4 and n = 15.** The four common supports must be 9, 15, 17 and either 8 or 19 in the [original enumeration](../multiset_twenty_20261214/README.md). These are necessary conditions. The [ledger](ledger.csv) gives the following outer bounds. Individual packs can have smaller intervals. [pcc:unverified]

| Common lows K | Seven-large lows n | Full selections F |
|---|---|---|
| 4 | 14 | 9–11 |
| 4 | 15 | 5–12 |
| 5 | 13 or 14 | 6–11 |

At either extreme, one low remains outside the four common and fifteen seven-large rows. The fifteen account for fifteen large misses. The remaining low accounts for at least two more, leaving one of the 18 misses to allocate. Either that low serves five large fibers and every degree-ten form serves eight, or it serves six and one degree-ten form serves seven while the others serve eight. This uses the [miss identity](../multiset_four_min_20261214/README.md). [pcc:unverified]

## Seven trees exclude ten triples

The [previous ledger](../multiset_four_min_20261214/ledger.csv) allowed 150 triples of common pack, n and F. Each [tree](trees.json) splits integer counts and applies the [joint price rule](../multiset_joint_counts_20261214/README.md) on the two arms. A negative excess rules out the triple even with all omitted memberships included in the available budget. The last column gives the maximum excess over the leaves in the corresponding integer units. [pcc:unverified]

| Common pack | n | F excluded | Leaves | Largest excess |
|---|---:|---:|---:|---:|
| 8, 9, 15, 17 | 14 | 8 | 72 | −15,884 |
| 9, 15, 17, 19 | 14 | 7 | 2 | −15,930 |
| 9, 15, 17, 19 | 14 | 8 | 51 | −15,887 |
| 9, 15, 17, 19 | 14 | 12 | 44 | −11,003 |
| Both packs below | 13 | 5 | 7 | −29,993 |
| Both packs below | 14 | 6 | 4 | −48,417 |
| Both packs below | 14 | 11 | 3 | −48,412 |

The last three trees apply to both {6, 9, 15, 17, 19} and {7, 9, 14, 17, 19}. The [exchange](../multiset_site93_20261214/README.md) preserves the exact set of occupied memberships. The [checker](test_full_interval.py) tests the disjoint unions, repeats each tree on the second pack, and requires the same leaf set and maximum excess. This saves 14 duplicate schedules. The four-support cases use the [price shift](../multiset_twelve_20261214/README.md) at the minimum count. The five-support cases use direct prices. [pcc:unverified]

The remaining 140 triples occupy 29 intervals across 19 packs. Grouping by n, F and the occupied common memberships gives 119 classes, including 21 with two triples each. The global minimum stays **37–39**. The [39-entry construction](../multiset_completion_20261214/README.md) retains minimum widths, exact regularity two, 15,005 equation terms and 26,196 coefficients overall. [pcc:unverified]

## Replay

Run `./replay.sh` for a recursive rebuild. Each batch of [integer schedules](charges.txt) is checked on all support streams. Five controls drop or duplicate a tree, change a common support, alter a full count and reverse a charge sign. Compare `lean FullInterval.lean` with [lean-axioms.txt](lean-axioms.txt). Lean checks the conditional arithmetic. The finite support and ledger checks run externally.
