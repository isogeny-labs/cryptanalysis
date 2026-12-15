# A low form must miss at least two large fibers

Consider 57 scaled singleton forms on the thirteen split F13 summation fibers. Suppose 37 have elementary degree ten and 20 are **low**, of degree at most nine. At least one low serves **at most six** of the eight large fibers {0, 1, 4, 5, 8, 10, 11, 12}. This rules out the last two cases of the [seven-fiber test](../multiset_seven_limit_20261214/README.md). [pcc:unverified]

Let K count common lows serving all eight large fibers, n count lows serving exactly seven and r count lows serving at most six. Let h count the total number of missed large-fiber selections among degree-ten entries. A miss means a fiber skips a form. The one omitted site on each fiber is a separate part of the membership accounting. [pcc:unverified]

| K | Necessary n | Necessary r | Maximum h |
|---|---|---|---|
| 4 | 14–15 | 1–2 | 1 |
| 5 | 12–14 | 1–3 | 2 |

There are 18 large-fiber misses in total. Since K + n + r = 20 and n + 2r + h ≤ 18, we have **r + h ≤ K − 2**. The new restriction r ≥ 1 gives the table. In particular, at least 35 of the 37 degree-ten forms must serve all eight large fibers. None of the 27 common packs is excluded without further conditions. The minimum remains **37–39**. The [39-entry construction](../multiset_completion_20261214/README.md) retains minimum widths, exact regularity two, 15,005 equation terms and 26,196 total coefficients. [pcc:unverified]

## Two remaining cases under the contrary hypothesis

If r = 0, the [previous ledger](../multiset_seven_limit_20261214/limits.csv) leaves K = 4 and n = 16. The [two trees](trees.json) split on integer counts of entries. In addition to the [earlier counters](../multiset_forced_20261214/README.md) for lows serving seven large fibers, the pair (−2, 0) counts full selections, entries serving all thirteen fibers. This count concerns only high entries since the four prescribed lows extend to no smaller fiber and the 16 others each miss one large fiber. [pcc:unverified]

| Common pack | Leaves checked | Largest excess |
|---|---:|---:|
| {8, 9, 15, 17} | 16 | −30,410 |
| {9, 15, 17, 19} | 45 | −3,296 |

For example, both roots ask whether any seven-large low misses fiber 12 and selects both 2 and 9. In the first tree a zero count leads to a split on whether at most eight entries are full. A split at q sends an integer count N to the left if N ≤ q and to the right if N ≥ q + 1. A [leaf schedule](charges.txt) with adjustment x per counted entry has x ≥ 0 on the left or x ≤ 0 on the right. Thus xN is bounded above by xq or x(q + 1), respectively. [pcc:unverified]

Remove the four common lows with their exact memberships and misses. Every remaining entry pays a fee, miss charges, nonnegative membership charges and any applicable adjustments. High entries must pay at least zero and lows at least 10,000,000. The excess is the available budget including even the omitted memberships, plus the adjustment bounds, minus 16 rewards. Every leaf gives a strictly negative excess. [pcc:unverified]

## Replay

Run `./replay.sh` to verify [parent hashes](parent.sha256), regenerate determinant and interpolation data and replay through the previous ledger. [test_misses.py](test_misses.py) checks all 113,871 seven-large low supports on each leaf. Under r = 0 this covers every remaining low. Generic covers therefore need only the high inequality. The restricted high tests use the eleven earlier compulsory sites. The eight explicit high streams include every full selection, and only scope 8191 receives the full selection adjustment. Discovery used floating-point optimization retrospectively. Replay uses integer arithmetic. [pcc:unverified]

[Controls](controls.py) remove one tree, corrupt a full counter and reverse adjustments of each sign. Compare `lean LowMisses.lean` with [lean-axioms.txt](lean-axioms.txt). [Lean](LowMisses.lean) proves the integer split, budget implication and miss arithmetic. The finite data and support checks remain outside Lean. [pcc:unverified]
