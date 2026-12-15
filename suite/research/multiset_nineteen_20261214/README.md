# A forced site at 37 degree-ten entries

On the thirteen split F13 fibers, a minimum-width dictionary of 57 scaled singleton forms of elementary degree at most ten with exactly 37 degree-ten entries must use **(12, 11, 1)** in one degree-at-most-nine entry selected on every large fiber. This site has index 291 in lexicographic elementary coordinates. It lies on fibers 1 and 5, so both must select that same entry there. Only common supports 8, 18 and 19 contain it. [pcc:unverified]

The [lower bound](../multiset_deficit_20261214/README.md) and [39-entry construction](../multiset_completion_20261214/README.md) still give **37–39**. The construction retains minimum widths, regularity two, 15,005 equation terms and 26,196 coefficients including the forward map and decoder. This work changes the search space. It supplies no new dictionary or runtime claim. [pcc:unverified]

## Cases left

Call a form low when its elementary degree is at most nine. A common low form is selected on all eight large fibers, with indices 0, 1, 4, 5, 8, 10, 11 and 12. Let K count common low forms and F count forms selected on all thirteen fibers. At 20 lows the [previous restrictions](../multiset_twenty_20261214/README.md) give K between three and five. The common supports are numbered from zero in the regenerated 7475 file. They have no small extensions. Each pack consists of K disjoint common supports. [pcc:unverified]

| K | Disjoint packs | Excluded here | Left | Necessary sites among common lows |
|---:|---:|---:|---:|---|
| 3 | 222 | 189 | 33 | 291 and 67 |
| 4 | 194 | 99 | 95 | 291 |
| 5 | 56 | 26 | 30 | 291 and 67, plus all of support 17 |

The [pack ledger](packs.csv) gives all 472 packs, their individual F intervals and the first excluding schedule where applicable. At K three or five, site 67 is (3, 1, 8) on fibers 4 and 11. At K five, support 17 is {3, 30, 211, 225, 277}. The 158 surviving packs satisfy necessary tests only. [pcc:unverified]

With 19 lows and K one, all 18 large misses go to the other 18 lows. All 38 high forms therefore serve every large fiber. The [lower](min1.txt) and [upper](max1.txt) schedules require **2 ≤ F ≤ 14**, with tighter intervals for some common supports. This case has 20 rows in the ledger, separate from the 472 above. K greater than one remains open at 19 lows. [pcc:unverified]

## Removing the prescribed rows

Use the additive prices of #2889. A remaining row pays a fee, the prices of its missed fibers, and the price of every indicated site-fiber membership. A row serving all thirteen fibers adds a signed amount b. Each adjusted charge must reach u for a low row and zero otherwise. [pcc:unverified]

For a prescribed pack of size K, take 57−K fees. For each fiber of size n take 58−n missed-fiber charges, subtracting K copies on each small fiber. Include all membership prices except the exact memberships of the prescribed rows. Call this budget B. Membership prices are nonnegative, so including omitted memberships is safe. Splitting a site across several rows never charges a membership twice. No remaining low row is common. Thus the common surcharge gamma cancels completely, including the deliberately large padding used to pass the parent checker on removed rows. [pcc:unverified]

For q low forms in total, the residual inequality is

    0 ≤ B − (q−K)u + bF.

Each cut file uses b zero. A negative right side rules out the whole pack. For signed bounds use b equal to plus or minus one million and round inward. The parent checker label 2 selects the no-extra-miss case used here for q = 19, K = 1. Its generic checks only need high rows with zero large misses. Label 3 allows at most two large misses per row. Labels 4 and 5 cover all scopes, so their cuts also apply to smaller K at q = 20. Only the row inequalities of the parent checker are reused. The new checker recomputes B directly. [pcc:unverified]

## Reproduction and proof map

Run `./replay.sh`. The script pins and reruns #2889, including the determinant inputs, support enumeration and signed prices. Then [test_nineteen.py](test_nineteen.py) checks the extra integer tables in batches, regenerates every ledger row and checks the forced memberships. The optimizer used a linear program minimizing weighted sums of pack residuals floored at −0.004, then repriced the survivors. The files preserve the integer certificates. No optimizer or floating-point tolerance is needed to check them. The forced-site observation was made after inspecting survivors. [pcc:unverified]

Run `lean Nineteen.lean` in this directory. [Nineteen.remaining](Nineteen.lean) sums the assumed row inequalities. Nineteen.residual subtracts a prescribed charge under the assumed total budget and remaining count. Nineteen.exclude proves the strict deficit rule and Nineteen.interval proves signed rounding. The bridge from the determinant fibers to these hypotheses, the finite prices and the survivor intersection remain outside Lean. The [axiom audit](lean-axioms.txt) lists propext, Classical.choice and Quot.sound. [pcc:unverified]
