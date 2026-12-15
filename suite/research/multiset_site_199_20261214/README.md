# Site 199 is compulsory at 37 degree-ten entries

Suppose 37 of the 57 scaled singleton forms on the thirteen split F13 summation fibers have elementary degree ten, with the other 20 of degree at most nine. Then one of those 20 forms must select the triple **(0, 2, 6) on fiber 10** and serve all eight large fibers. Its elementary coordinates (8, 12, 0) give site 199 in the lexicographically sorted determinant table. It occurs only on fiber 10, so this membership cannot be omitted. [pcc:unverified]

The [previous 31 packs](../multiset_full_counts_20261214/remaining.txt) list possible combinations of low supports serving all eight large fibers. The indices refer to [the support enumeration](../multiset_twenty_20261214/README.md). Removing four packs leaves [27 candidates](remaining.txt) with 25 distinct unions of sites. Every survivor contains support 17, one each from {8, 19}, {9, 16} and {14, 15}, and at most one from {0, 1, 6, 7}. Both 9 and 16 contain site 199. The twelve compulsory sites are 3, 30, 67, 86, 115, 196, **199**, 211, 225, 268, 277 and 291. Packs of size five also require site 33. [pcc:unverified]

| Common supports | Previous packs | Remaining packs | Remaining pairs of pack and full selection count |
|---|---:|---:|---:|
| Four | 11 | 7 | 46 |
| Five | 20 | 20 | 104 |
| Total | 31 | 27 | 150 |

The pairs use the [previous necessary intervals](../multiset_full_counts_20261214/bounds.csv). Feasibility remains open. The minimum stays **37–39**. The [construction with 39](../multiset_completion_20261214/README.md) retains minimum widths, exact regularity two, 15,005 equation terms and 26,196 total coefficients. [pcc:unverified]

## One tree for four exclusions

For each i in {0, 1} and j in {8, 19}, remove the four prescribed common supports {i, j, 15, 17}. There must still be 16 low forms among 53 entries. Each [price schedule](charges.txt) requires a charge of at least 10,000,000 for each remaining low form and at least zero for any other entry. Membership prices are nonnegative, so allowing the full budget for omitted points is safe. The restricted checks use only the eleven sites shared by the original 31 packs. In particular they allow site 199. [pcc:unverified]

The [tree](tree.json) uses the [integer splits](../multiset_forced_20261214/README.md) on counts of low forms serving seven large fibers. The root asks whether any such form misses fiber 0 and selects fiber 6. For a count N split at q, the left branch has N ≤ q and adds a nonnegative adjustment x per counted form. The right branch has N ≥ q+1 and x ≤ 0. Thus the budget increases by at most xq or x(q+1), respectively. Summing all charges at a leaf requires a nonnegative residual after subtracting 16 rewards. The largest residual among 17 leaves is **−7,665** when j is 8 and **−7,666** when j is 19, for either i. Every branch contradicts feasibility. [pcc:unverified]

## Replay

Run `./replay.sh` to check [input hashes](parent.sha256), regenerate the parent data and replay through [the full selection bounds](../multiset_full_counts_20261214/README.md). [test_site.py](test_site.py) recomputes the determinant domains, verifies all 17 schedules in integer arithmetic and derives the new intersection. The high checker made 2,964,180 restricted checks for 47 negative minima. The low checker scanned 3,362,532 projections. The schedules came from a retrospective floating-point search. Replay requires no optimizer. [pcc:unverified]

[Controls](controls.py) corrupt a branch threshold, a leaf, an adjustment sign and a support. [Site199.lean](Site199.lean) checks both endpoint inequalities and the capacity implication. Compare `lean Site199.lean` with [lean-axioms.txt](lean-axioms.txt). The enumeration and price verification remain outside Lean. [pcc:unverified]
