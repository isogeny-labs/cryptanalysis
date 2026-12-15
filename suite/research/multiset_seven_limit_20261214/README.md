# Only two packs remain if every low serves at least seven large fibers

Consider 57 scaled singleton forms on the thirteen split F13 summation fibers, with 37 of elementary degree ten and 20 of degree at most nine. Call the latter **low**. The eight large fibers have indices 0, 1, 4, 5, 8, 10, 11 and 12. If every low serves at least seven large fibers, four must serve all eight. Their supports must include **9, 15 and 17** and exactly one of 8 and 19 in the [original numbering](../multiset_twenty_20261214/README.md). The other 16 lows each serve exactly seven large fibers. [pcc:unverified]

| Pack of common low supports | Necessary number of entries serving all thirteen fibers |
|---|---:|
| {8, 9, 15, 17} | 7–11 |
| {9, 15, 17, 19} | 8–11 |

These are nine candidate pairs of pack and count. For each of the other 25 [parent packs](../multiset_site_199_20261214/remaining.txt), some low must skip at least two large fibers. All 27 packs remain open without the extra hypothesis. The minimum stays **37–39**. The [39-entry construction](../multiset_completion_20261214/README.md) keeps minimum widths, regularity two, 15,005 equation terms and 26,196 total coefficients. [pcc:unverified]

## Counting misses

Let K count common lows serving all eight large fibers and n count lows serving exactly seven. There are 18 missed selections across the large fibers. The 20−K−n other lows each miss at least two, giving 22−2K ≤ n ≤ 20−K. At the upper endpoint the degree-ten entries account for exactly 18−n misses. In either surviving case this is two. A missed selection is a form skipped by a fiber. The one omitted site on each fiber is accounted for separately in the membership budget. [pcc:unverified]

## Excluding the upper endpoint

Start each [integer tree](trees.json) with the bound n ≥ 20−K. The [previous proof](../multiset_site_199_20261214/README.md) justifies the remaining count splits. After removing the K common lows, each schedule assigns a fee per remaining entry, prices for missed selections and nonnegative prices on used memberships. Adjustments count specified seven-large lows. Each remaining low must earn the table reward and every other entry must earn at least zero. An upper bound on the excess after paying all rewards includes even omitted memberships. [pcc:unverified]

Each tree record gives K, a required support, a further required support (zero disables this filter), and a tree. The two size-five groups each need only a single price schedule. For size four with 16 the tree has 11 leaves. For size four with 9 and 14 it has 12. The [ledger](limits.csv) records the largest excess over all leaves for each excluded endpoint. Even the largest is negative. [pcc:unverified]

## Counting full selections in the two cases left

Let F count entries serving all thirteen fibers. The last four [schedules](charges.txt) use the [signed price method](../multiset_full_counts_20261214/README.md) and add an [adjustment](adjustments.json) x to every low serving seven large fibers. This adjustment is negative. The checker verifies all 113,871 corresponding row inequalities again at the reduced price. With n = 16, unadjusted residual R and signed price b, feasibility requires [pcc:unverified]

    R + 16x + bF ≥ 0.

With b equal to one million, negate the floor of (R + 16x) divided by one million to obtain the lower bound. With b equal to minus one million, the same floor gives the upper bound. The checker intersects the four bounds on each pack. [pcc:unverified]

## Reproduction

Run `./replay.sh` to check [parent hashes](parent.sha256), regenerate the determinant and interpolation data, replay through the site 199 result and run [the endpoint tests](test_limit.py). The restricted high checks keep the original eleven compulsory sites. [Controls](controls.py) remove a tree, corrupt a split and change signs or magnitudes. Search used floating-point optimizers retrospectively. Replay uses integer arithmetic. [pcc:unverified]

Compare `lean SevenLimit.lean` with [lean-axioms.txt](lean-axioms.txt). [Lean](SevenLimit.lean) checks the miss bound, the implication from excluding the endpoint and the two remaining high misses. The input data and price calculations remain outside Lean. [pcc:unverified]
