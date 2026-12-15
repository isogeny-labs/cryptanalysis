# Two exclusions at 37 degree-ten entries

Consider 57 scaled singleton forms of elementary degree at most ten on the thirteen split F13 summation fibers. Suppose exactly 37 have degree ten. Of the other 20, four or five must serve all eight large fibers. The [previous test](../multiset_six_20261214/README.md) left just one pack using support 3, namely {3, 15, 16, 17, 19}. The [integer trees](trees.json) exclude that pack and the four-support pack {8, 14, 16, 17}. Support 3 refers to the entire common support numbered in the [original enumeration](../multiset_twenty_20261214/README.md). Site 3 itself remains mandatory through support 17. [pcc:unverified]

| Common low entries | Packs before | Packs remaining | Remaining membership classes |
|---:|---:|---:|---:|
| 4 | 16 | 15 | 15 |
| 5 | 21 | 20 | 18 |

The [remaining list](remaining.txt) contains 31 of the 32 regular choices from the previous test and four exceptions. In particular, if exactly four lows are common and three have supports 8, 14 and 17, the fourth must have support 0, 1 or 9. Each exception uses 9 and 17, either 8 or 19, and either the pair {6, 15} or {7, 14}. The two pairs occupy the same set of large memberships. None of the remaining cases is certified feasible. [pcc:unverified]

The minimum remains **37–39**. The [39-entry construction](../multiset_completion_20261214/README.md) uses minimum widths and has exact regularity two, 15,005 equation terms and 26,196 nonzero coefficients overall. The test changes no dictionary or decoder and gives no runtime improvement. [pcc:unverified]

## Where the stronger test applies

The large fibers are 0, 1, 4, 5, 8, 10, 11 and 12. A scope is the set of fibers selecting one entry. A site in a support supplies every selected fiber on which that site occurs. A membership is the pair of site and fiber. The [price rule](../multiset_forced_20261214/README.md) assigns a fee, prices on missed fibers, nonnegative prices on memberships and conditional adjustments on seven-large low rows. The integer upper budget includes even omitted memberships. A low row must earn one unit and a high row must earn zero. [pcc:unverified]

**Seven large fibers, degree ten.** Consider rows also serving fiber 7 and at least three of {2, 3, 6, 9}. There are 40 scopes. Eleven sites are common to the 37 parent packs. The [high checker](high.cpp) disallows any use of those sites that would repeat a large membership. It computes the cheapest disjoint cover of the remaining fibers with a two-bit record of the [heavy obligations](../multiset_deficit_20261214/README.md). Each step picks one uncovered fiber and tries every site supplying it without overlap. This lower bound ignores interpolation. [pcc:unverified]

If the minimum is negative, the checker follows every branch that could still finish below zero. When at most two of {2, 3, 6, 9} remain and all other selected fibers are covered, it tests the indicated sites on the covered fibers by restricted elimination. Any feasible polynomial must restrict to a feasible polynomial there. A forced zero therefore rules out the whole branch. The same test on complete covers rejects any surviving negative charge unless the support is impossible. Across the 58 schedules, 93 scope and schedule pairs required this search. It ran 7,782,299 restricted checks including repeated prefixes. [pcc:unverified]

**Six large fibers, degree at most nine.** For rows omitting fiber 7 and serving at most one other small fiber, the [low checker](low.cpp) first checks the base price on each of 3,362,532 projections. The four possible extra fibers share no sites with the large fibers. An extension replaces exactly one miss by one membership. Only 28 combinations of a projection, extension and schedule could violate the unit price. All failed restricted elimination. The parent streams cover the other small-fiber choices, including both same-pair extensions. [pcc:unverified]

## Certificate and replay

The retrospective search used linear programming to suggest splits and prices. Each split partitions an integer count at consecutive bounds. Every leaf of the [schedules](charges.txt) has negative residual after integer rounding. At a unit of 10,000,000, the largest residual is −15,664 over 16 leaves for {3, 15, 16, 17, 19} and −2,543 over 42 leaves for {8, 14, 16, 17}. Incomplete search trees contribute no exclusions. [pcc:unverified]

Run `./replay.sh` in this directory. It checks [parent hashes](parent.sha256), regenerates the determinant and evaluation data and runs the parent checks. Then [test_high.py](test_high.py) checks the integer tree, remaining classes, generic covers, inherited streams and both new projection tests. [SevenHigh.lean](SevenHigh.lean) proves the conditional implications for extension rejection, pruning by a lower bound and membership exclusion. The finite computations and their inputs remain outside Lean. Compare `lean SevenHigh.lean` with the [axiom output](lean-axioms.txt). [pcc:unverified]

The [negative controls](controls.py) change a split, reuse a leaf, change a conditional adjustment and a fee, and remove a surviving pack. They also require both compiled checkers to reject deliberately insufficient charges. [pcc:unverified]
