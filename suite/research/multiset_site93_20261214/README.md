# Which common sites can occur at the minimum count?

Suppose 37 of the 57 scaled singleton forms on the split F13 summation fibers have elementary degree ten. Of the other 20 forms, let K serve all eight large fibers and n serve exactly seven. Call the K forms common lows. The 18 available misses on large fibers imply n ≥ 22 − 2K. [pcc:unverified]

**At equality the common lows use site 259 and leave site 93 free.** In particular, if K = 5 and n = 12, the common supports must be 9, 15, 17, one of 0 and 1, and one of 8 and 19. At least nine entries must then serve all thirteen fibers. Site 93 can still be used outside the common lows. Indices follow the [common support list](../multiset_twenty_20261214/README.md). [pcc:unverified]

## Exchanging two supports

The [earlier test](../multiset_support14_20261214/README.md) forces common support 15 at equality. That support contains 259. Support 6 can still bring in site 93. To handle this case, observe how the last site moves between two common rows. [pcc:unverified]

| Supports | Fixed sites of first row | First extra site | Fixed sites of second row | Second extra site |
|---|---|---:|---|---:|
| 6 and 15 | 1, 33, 131, 186 | 93 | 86, 115, 196, 268 | 259 |
| 7 and 14 | 1, 33, 131, 186 | 259 | 86, 115, 196, 268 | 93 |

Both pairs are disjoint within the pair and occupy exactly the same large memberships. No common row has a small extension. Replacing the pair therefore preserves the total fees, missed selections and membership charges deducted from every budget. Neither row contributes to the seven-large counters or to the full count F. The [checker](test_site93.py) replays the 18 and 50 leaves of the two earlier trees with supports 6 and 15 substituted. This removes the entire n = 12 interval for each of the two packs containing 6, covering seven triples. [pcc:unverified]

## Five further exclusions

The [joint price rule](../multiset_joint_counts_20261214/README.md) applies independently at each fixed n and F. The [trees](trees.json) use 25 [integer schedules](charges.txt). The largest excess is the most favorable budget after deducting all required rewards, including an allowance for omitted memberships. A negative value excludes the triple. [pcc:unverified]

| Common supports | n | F excluded | Leaves | Largest excess |
|---|---:|---:|---:|---:|
| 0, 8, 9, 15, 17 | 14 | 8 | 3 | −6,402 |
| 0, 8, 9, 15, 17 | 14 | 11 | 2 | −48,428 |
| 1, 8, 9, 15, 17 | 13 | 6 | 15 | −12,324 |
| 8, 15, 16, 17 | 14 | 8 | 2 | −43,183 |
| 8, 15, 16, 17 | 15 | 5 | 3 | −28,153 |

For either choice of 0 or 1 alongside 8, 9, 15 and 17, both n = 12 and n = 14 now require F = 9 or 10. The [ledger](ledger.csv) reduces the [previous 185 triples](../multiset_joint_endpoints_20261214/ledger.csv) to 173 in 35 intervals across 19 packs. Survival gives only necessary conditions. The minimum remains **37–39**. The [39-entry construction](../multiset_completion_20261214/README.md) retains minimum widths, exact regularity two, 15,005 equation terms and 26,196 coefficients overall. [pcc:unverified]

Run `./replay.sh` to rebuild the parent chain and check the new prices. The controls change the exchanged support, drop or duplicate a tree, change a full count and reverse a charge sign. Compare `lean Site93.lean` with [lean-axioms.txt](lean-axioms.txt). Lean checks the conditional arithmetic. The finite support checks and ledger reconstruction run in the external verifier.
