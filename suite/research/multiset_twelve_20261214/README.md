# At least thirteen lows must serve exactly seven large fibers

Suppose exactly 37 of the 57 scaled singleton forms on the split F13 summation fibers have elementary degree ten. Among the other 20 forms let K serve all eight large fibers and n serve exactly seven. Let F count forms serving all thirteen fibers. [pcc:unverified]

**Then n ≥ 13, and at most two lows can serve six or fewer large fibers.** The 18 large misses require n + 2K ≥ 22, so K = 4 already gives n ≥ 14. For K = 5 this argument allows n = 12. We exclude that entire case. The bound on the remaining lows follows from 20 − K − n. [pcc:unverified]

## Four common packs at n = 12

For i equal to 0 or 1, let Pᵢ = {i, 8, 9, 15, 17} and Qᵢ = {i, 9, 15, 17, 19}, using the [common support enumeration](../multiset_twenty_20261214/README.md). At n = 12 the [previous ledger](../multiset_site93_20261214/ledger.csv) allowed only these four packs. The [trees](trees.json) exhaust their ten possible triples and also exclude F = 6 at n = 13 for P₀. Each leaf uses the [joint budget rule](../multiset_joint_counts_20261214/README.md). The last column gives the largest available budget less required rewards over the leaves, in the corresponding integer units. [pcc:unverified]

| Packs | n | F | Leaves per pack | Largest excess |
|---|---:|---:|---:|---:|
| P₀ and P₁ | 12 | 9 | 2 | −48,430 |
| P₀ and P₁ | 12 | 10 | 3 | −15,938 |
| Q₀ and Q₁ | 12 | 9 | 4 | −15,932 |
| Q₀ and Q₁ | 12 | 10 | 8 | −15,910 |
| Q₀ and Q₁ | 12 | 11 | 9 | −15,937 |
| P₀ | 13 | 6 | 13 | −37,571 |

## Why the minimum count helps

With K = 5 and n = 12, the twelve seven-large lows and three remaining lows consume at least 12 + 2·3 = 18 large misses. Exactly 18 are available. Every degree-ten row therefore serves every large fiber and each of the three remaining lows serves exactly six. This permits a smaller search for prices for P at F = 10 and Q at all three values of F. Within each pair, the two packs share all common sites except 75 and 202. The search priced both budgets at once and left both sites available to the remaining rows. [pcc:unverified]

To check the resulting schedules on all scopes, increase every large miss price by t, the reward for a low by 2t, and the adjustment for a seven-large low by t. A six-large or seven-large low keeps its excess. A high with a large miss or a low with at least three large misses gains at least t. Choose t at least as large as the low reward plus the negative parts of the fee and miss prices. After removing the common rows, the total budget change is [pcc:unverified]

    18t + 12t − 15·2t = 0.

The [checker](test_twelve.py) uses the final [integer prices](charges.txt) directly. It rechecks the generic bounds, explicit supports and restricted interpolation tests, including small extensions of six-large rows. An earlier candidate missed some extensions during discovery and failed this check. The replacement schedules use the corrected search. For P at F = 9, swapping prices at 75 and 202 supplied a candidate for the second pack. Both packs pass the independent checks separately. [pcc:unverified]

## Counting remaining cases

The [new ledger](ledger.csv) reduces 173 triples to 162 across 31 intervals and 19 packs. Grouping by n, F and the exact set of occupied common site and fiber pairs gives 137 classes. Of these, 25 contain two triples each, all from the [exchange of 6 and 15 with 7 and 14](../multiset_site93_20261214/README.md). The other 112 contain one each. This grouping avoids redundant searches. It makes no feasibility claim. [pcc:unverified]

The global minimum remains **37–39**. The [39-entry construction](../multiset_completion_20261214/README.md) has minimum widths, exact regularity two, 15,005 equation terms and 26,196 coefficients overall. [pcc:unverified]

Run `./replay.sh` to regenerate the parent chain and verify all 65 schedules. Five controls remove or duplicate a tree, corrupt a common support, change a full count and reverse a branch charge. Compare `lean Twelve.lean` with [lean-axioms.txt](lean-axioms.txt). Lean checks the conditional arithmetic. The external verifier checks the finite data.
