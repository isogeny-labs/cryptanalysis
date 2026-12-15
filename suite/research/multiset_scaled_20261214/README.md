# Degree ten is optimal for scaled singleton indicators

On the thirteen F13 fibers of [#2878](../multiset_dictionary_20261214/README.md), a minimum dictionary of 57 forms can attain maximum elementary degree **ten**. Every such dictionary needs at least 34 entries of degree ten or higher. This bound on the count may be loose. All 57 entries of [this construction](scaled.json) have degree ten. [pcc:unverified]

## What changes

Each selected form must vanish everywhere on that fiber except at one indicated site. Allow a nonzero height there, consistent wherever the same form indicates the same point. A constant scale per form would divide out and contradict the degree-eleven lower bound of [#2879](../multiset_ten_20261214/README.md). Here 42 entries use multiple heights and 243 of the 581 selections have height different from one. [pcc:unverified]

| Construction | Max degree | Forward terms | Affine decoder terms | Equation terms | Sum |
|---|---:|---:|---:|---:|---:|
| #2878 normalized | 11 | 13,038 | 1,669 | 15,005 | 29,712 |
| Scaled | 10 | 12,559 | 1,653 | 15,005 | 29,217 |

The saving is 495 nonzero coefficients under this accounting. Both use 581 selection indices. The export explicitly lists 581 heights, recoverable from the square equations. Storing them twice would cost extra. Interpolation uses 16 distinct unions of selected fibers versus 12 before. The construction requires the parent quotient maps and discloses the full site lists in its decoder. These counts imply no speedup or reduction in preprocessing. [pcc:unverified]

## Reading the export

For fiber t use fibers[t].picks as one-based indices into forms. Coefficients start at the constant and follow increasing degree, then lexicographic order of nondecreasing factor lists on indices 0,1,2 for u=a+b+c, v=ab+ac+bc, r=abc. Missing final coefficients are zero. Number the selected variables from one in list order, write a_i for the corresponding heights and D for decode. Over F13 use [pcc:unverified]

```
X_i X_j = 0    (i < j)
X_i² = a_i X_i
(u,v,r) = D[0] + sum((D[i] − D[0]) X_i / a_i for 1 ≤ i < n).
```

The evaluations are zero and a_i times the i-th unit vector, so affine interpolation is bijective. Reduction of every quadratic monomial leaves an affine remainder for every polynomial. A vanishing remainder must be zero, proving equality with the reduced vanishing ideal. The top parts span degree two with no linear relation, giving exact regularity two. Interpolation forces width at least n−1 at this regularity. At equality the product table requires n(n−1)/2 heads and at least one tail for each square since a nonzero function cannot square to zero. The [audit](audit.csv) attains these bounds with 14,424 rows in total. [pcc:unverified]

## Why nine fails even with unrestricted selections

The [57-entry lower bound](../multiset_dictionary_20261214/README.md) uses only incidence. Among fibers 4,8,11, each of size 55, there are 58 heavy sites belonging to at least two. A form selected by all three can indicate at most one heavy site because their memberships intersect pairwise. With k such forms we have 2(58−k) ≤ 3(55−k), hence k ≤ 49. Counting selections gives 162 ≤ 2m+k for dictionary size m. [pcc:unverified]

For each of the triples (1,5,12) and (4,8,11), split one unit per heavy site equally among its memberships in that triple. Each triple has 58 heavy sites. The three omitted positions lose at most 3/2 units. A form selected by all three collects at most one unit, and a form selected by fewer collects at most two halves. To reach 56.5 with 57 forms, every form must collect something on each triple. [pcc:unverified]

The eight large fibers omit only 18 dictionary memberships in total. At least 39 entries work on all eight. Their supports must exactly cover the fibers on each of two disjoint components (0,1,5,12) and (4,8,10,11), meeting the heavy-site requirement on both. On these 212 sites the 220 monomials through degree nine have rank 195. Restrict the 17 independent dual checks to the support. A height vector must be in their kernel with no zero coordinate. [pcc:unverified]

[Enumeration](degree9.cpp) branches on the first uncovered fiber and accepts only sites covering remaining fibers. Of 1,918 × 1,594 pairs, 3,052,027 give independent columns and 5,245 more force a coordinate to vanish. For the remaining 20, deleting any column preserves rank. This suffices because at most eight proper coordinate hyperplanes cannot exhaust a vector space over F13. [Survivors](survivors.txt) use zero-based indices into the lexicographically sorted 212 elementary triples, with counts on the last line. Include-or-exclude recursion finds a maximum of five disjoint supports. Distinct common forms cannot share an indicated point. Thus at least 39−5 = 34 forms require degree at least ten. [pcc:unverified]

## Construction and replay

Only 20 of the original 57 supports admitted degree ten with variable heights. Starting with the parent coloring, [search](search.cpp) exchanges connected components of pairs of colors linked by shared fibers. Color zero must still touch every fiber. Eliminate sites outside each selected union from the 45 dual checks on 295 sites and reject forced zeros. For a feasible support, combine kernel vectors one at a time avoiding cancellation at previously covered sites. Each class here has at most eight sites. [Export](export.py) interpolates these values in graded order. [Ranks](degrees.csv) certify minimal degrees for these fixed targets. [pcc:unverified]

Run `./replay.sh` here. It regenerates the parent maps, interpolates from [colors.txt](colors.txt) and compares the entire export. Color rows start with score zero followed by zero-based indices in the sorted 295-site union. The [independent test](test_scaled.py) constructs fibers directly from Sylvester determinants and checks the degree obstruction, all products and both coordinate maps. [Lean](Scaled.lean) verifies conditional counts and induction. The finite checks and algebraic hypotheses remain outside Lean. [pcc:unverified]

To repeat the optional search after `./replay.sh /tmp/scaled-run`, use the following commands. Replay uses the pinned coloring to avoid depending on stochastic search behavior. [pcc:unverified]

```sh
exp compute -- python3 -B fit.py /tmp/scaled-run/parent
exp compute -- python3 -B prepare.py /tmp/scaled-run/parent > /tmp/scaled-input
exp build -- g++ -std=c++17 -O3 search.cpp -o /tmp/scaled-search
exp compute -- /tmp/scaled-search 782 1500000 /tmp/scaled-best < /tmp/scaled-input
```

PCC-20261214-46e142 awaits independent verification. [pcc:unverified]
