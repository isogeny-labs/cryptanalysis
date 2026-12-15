# The minimum seven-fiber count forces support 15

Suppose exactly 37 of 57 scaled singleton forms on the thirteen split F13 summation fibers have degree ten. The other 20 have degree at most nine. Among these lows let K count forms serving all eight large fibers, n those serving exactly seven and r those serving at most six. The large fibers are 0, 1, 4, 5, 8, 10, 11 and 12. [pcc:unverified]

**At n = 22 − 2K the common lows must include support 15.** The [parent ledger](../multiset_joint_counts_20261214/ledger.csv) always requires exactly one of supports 14 and 15. Both contain sites 86, 115, 196 and 268. The fifth site is 93 for support 14 and 259 for support 15. These indices use the [common support enumeration](../multiset_twenty_20261214/README.md). [pcc:unverified]

| K | General n range | Necessary n with support 14 | Necessary r with support 14 |
|---:|---:|---:|---:|
| 4 | 14–15 | 15 | 1 |
| 5 | 12–14 | 13–14 | 1–2 |

Every large fiber skips a fixed number of entries at minimum width, for a total of 18 misses. The identity K + n + r = 20 and the inequality n + 2r ≤ 18 give n ≥ 22 − 2K. Equality requires all degree-ten forms to serve all eight large fibers and every one of the r remaining lows to serve exactly six. The [earlier exclusion](../multiset_low_misses_20261214/README.md) gives r ≥ 1. Eliminating the equality cases with support 14 gives the table. [pcc:unverified]

## Three excluded intervals

F counts forms serving all thirteen fibers. The following rows exhaust the parent intervals with support 14 at the minimum n. Each tree tests the entire interval. [pcc:unverified]

| Common supports | n | F | Leaves | Largest excess |
|---|---:|---:|---:|---:|
| 9, 14, 17, 19 | 14 | 8–11 | 84 | −1,383 |
| 7, 8, 9, 14, 17 | 12 | 8–10 | 18 | −7,058 |
| 7, 9, 14, 17, 19 | 12 | 8–11 | 50 | −2,018 |

The [new ledger](ledger.csv) retains all 19 packs. The number of intervals falls from 40 to 37 and the number of pack, n, F combinations falls from 206 to 195. These are necessary conditions. The global minimum remains **37–39**. The [39-entry construction](../multiset_completion_20261214/README.md) retains minimum widths, exact regularity two, 15,005 equation terms and 26,196 coefficients overall. [pcc:unverified]

## Replay

Run `./replay.sh` to verify [source hashes](parent.sha256), rebuild the determinant and interpolation data and replay the parent chain. The [checker](test_support14.py) extracts the three targets from the parent ledger and uses the [joint verifier](../multiset_joint_counts_20261214/test_joint.py) to check [integer schedules](charges.txt) on generic covers and explicit supports. [pcc:unverified]

For each [tree](trees.json), n is fixed, so its multiplier can have either sign. A split at q bounds a count by q on the left and below by q + 1 on the right. The multiplier is nonnegative on the left and nonpositive on the right. These products give upper bounds on the adjustments. Even allowing every omitted membership its nonnegative charge, the resulting budget falls short of the required low rewards on every leaf. Discovery used floating-point optimization. The replay uses integer arithmetic and rejects missing coverage, an altered n and a reversed sign. [pcc:unverified]

Compare `lean Support14.lean` with [lean-axioms.txt](lean-axioms.txt). Lean checks the count implications. Enumeration and finite price verification remain outside Lean. [pcc:unverified]
