# Four or five common low entries are necessary at 37

Consider 57 scaled singleton forms of elementary degree at most ten on the thirteen split F13 summation fibers. Suppose 37 have degree ten. Of the other 20, **four or five must serve all eight large fibers**. Call those K entries common lows. The large fibers are 0, 1, 4, 5, 8, 10, 11 and 12. [pcc:unverified]

Three distinct common lows must have the following supports, numbered as in the [parent enumeration](../multiset_twenty_20261214/README.md). In particular eleven sites occur in every remaining pack. The third row forces sites 86, 115, 196 and 268 to occur together. [pcc:unverified]

| Support | Required sites | Additional sites |
|---|---|---|
| 17 | 3, 30, 211, 225, 277 | none |
| 8 or 19 | 67, 291 | {57, 154} or {235, 265} |
| 14 or 15 | 86, 115, 196, 268 | 93 or 259 |

The minimum number of degree-ten entries remains **37–39**. The [39-entry construction](../multiset_completion_20261214/README.md) retains minimum widths, exact regularity two, 15,005 equation terms and 26,196 nonzero coefficients overall. These new conditions on the lower endpoint do not imply feasibility or a runtime improvement. [pcc:unverified]

## Pack counts

Of the 472 packs considered before [#2897](../multiset_joint_20261214/README.md), 50 reached this test. The [remaining list](remaining.txt) has 37 packs in 35 classes. Two packs of the same size with the same union of large sites use identical memberships, fees and small-fiber misses. The replay tests both packs even when one proof covers the whole class. [pcc:unverified]

| K | Before | Open | Classes | Necessary number of lows serving exactly seven large fibers |
|---:|---:|---:|---:|---:|
| 3 | 2 | 0 | 0 | |
| 4 | 24 | 16 | 16 | 14–16 |
| 5 | 24 | 21 | 19 | 12–15 |

The large fibers allow 18 total misses. If n low entries serve exactly seven large fibers, the noncommon lows use at least n + 2(20−K−n) misses. Together with n ≤ 20−K this gives the last column. [pcc:unverified]

The remaining list has a simple description. Choose one of 8 or 19, one of 14 or 15, and support 17. For each of the four resulting triples, all four choices of a single additional support from {0, 1, 9, 16} remain open at K four. At K five, choosing one from {0, 1} and one from {9, 16} gives four more packs per triple. These choices account for 32 packs. [pcc:unverified]

The other five packs have K five. One is {3, 15, 16, 17, 19}. The other four combine 9 and 17 with either 8 or 19 and one of the pairs {6, 15} or {7, 14}. Exchanging sites 93 and 259 preserves the union for these two pairs. [pcc:unverified]

## Checking all extensions of a six-fiber selection

The [price rule](../multiset_forced_20261214/README.md) charges a fee, a price for each missed fiber, and nonnegative prices on selected site-fiber memberships. At most one entry may consume any membership. Including the omitted memberships in the budget therefore gives an upper bound even when a site is split across entries. The parent checks seven-large lows and explicit high entries. Generic covers still have to earn a nonnegative charge, and those missing three or more large fibers must reach the low price when applicable. The new step checks the low price on exactly six large fibers as follows. [pcc:unverified]

* Rows selecting fiber 7 are checked in the inherited pair and base streams. Those skipping 7 and selecting from both {2, 9} and {3, 6} are checked in the inherited mixed streams. [pcc:unverified]
* All other rows project onto the 3,362,532 degree-nine supports of six large fibers. Restriction preserves the nonzero values required on the retained fibers. The heavy-site conditions also persist because they involve only large fibers. The four remaining small fibers have no sites in common with the large fibers. [pcc:unverified]
* For zero or one additional selection take the minimum of zero and all differences between a small-fiber membership price and the corresponding miss price, over fibers 2, 3, 6 and 9. Add this minimum to the fee on every projected row. Selecting a small fiber can only replace its miss by a membership worth at least that difference more. This check even allows incompatible extensions. [pcc:unverified]
* For two additional selections only the entire pair {2, 9} or {3, 6} remains. The [enumerator](extensions.cpp) tries each first site and rejects any prefix with a forced zero height. If the site lies on both fibers, it supplies both selections. Otherwise the second site must avoid the first fiber. The full restricted linear test leaves 142,210 and 20,238 extensions respectively. The checker tests their exact charges. [pcc:unverified]

## Integer certificates

The [trees](trees.json) and [125 schedules](charges.txt) use the parent format. Each split concerns an integral count of seven-large lows. The two arms cover counts at most q and at least q+1. The table gives the largest residual over the leaves in integer units, with a low-row requirement of 10,000,000. Negative residuals throughout exclude the pack. [pcc:unverified]

| Excluded pack or pair | Leaves | Largest residual |
|---|---:|---:|
| {8, 15, 17} | 7 | −45,724 |
| {15, 17, 19} | 29 | −8,530 |
| {7, 9, 17, 19} | 16 | −10,711 |
| {3, 8, 15, 17} | 3 | −45,500 |
| {3, 14, 17, 19} | 1 | −51,248 |
| {3, 15, 17, 19} | 5 | −48,378 |
| {6, 8, 15, 17} and {7, 8, 14, 17} | 14 | −3,239 |
| {3, 8, 14, 16, 17} | 1 | −51,546 |
| {3, 14, 16, 17, 19} | 2 | −6,281 |
| {6, 15, 17, 19} and {7, 14, 17, 19} | 33 | −38,411 |
| {3, 8, 15, 16, 17} | 14 | −7,961 |

The first two triples and the exception {7, 9, 17, 19} were identified in follow-up work on #2897. Discovery used linear programming with adaptive splits. A truncated search contributes no exclusion. Replay uses only the integer schedules and regenerated row sets. [pcc:unverified]

## Replay and proof coverage

Run `./replay.sh` here. It verifies parent input hashes, reruns the determinant and linear-algebra calculations, generates both paired extensions and executes [test_six.py](test_six.py). The [Lean file](Six.lean) proves the bound after replacing one miss, the partition of the four small selections and the seven-large count conditional on excluding K three. Compare `lean Six.lean` with the [axiom audit](lean-axioms.txt). The formalization is partial. The finite enumeration, residual checks and identification of the remaining supports are outside Lean. [pcc:unverified]
