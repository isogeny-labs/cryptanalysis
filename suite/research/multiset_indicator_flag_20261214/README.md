# Five positions must branch

**One shared indicator list is impossible. Exactly five positions need two versions each.** The [export](flag_shared.json) shares slots 1–49, branches at 50–54, then uses the same forms again at 55 and 56 wherever active. Both lists give the sharp 15,005 terms of [#2876](../multiset_sparse_two_20261214/) across the thirteen F13 summation fibers, at minimum width and exact regularity two. A normalized indicator shared by all thirteen fibers needs elementary degree twelve. [pcc:unverified]

## Using the two lists

For a parameter t use n and branch from [audit.csv](audit.csv). For j = 1 through n−1, take the entry [j,b,v] in forms with b = 0 outside slots 50–54. Within those slots take b = 1 for t in {0,1,4,8}, b = 2 for {5,10,11,12}. Smaller fibers finish earlier. Evaluate v on the elementary variables u,v,r in ascending degree from zero, then lexicographic order of sorted zero-based factor lists. Pad trailing zeros. All arithmetic is modulo 13. [pcc:unverified]

For variables X indexed from 1 the entire system is X_i² = X_i and X_i X_j = 0 for i < j. Read D = decode[t] in the same export. The inverse to elementary triples on the fiber is [pcc:unverified]

```
(u,v,r) = D[0] + sum((D[j] − D[0]) X_j for 1 ≤ j < n).
```

Each X vector is either zero or one of the unit vectors. The verifier checks every image, including the omitted site at zero. The affine evaluation basis is independent and all quadratic heads occur once. Reduction leaves an affine expression, so any vanishing polynomial reduces to zero. Thus these equations generate the exact reduced ideal, with regularity two. Interpolation forces width at least n−1. At that width all quadratic heads and a nonzero tail for each square are necessary in a product table. This gives n(n−1)/2 + n−1 terms, attained here. [pcc:unverified]

## Exact cover criterion

Represent each elementary point by the set of fibers containing it. For each slot, restrict these incidence sets to the fibers using the specified version of that slot. Choose points whose nonempty restricted sets partition those fibers. For every fiber, chosen points across its slots must be distinct. This is necessary since each column is a singleton indicator on every active fiber. It is sufficient since the indicator values then agree on the active union and finite-field interpolation extends them to a polynomial. The unchosen point on each fiber decodes zero. Inactive fibers impose no condition. The same incidence obstruction applies to nonzero scaled indicators by considering their supports. [pcc:unverified]

[incidence.py](incidence.py) recovers 295 distinct elementary points with 594 memberships by evaluating the #2876 inverse basis maps at the origin and unit vectors. No target site lists enter synthesis. [color.py](color.py) packs 49 covers by matching triples with singleton complements, pairing disjoint pairs and using whole blocks, with the smaller fibers only in the necessary prefixes. Slot 55 is reserved before matching the branch pairs. The export itself is the certificate. [pcc:unverified]

## Lower bound on branching

Consider just t = 4, 8 and 11, each of size 55. Exactly 58 points occur in at least two of the three fibers. Each common slot can select at most one of those points because two subsets of size at least two in a three-element set intersect. After k common slots, the three fibers have 3(55−k) unfilled memberships, counting the omitted points. At least 58−k heavy points are untouched, each requiring at least two memberships. Therefore [pcc:unverified]

```
2(58−k) ≤ 3(55−k), hence k ≤ 49.
```

This applies to any selection of common positions among the first 54. At least five positions must branch. Counting one form per slot plus extra versions within that slot requires at least 56+5 = 61 entries. The construction attains both bounds and the longest possible common initial segment. The count is for ordered lists with fixed slot indices. [pcc:unverified]

## Why degree twelve is necessary

A common normalized indicator takes values in {0,1} on the entire union. [off_lines.py](off_lines.py) finds 18 full affine lines in that union on which some fiber occurs at least twice. A polynomial of total degree at most eleven has sum zero along each such line, by the sums of powers through eleven in F13. The number of ones must therefore be zero or thirteen. A repeated fiber excludes thirteen, leaving only zero. This leaves 73 possible points off the lines. [pcc:unverified]

On those points the checker partitions the remaining fibers recursively by choosing a point covering the first uncovered fiber and excluding all already covered fibers. This enumerates each exact cover once, giving 15,129 candidates. The 364 monomials through eleven have evaluation rank 274 on the 295 sites. The checker constructs 21 annihilating functionals, verifies each against every monomial, and finds a nonzero pairing for every remaining cover. Thus even one normalized indicator shared by all thirteen requires degree at least twelve. In particular any five-slot relaxation still has at least twenty fully shared slots among the first twenty-five. [pcc:unverified]

The [degree audit](degrees.csv) gives 25 forms of degree twelve, 14 of eleven, 10 each of ten and nine, one of eight and one of six. For each fixed cover, synthesis uses graded elimination on just its active union. Independent rank checks show that appending the indicator to all evaluations of strictly lower degree raises their rank by one. This proves the least degree per prescribed restriction and the optimal maximum for five branched positions. Other covers may change the degree distribution. [pcc:unverified]

## Costs, disclosure and reproduction

| Representation | Equation terms | Elementary degree | Sharing |
|---|---:|---:|---|
| [#2875](../multiset_reg_two_20261214/) | 618,846 | 6 | One flag retaining u,v,r |
| [#2876 pure](../multiset_sparse_two_20261214/) | 15,005 | 6 | Individual basis changes |
| Here | 15,005 | 12 | Two lists differing at five positions |

The 61 forward polynomials use 13,137 nonzero coefficients. Decoding just u,v,r uses 1,630 nonzero affine coefficients, giving 29,772 terms including the equations. The export stores the equivalent lookup triples. The two maps of #2876 recover the entire old basis directly, whereas here the remaining old coordinates require evaluation of the old flag. Decoders disclose the sites explicitly. No runtime or secrecy claim follows. [pcc:unverified]

Run `./replay.sh` with an optional fresh directory. This rebuilds #2876 under parent, packs covers and interpolates on eight active unions, then compares the export and both audits byte for byte. The [direct verifier](test_indicator_flag.py) can run separately with `exp compute -- python3 -B test_indicator_flag.py`. It computes Sylvester determinants independently and checks every prefix, product, decoder and degree bound. [IndicatorFlag.lean](IndicatorFlag.lean) verifies conditional counting inequalities, the modular implication and induction to all degrees. Incidence, polynomial and finite enumeration arguments remain outside Lean. [pcc:unverified]

PCC-20261214-ebfc4b awaits independent verification. [pcc:unverified]
