# Between 37 and 40 degree-ten entries

At least **37** of the 57 scaled singleton forms need elementary degree ten under the cap of ten. This raises the [previous lower bound](../multiset_balance_20261214/README.md) by one. The [40-entry construction](../multiset_exchange_20261214/README.md) still supplies the upper bound with minimum widths, exact regularity two, 15,005 equation terms and 26,298 coefficients overall. The exact minimum is open. [pcc:unverified]

## Why three cases suffice

Call an entry low if it has degree at most nine. For each entry let h count the fibers it skips among L = {0,1,4,5,8,10,11,12}. Let K count low entries with h zero. The total number of misses in L is 18 because each fiber with n sites selects n−1 of the 57 entries. Count the first miss of each noncommon low entry separately. The remaining misses number 18 + K − number of low entries. [pcc:unverified]

Suppose there are at least 21 low entries. Then K is at least three. The [parent enumeration](../multiset_packing_20261214/README.md) gives 20 possible common low supports, none extending to any small fiber. Two such supports sharing a site would use the same membership on a large fiber. The [checker](verify.py) counts 222 disjoint triples, 194 groups of four, 56 groups of five and no group of six. Thus K is at most five. [pcc:unverified]

For K = 3 there are no remaining misses. Only low entries can skip a large fiber, and each skips at most one. For K = 4 at most one miss remains, so h is at most two. For K = 5 the checker allows even h greater than three, a relaxation. [pcc:unverified]

## Integer contradiction

Each entry pays a fixed fee, the listed miss price of each unselected fiber and the membership prices of all its indicated sites on selecting fibers. Each common low also pays gamma. Only membership prices must be nonnegative. A membership is a pair of site and fiber. Splitting a site across entries is allowed, and each pair is used at most once. Counting even omitted memberships gives the following upper budgets. [pcc:unverified]

| K | Price file | Upper budget | Shortfall from 21,000,000 |
|---|---|---:|---:|
| 3 | [prices3](prices3.txt) | −20,708,429 | 41,708,429 |
| 4 | [prices4](prices4.txt) | 20,993,163 | 6,837 |
| 5 | [prices5](prices5.txt) | 20,996,875 | 3,125 |

The budget is 57 fees plus K copies of gamma, all membership prices, and 58−n copies of the miss price for each fiber of size n. In each case every entry pays at least zero and each low entry pays at least 1,000,000. The three budgets all fall short, so at most 20 entries are low. [pcc:unverified]

## How the charge inequalities are checked

The [determinant calculation](prepare.py) regenerates 295 sites and their incidences, then computes the degree-nine and degree-ten evaluation dependencies. As in [the earlier bound](../multiset_balance_20261214/README.md), each entry needs a heavy membership on each of {1,5,12} and {4,8,11}. A site is heavy when it occurs on at least two fibers of that triple. The 58 heavy sites per triple have one unit each split evenly across their memberships. Omissions remove at most 1½ units, and each entry can collect at most one unit. Thus all 57 entries must collect positive weight. [pcc:unverified]

The generic test minimizes over exact covers on each of the disjoint components {0,1,3,5,6,7,12} and {2,4,8,9,10,11}. It enforces both heavy obligations. This gives a lower bound even when the cheapest cover cannot be interpolated. The following cases use restricted evaluation tests instead. [pcc:unverified]

* All low entries with h ≤ 1 use the 113,891 supports from the parent enumeration, including extensions to smaller fibers. [pcc:unverified]
* For h zero and fiber 7 selected together with 2 or 9, use the degree-ten test on every support. The [generator](generate.sh) runs the parent cross test and its complementary output condition. The two additional scans contain 6,119,244 and 6,118,125 rows. They overlap on 4,666,893 supports selecting both 2 and 9. Rechecking a support creates no additional charge. [pcc:unverified]
* For low entries with h two and fiber 7 selected, [enumerate](pairs.cpp) every exact cover of the six selected large fibers and 7 that meets both heavy obligations. Of 274,400,130 candidates, 7,856,006 pass the restricted degree-nine test. Extending these to nonempty subsets of {2,3,6,9} gives 6,129,474 passing supports. For K = 4 the unextended case uses the generic bound. For K = 5 it needs the restricted test as well. High entries in these scopes retain the generic nonnegativity check. [pcc:unverified]

For each extension, a previously indicated site on the added fiber must stay indicated. Two such sites preclude extension. With none, the new site must avoid every previously selected fiber. The restricted test rejects a support when the dual equations force a zero at an indicated site. Restricting a feasible polynomial to fewer selecting fibers preserves feasibility, so a rejected prefix cannot remove a solution. [pcc:unverified]

## Verification

Run `./replay.sh` here. It reconstructs the inputs, enumerates covers and compares integer charges using the pinned tables. [Discovery](combined.py) uses a floating-point optimizer and [separation](conditional.cpp) to add violated inequalities. Replay needs neither. The [protocol](protocol.txt) gives both routes. [pcc:unverified]

The [Lean proof](Deficit.lean) is partial. Deficit.split proves the miss identity, Deficit.sum_bound sums the entry charges and Deficit.forced concludes the lower bound given the width, miss total, packing bound and conditional budgets. The last budget is weakened to 20,999,999. The determinant computation, heavy-site count, finite enumerations and price inequalities are external hypotheses. The [axiom audit](lean-axioms.txt) records propext, Classical.choice and Quot.sound. [pcc:unverified]
