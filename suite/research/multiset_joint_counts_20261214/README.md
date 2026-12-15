# Joint selection counts exclude eight common packs at 37

Suppose 37 of 57 scaled singleton forms on the thirteen split F13 summation fibers have elementary degree ten. The other 20 have degree at most nine. Call these forms lows. The common pack P lists the lows serving all eight large fibers, using the [earlier numbering](../multiset_twenty_20261214/README.md). Let n count lows serving exactly seven large fibers and F count entries serving all thirteen fibers. [pcc:unverified]

**A five-support pack cannot contain both 14 and 16.** This removes all four choices {i, j, 14, 16, 17} with i in {0, 1} and j in {8, 19}. The packs {i, 8, 9, 14, 17} and {i, 8, 15, 16, 17} are also excluded for i in {0, 1}. In a five-support pack containing 16, both 15 and 19 are now compulsory and n = 13. In fact, every five-support pack containing 0 or 1 must have n = 13 unless both 9 and 15 occur. See the [surviving packs](remaining.txt) and [inclusive F intervals](ledger.csv). [pcc:unverified]

| Stage | Packs | P,n pairs | P,n,F triples |
|---|---:|---:|---:|
| Parent bounds | 27 | 74 | 404 |
| Joint inequalities | 27 | 57 | 256 |
| Conditional splits | 19 | 40 | 206 |

The projection onto P,F falls from 150 pairs to 117. Surviving counts are necessary conditions. The minimum is still **37–39**. The [39-entry construction](../multiset_completion_20261214/README.md) retains minimum widths, exact regularity two, 15,005 equation terms and 26,196 coefficients overall. [pcc:unverified]

## How the counts interact

For each pack of size K, intersect the [parent restriction](../multiset_low_misses_20261214/README.md) 22 − 2K ≤ n ≤ 19 − K with the [earlier F bounds](../multiset_full_counts_20261214/bounds.csv) by testing every integer pair. Remove the K common lows at their exact costs. These lows have no small-fiber extensions. The residual g includes the remaining fees, misses and available membership charges, less the rewards owed to 20 − K lows. Nonnegative site charges allow the omitted memberships to stay in the budget. [pcc:unverified]

The first 30 [schedules](charges.txt) add x per seven-large low and y per full entry, with y equal to ±1,000,000. An admissible pair must satisfy **g + xn + yF ≥ 0** for every schedule. The stream parameter 5 checks all scopes for either pack size. The actual pack size enters the residual through the removed rows. On each of the four five-support packs containing 14 and 16 this leaves only n = 13 and F in {7, 8, 9}. [pcc:unverified]

Nine [trees](trees.json) fix n and split on other integer counts. The known count permits either sign for x. At a split q, the left branch uses a nonnegative adjustment with upper bound q and the right uses a nonpositive adjustment with lower bound q + 1. The [counter definitions](../multiset_low_misses_20261214/README.md) include the full count. Every leaf gives a strictly negative upper bound on the excess. When two packs share a tree, replay recomputes each residual. [pcc:unverified]

| Pack pattern, i in {0, 1} | n | Leaves | Largest excess |
|---|---:|---:|---:|
| i, 14, 16, 17, 19 | 13 | 16 | −14,303 |
| i, 8, 14, 16, 17 | 13 | 8 | −48,395 |
| i, 8, 9, 14, 17 | 13 | 77 | −1,822 |
| i, 8, 15, 16, 17 | 13 | 31 | −1,191 |
| 8, 9, 14, 17 | 14 | 32 | −2,036 |
| i, 9, 14, 17, 19 | 12 | 2 | −43,626 |
| i, 9, 14, 17, 19 | 14 | 3 | −18,966 |
| i, 8, 15, 16, 17 | 14 | 2 | −48,401 |
| i, 15, 16, 17, 19 | 14 | 10 | −33,309 |

The initial 77-leaf candidate failed on scope 3895 at leaf `13-8-111110`. The search omitted rows colliding with prescribed memberships. For this tree the replay schedules charge one billion on each prescribed large membership shared by both target packs from supports 8, 9, 14 and 17. These memberships are removed from the residual. The failed leaf also uses a fourfold smaller reward with rounded-up charges. Replay rechecks the actual integers, including colliding rows. [pcc:unverified]

## Replay

Run `./replay.sh` to check [parent hashes](parent.sha256), regenerate determinant and interpolation inputs and rerun the parent chain. The [integer verifier](test_joint.py) checks all 211 schedules on generic covers, 113,871 seven-large low supports, six-large extensions, restricted high supports and explicit streams. Only scope 8191 gets the full adjustment. Five [controls](controls.py) test coverage, event syntax, scale and both sign directions. Discovery used floating-point optimization retrospectively. [pcc:unverified]

Compare `lean JointCounts.lean` with [lean-axioms.txt](lean-axioms.txt). [Lean](JointCounts.lean) proves the two rounding implications and the budget implication for a known contribution. Finite enumeration and support verification remain outside Lean. [pcc:unverified]
