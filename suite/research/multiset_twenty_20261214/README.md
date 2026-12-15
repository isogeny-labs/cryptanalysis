# Necessary conditions for 37 degree-ten entries

The minimum is still **37–40** among 57 scaled singleton forms of elementary degree at most ten on the thirteen F13 fibers. The [lower bound](../multiset_deficit_20261214/README.md) permits 20 low entries, meaning forms of degree at most nine. The [upper witness](../multiset_exchange_20261214/README.md) uses 17. Its minimum widths, regularity two, 15,005 equation terms and 26,298 total coefficients are unchanged. [pcc:unverified]

This work restricts the lower endpoint. Write K for the number of low entries selected on all eight large fibers and F for the number of entries selected on all thirteen. If there are exactly 20 low entries, the only remaining possibilities satisfy the following bounds. No feasibility is claimed inside these intervals. [pcc:unverified]

| K | Necessary F | Lower certificate | Upper certificate |
|---:|---:|---|---|
| 2 | impossible | [exclusion](prices2.txt) | |
| 3 | 5–13 | [minimum](min3.txt) | [maximum](max3.txt) |
| 4 | 3–13 | [minimum](min4.txt) | [maximum](max4.txt) |
| 5 | 3–13 | [minimum](min5.txt) | [maximum](max5.txt) |

All F entries have degree ten because the 20 possible common low supports do not extend to a small fiber. In particular a 37-entry construction needs at least three entries selected on every fiber. [pcc:unverified]

## Signed prices

Let L = {0,1,4,5,8,10,11,12} and let h count the large fibers an entry skips. There are 18 misses on L. Each of the 20−K noncommon low entries spends one miss, leaving K−2 further misses. Thus K ≥ 2. The [disjoint packing bound](../multiset_deficit_20261214/README.md) gives K ≤ 5. With K = 2 every high entry has h zero, and every low entry has h at most one. With K = 3 no entry has h greater than two. [pcc:unverified]

Each entry pays a fee, prices for every skipped fiber and nonnegative prices for the memberships it indicates. A common low entry also pays gamma. As in #2888, split sites are allowed and each site-fiber pair contributes at most once. An upper budget B is 57 fees plus K copies of gamma, all membership prices, and 58−n copies of the miss price for each fiber of size n. Counting even omitted memberships is safe. [pcc:unverified]

Give each entry serving all thirteen fibers a signed adjustment b. The [checker](verify.py) verifies that every adjusted charge is at least zero and every low adjusted charge at least u. Thus 20u ≤ B + bF. The exclusion has b zero and B − 20u = −1,904,426. Lower tables use b = 1,000,000. Upper tables use b = −1,000,000. Applying integrality to the following residuals gives the bounds above. [pcc:unverified]

| K | Lower B − 20u | Upper B − 20u |
|---:|---:|---:|
| 3 | −4,935,906 | 13,241,554 |
| 4 | −2,459,897 | 13,829,666 |
| 5 | −2,042,999 | 13,106,662 |

For instance, the lower schedule at K = 5 requires 1,000,000 F ≥ 2,042,999. Two full entries fall short by 42,999. [pcc:unverified]

## Which supports need the extra checks

Call a selection mixed here when it skips 7, selects at least one of {2,9} and selects at least one of {3,6}. The two small pairs live on disjoint components. Neither meets a large fiber at a site. The [mixed enumerator](mixed.cpp) tests each of the four choices of one fiber from each pair, then adds further small fibers in increasing order. A site already indicated on the new fiber fixes its choice, two such sites rule it out, and otherwise the new site must avoid all earlier selecting fibers. [pcc:unverified]

The [parent method](../multiset_packing_20261214/README.md) projects the two new columns modulo the selected large columns. On four residual coordinates, a dependence with nonzero heights requires proportional nonzero columns or two zeros. Survivors face the full restricted dual test for forced zero heights. Zero columns impose no constraint on the other heights, so a failed test with a zero column can be reused for other zero columns. Every successful pair is extended separately. The four high scans give 11,136,907 rows including overlaps. Repeated tests do not change any charge. [pcc:unverified]

On six large fibers, 3,362,532 of 60,631,567 candidate covers pass the degree-nine test. The [classification](classify.py) finds 98 mixed supports on exactly six large fibers. Of these, 96 restrict from the 16 mixed seven-large supports while retaining the two heavy membership conditions of #2888. The other two have scope 6970 and site sets {31,37,104,160,171,281} and {37,104,119,160,254,281} in the parent indexing. [pcc:unverified]

At most three of these 114 supports can be used together. The table counts packs of K disjoint common low supports by the maximum number of compatible mixed low supports on six or seven large fibers. This local calculation enforces disjoint memberships and the K−2 extra miss budget. Completing a dictionary imposes more constraints. [pcc:unverified]

| K | Maximum 0 | Maximum 1 | Maximum 2 | Maximum 3 |
|---:|---:|---:|---:|---:|
| 3 | 0 | 39 | 148 | 35 |
| 4 | 2 | 84 | 100 | 8 |
| 5 | 0 | 36 | 20 | 0 |

## Replay and proof coverage

Run `./replay.sh` in this directory. It regenerates the parent determinant tables and the new mixed rows. The [stream checker](stream.cpp) checks all explicit support charges in one pass. These are the parent low rows with h ≤ 1, low rows with h = 2 selecting 7 or mixed, and high rows with h = 0 selecting one of {2,9} together with one of {3,6,7}. The two-entry case skips h ≥ 2 as impossible. [pcc:unverified]

All other high requirements and the remaining low requirements at h ≥ 2 use the component-wise minimum exact-cover costs with the heavy membership conditions. The only scope receiving the signed adjustment is explicit. The [optimizer](extreme.py) is optional. The [protocol](protocol.txt) describes discovery and exact replay. [pcc:unverified]

The [Lean argument](Twenty.lean) is partial. Twenty.split proves the miss identity. Twenty.sum_bound sums signed charges. Twenty.bounds deduces the coverage restrictions given 20 low entries, 18 misses, the packing cap and the conditional schedules. The finite determinant, enumeration and price computations supplying these hypotheses remain outside Lean. The [audit](lean-axioms.txt) records propext, Classical.choice and Quot.sound. [pcc:unverified]
