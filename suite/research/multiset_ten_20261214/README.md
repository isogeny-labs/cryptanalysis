# Eleven is the minimum maximum degree

**A 57-entry dictionary of normalized indicators on the thirteen F13 summation fibers needs elementary degree eleven. At least three entries must have degree eleven if the dictionary is capped there.** The [#2878 dictionary](../multiset_dictionary_20261214/dictionary.json) attains the maximum-degree bound with 50 such entries. It retains minimum width, exact regularity two and 15,005 equation terms. The minimum number of degree-eleven entries remains open. [pcc:unverified]

The degree is total degree in u,v,r. On each n-site fiber choose any n−1 distinct dictionary entries, each equal to one at one site and zero elsewhere on that fiber. Their chosen sites must be distinct. Both the subset and the omitted point can vary by fiber. An unused entry has no constraints there. This proof concerns normalized indicators. Allowing different nonzero heights would change the linear tests. [pcc:unverified]

## Two compulsory groups

Call the set of fibers selecting a given entry its scope. On the union of these fibers the entry indicates a set of points. The fiber memberships of these points, restricted to the scope, must partition the scope. In particular, if a point belongs to several selected fibers, all of them use it for this entry. [pcc:unverified]

Consider each of the two triples of parameters {1,5,12} and {4,8,11} separately. For each triple there are exactly 58 points belonging to at least two of its fibers. Call these points heavy for the triple. Give each heavy point total weight one, divided equally over its two or three memberships within the triple. Each fiber omits just one membership, costing at most one half. Thus the 57 entries together must consume at least 56½ weight. [pcc:unverified]

One entry consumes at most one. If all three fibers select it, two distinct heavy points would share a selecting fiber, which is impossible. With at most two selecting fibers there are at most two contributions, each at most one half. Consequently even one entry consuming zero would leave capacity only 56. **Every entry must use a heavy point for each triple.** This argument allows separate selections of the same point by different entries on different fibers. A proper coloring would impose additional consistency. [pcc:unverified]

## A necessary score of 34

Let L = {0,1,4,5,8,10,11,12} and S = {2,3,6,9}. For a scope let a be its number of members of S, b indicate membership of 7, and h count missing members of L. Define the score [pcc:unverified]

```
w = a + 2b − 2 − 2h.
```

The fibers in S make 102 selections, fiber 7 makes 41, and L misses 18 selections out of 8 × 57. Thus the sum of w is 102 + 82 − 114 − 36 = 34. The sum of positive scores must be at least 34. Positive scores require either h = 0 and a + 2b ≥ 3, or h = 1 and a + 2b ≥ 5. There are exactly 60 such scopes. [pcc:unverified]

## A certificate limiting degree ten to 26

The [integer certificate](prices.csv) assigns positive prices to 41 point and fiber pairs, with all unlisted prices zero. Their sum is 267. A column pays for every membership it uses within its scope. The [audit](audit.csv) verifies that every positive-score column of degree at most ten meeting both heavy-point conditions pays at least 10w. Only four scopes have any such covers. Bit t of a mask denotes selection by fiber t. [pcc:unverified]

| Mask | Score | Eligible covers | Least price |
|---:|---:|---:|---:|
| 6139 | 1 | 2 | 10 |
| 7611 | 1 | 180 | 10 |
| 7667 | 1 | 216 | 10 |
| 7675 | 2 | 867 | 20 |

Distinct entries cannot charge the same membership twice, since each selected point on a fiber is used once. Summing prices therefore bounds the positive score contributed by degree at most ten by floor(267/10) = 26. This contradicts 34 for an all-degree-ten dictionary. [pcc:unverified]

The remaining entries must contribute at least eight positive units. Score four requires all thirteen fibers. The [#2877 obstruction](../multiset_indicator_flag_20261214/off_lines.py), replayed here, excludes an indicator of degree at most eleven shared by all thirteen. Thus under a degree-eleven cap each remaining entry contributes at most three units and at least three such entries are needed. [pcc:unverified]

## How the verifier exhausts the possibilities

[Direct evaluation](test_ten.py) computes the fibers by Sylvester determinants on every sorted triple. It checks the two incidence counts and totals, validates the price file, and supplies only the recovered coordinates, memberships and prices to [verify.cpp](verify.cpp). The verifier tests all 8,191 nonempty scopes for positive score. For each positive scope it evaluates the 286 elementary monomials through ten on the active union. Elimination gives a basis of the orthogonal complement, checked against every monomial. An indicator lies in the evaluation span precisely when its sums against these functionals all vanish. [pcc:unverified]

The parameter groups {0,1,3,5,6,7,12} and {2,4,8,9,10,11} have disjoint site unions. Each recursive step takes the largest remaining fiber index, tries each site in it whose active memberships are all still uncovered, and removes exactly those memberships. This generates every partition once. Each side must touch its own heavy group. The verifier groups left covers by their full vector of functional sums and keeps each bucket's count and minimum price. A right cover needs the negative vector. Additivity gives the exact match count and least price, including all 1,265 matches across the four nonempty cases. [pcc:unverified]

## Replay and search provenance

Run `./replay.sh` for the hash checks, direct verification of the degree-eleven upper bound, and independent audit of the lower bound. The certificate check uses only Python and C++17. [DegreeTen.lean](DegreeTen.lean) verifies the counting implications and both final inequalities. The finite incidence, polynomial arguments and exhaustive joins remain outside Lean. [pcc:unverified]

The optional discovery scripts use quotient incidence from the parent replay. [packing.py](packing.py) first tested the more restrictive coloring model. [generate.py](generate.py) and [join.cpp](join.cpp) drop that restriction, generate the positive-score covers and match dependencies computed from the quotient coordinates. [budget.py](budget.py) explores fractional and integral packing. [prices.py](prices.py) searches for small nonnegative integer prices with OR-Tools 9.15.6755. Any prices satisfying the inequalities and sum bound suffice. No solver optimality or runtime claim enters the proof. [pcc:unverified]

To repeat discovery with OR-Tools installed, set PARENT to the parent directory inside a #2878 replay and WORK to a fresh temporary directory. The search can return different valid prices. [pcc:unverified]

```sh
exp build -- g++ -std=c++17 -O3 join.cpp -o "$WORK/join"
exp compute -- python3 -B generate.py "$PARENT" "$WORK/join" "$WORK/rows"
exp compute -- python3 -B prices.py "$PARENT" "$WORK/rows" "$WORK/prices.csv"
```

PCC-20261214-2a7457 awaits independent verification. [pcc:unverified]
