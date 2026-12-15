# Full-selection bounds at 37 degree-ten entries

Suppose 37 of the 57 scaled singleton forms on the split F13 summation fibers have elementary degree ten. Call the other 20 forms lows, with degree at most nine. The common pack P lists lows serving all eight large fibers in the [established numbering](../multiset_twenty_20261214/README.md). Let n count lows serving exactly seven large fibers and F count entries serving all thirteen fibers. [pcc:unverified]

**If P contains support 14 and either 0 or 1, then n = 13 and 8 ≤ F ≤ 10.** More generally, for any pack containing 0 or 1 the lower bounds on F at n = 12, 13 and 14 are respectively 9, 6 and 8. Thus at F ≤ 5 a five-support pack must contain 6 or 7. [pcc:unverified]

Ten exclusions tighten seven intervals in the [parent ledger](../multiset_support14_20261214/ledger.csv). The [new ledger](ledger.csv) retains 185 combinations of P, n and F across 19 packs and 37 pairs of P and n. These are necessary conditions. The minimum stays **37–39**. The [39-entry construction](../multiset_completion_20261214/README.md) has minimum widths, exact regularity two and 15,005 equation terms. [pcc:unverified]

| Common pack | n | Previous F | Remaining F |
|---|---:|---:|---:|
| 0, 8, 9, 15, 17 | 12 | 9–11 | 9–10 |
| 0, 8, 9, 15, 17 | 14 | 7–11 | 8–11 |
| 0, 9, 14, 17, 19 | 13 | 6–10 | 8–10 |
| 1, 8, 9, 15, 17 | 12 | 9–11 | 9–10 |
| 1, 8, 9, 15, 17 | 13 | 5–11 | 6–11 |
| 1, 8, 9, 15, 17 | 14 | 7–10 | 9–10 |
| 1, 9, 14, 17, 19 | 13 | 6–10 | 8–10 |

## Why fixing both counts helps

For example, take P = {0, 8, 9, 15, 17}, n = 14 and F = 7. Split on the number of seven-large lows serving fiber 7 while skipping fiber 1. In the [second tree](trees.json) either this number is zero or it is at least one. A separate [price schedule](charges.txt) on each arm gives an upper bound on the excess of available charges over required rewards. Even the larger bound is −48,445 at a reward of 10,000,000 per low. This excludes every assignment with these three counts, including every choice of omitted sites. [pcc:unverified]

Use the [joint-count rule](../multiset_joint_counts_20261214/README.md). After removing the common pack at its actual cost, let g be the budget less the rewards still owed. Common lows have no small extensions. At each leaf the two known counts contribute xn + yF with either sign allowed. For every other event the integer branch gives an upper bound q for a nonnegative charge or a lower bound q for a nonpositive one. With event prices z, feasibility requires [pcc:unverified]

    0 ≤ g + xn + yF + Σ qz.

The full membership budget includes omitted points at nonnegative prices. The [checker](test_endpoints.py) checks the two exact counts, visits both arms at every split, requires negative excess at all 32 leaves, and reconstructs the intervals without filling any gaps. The inherited verifier checks the generic covers, restricted rank tests and explicit support streams. The exploratory search prioritized rows with little slack. All schedules are rechecked without that prioritization or a floating-point solver. [pcc:unverified]

Run `./replay.sh` to rebuild the parent chain and check every price. Four controls remove or repeat a tree, change a full count and reverse the sign of a branch adjustment. Compare `lean JointEndpoints.lean` with [lean-axioms.txt](lean-axioms.txt). Lean proves the conditional arithmetic implications. The support enumeration and integer price checks run outside Lean.
