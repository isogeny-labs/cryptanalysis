# Five to twelve entries must serve all thirteen fibers at 37

Suppose a dictionary of 57 scaled singleton forms on the thirteen split F13 summation fibers has 37 entries of elementary degree ten and 20 of degree at most nine. Let F count the entries selected on every fiber. Then **5 ≤ F ≤ 12**. All F entries have degree ten. Four more common support packs are impossible. For the surviving pack {1, 8, 15, 17}, F must be exactly nine. [pcc:unverified]

The [previous list](../multiset_seven_high_20261214/remaining.txt) has 35 packs. A pack lists the degree-at-most-nine supports selected on all eight large fibers {0,1,4,5,8,10,11,12}, using the [original numbering](../multiset_twenty_20261214/README.md). No such support extends to a smaller fiber. Let K denote the pack size. Each pair of a pack and one integer F in its interval counts once below. The starting intervals are from the [earlier ledger](../multiset_forced_20261214/ledger.csv), restricted to those 35 packs. [pcc:unverified]

| K | Packs before | Packs remaining | Earlier pairs | Remaining pairs | Range of F across remaining intervals |
|---:|---:|---:|---:|---:|---:|
| 4 | 15 | 11 | 157 | 53 | 5–12 |
| 5 | 20 | 20 | 220 | 104 | 5–11 |
| Total | 35 | 31 | 377 | 157 | 5–12 |

The [pack intervals](bounds.csv) are necessary conditions. Feasibility of the [remaining packs](remaining.txt) is open. The minimum stays **37–39**. The [39-entry construction](../multiset_completion_20261214/README.md) retains minimum widths, exact regularity two, 15,005 equation terms and 26,196 total coefficients. There is no new dictionary or runtime estimate here. [pcc:unverified]

## Opposite adjustments

Use the [parent price rule](../multiset_seven_high_20261214/README.md) with a signed adjustment b on every full selection. Each entry pays a fee, prices for every missed fiber and nonnegative prices for its selected site memberships. Including the adjustment, it must earn at least zero, or at least the table's reward u for a low entry. [pcc:unverified]

Remove the K prescribed entries. For each large fiber remove their exact memberships. For each smaller fiber remove K misses. If B is the remaining budget from fees, misses and all remaining memberships, including any omissions, define R = B − (20−K)u. Each membership can be consumed at most once. The removed entries make no full selections, so feasibility requires [pcc:unverified]

    R + bF ≥ 0.

A positive adjustment of one million gives F ≥ −floor(R/1,000,000). A negative adjustment of the same magnitude gives F ≤ floor(R/1,000,000). The two rewards u may differ. Adding a positive and a negative inequality cancels F. These four sums are strictly negative. [pcc:unverified]

| Pack | Lower table | Upper table | Lower F | Upper F | Sum of residuals |
|---|---|---|---:|---:|---:|
| 0 8 14 17 | min14 | max15 | 12 | 9 | −1,361,697 |
| 1 8 14 17 | min14 | max15 | 12 | 9 | −1,709,632 |
| 0 14 17 19 | min16 | max16 | 10 | 8 | −1,189,885 |
| 1 14 17 19 | min16 | max16 | 10 | 8 | −1,189,885 |

Thus with four common lows, support 14 rules out both 0 and 1. For {1, 8, 15, 17} the two residuals are −8,244,691 and 9,985,297. The only integer consistent with both is nine. [pcc:unverified]

## Replay

Run `./replay.sh`. It checks [parent hashes](parent.sha256), regenerates the determinant and evaluation data and replays the proofs through [the omission checks](../multiset_omissions_20261214/README.md). [test_counts.py](test_counts.py) then checks each of the 31 [signed schedules](charges.txt) on all 35 packs and compares the resulting intervals and survivors byte for byte. The stream setting 5 includes both four- and five-pack cases. The residual calculation always uses the actual pack size. [pcc:unverified]

The full selection adjustment applies only at scope 8191, in the explicit high streams. The inherited generic cover and restricted tests apply unchanged on the other scopes. The high checker encountered 146 negative minima and made 10,644,609 restricted checks. The low checker scanned 3,362,532 projections. Floating-point linear programming suggested the prices retrospectively. Reproduction needs only the integer schedules and the parent checks. [pcc:unverified]

[controls.py](controls.py) tests sign changes, duplicate rows and integer rounding. [FullCounts.lean](FullCounts.lean) proves the arithmetic implications for intersecting bounds, cancelling a signed adjustment and forcing nine. Compare `lean FullCounts.lean` with [lean-axioms.txt](lean-axioms.txt). The finite computations and inputs remain outside Lean. [pcc:unverified]
