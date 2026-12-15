# Minimum shared dictionary of indicators

**Exactly 57 forms suffice when each fiber can select its own subset.** The [dictionary](dictionary.json) retains exact regularity two at minimum width and sharp support of 15,005 equation terms across all thirteen F13 fibers. It uses zero degree-twelve forms. Its highest elementary degree is eleven, and any 57-form dictionary needs at least 39 forms of degree ten or higher. Whether ten suffices as a uniform bound remains open. [pcc:unverified]

## Using the export

For t from 0 through 12, read picks[t] in order. Each entry j is a one-based index into forms. Evaluate that coefficient vector in the elementary coordinates u,v,r, in ascending degree starting at zero and then lexicographic order of sorted factor lists with indices 0,1,2. Trailing coefficients are zero. The resulting n−1 functions are the variables X₁ through Xₙ₋₁. Only the selected functions have to be indicators on this fiber. [pcc:unverified]

Over F13 the equations are X_i² = X_i and X_i X_j = 0 for i < j. With D = decode[t], the elementary triple is [pcc:unverified]

```
D[0] + sum((D[i] − D[0]) X_i for 1 ≤ i < n).
```

The [audit](audit.csv) checks that the images of the n sites are zero and all unit vectors. Affine evaluation is therefore invertible. Every quadratic monomial has one reduction, and all vanishing polynomials reduce to affine relations, necessarily zero. This proves equality with the full reduced ideal. The highest parts fill degree two and leave degree one empty. Interpolation forces at least n−1 variables at regularity two. At equality a product table needs all n(n−1)/2 quadratic heads and a nonzero right side on every square. Our equations attain this bound. [pcc:unverified]

## Lower bound without any coloring assumption

The three fibers t = 4, 8, 11 each have 55 points and 58 distinct points occur on at least two of them. Suppose k entries of an arbitrary dictionary of size m are selected by all three. Any one such entry can indicate at most one of the 58 points, because any two of their incidence sets intersect. After using these entries there are 3(55−k) unfilled memberships, including the three omitted sites. Each of at least 58−k untouched points still accounts for at least two memberships. Thus [pcc:unverified]

```
2(58−k) ≤ 3(55−k), giving k ≤ 49.
3 × 54 ≤ 3k + 2(m−k), giving m ≥ 57.
```

The second inequality counts selections. Each entry outside the common set contributes at most two. The argument allows arbitrary local reordering, arbitrary values on unselected fibers and even nonzero rescalings of singleton indicators. [pcc:unverified]

## A coloring attaining equality

Join two of the 295 points if they belong to a common fiber. The 58 points in the bound form a clique. The classes field certifies a proper coloring with 58 colors indexed from zero. Color zero occurs exactly once in every fiber. Each other color identifies at most one site of each fiber. Retaining only the present nonzero colors gives the required subsets. For each color, interpolate the characteristic function of its class on the union of the fibers selecting it. Other values are unrestricted. The coloring is a sufficient design, while the lower bound applies beyond this design. [pcc:unverified]

[Construction](dictionary.py) uses only the quotient basis maps from [#2876](../multiset_sparse_two_20261214/) and their dimensions. The groups {0,1,5,12} and {4,8,10,11} each use four whole blocks, 39 triples and 15 pair matchings before filling spare positions. The second group's eleven colors missing one member are aligned with colors meeting fiber 7. Outside zero the palettes of {2,9} and {3,6} are disjoint. The resulting twelve active unions all allow the required polynomials through degree eleven. The initial coloring left 25 degree-twelve entries. The [rank probe](trial.py) motivated the reallocation. [pcc:unverified]

## Degree obstruction for every minimum dictionary

The eight large fibers make 438 selections out of 8 × 57 possible incidences. At least 39 entries are selected by all eight. To be an indicator there, each such entry must select an exact cover of each of the two four-fiber groups. Their site unions are disjoint. On their 212 points, the 220 elementary monomials through degree nine have rank 195. [pcc:unverified]

The [direct verifier](test_dictionary.py) constructs 17 linear functionals that vanish on those monomials and checks every pairing. It enumerates the 10,909 left covers and 7,482 right covers recursively, covering the first remaining fiber and removing all fibers containing that point. It sums the functional values for each left cover and negates the corresponding sums for the right covers. The two sets of vectors are disjoint. A degree-nine indicator on the union would yield equal vectors, proving the obstruction for normalized indicators. [pcc:unverified]

The [degree audit](degrees.csv) finds 50 entries of degree eleven, six of degree ten and one of degree nine. For each prescribed restriction, appending the target vector to the evaluations through one lower degree increases rank. This proves individual minimality for these assignments. The optional [component](dual.py) and [clique](classes.py) probes investigate degree-ten candidates. Passing one test does not imply compatibility across the dictionary. Run the probes with the parent directory from a replay. [pcc:unverified]

## Comparison and verification

| Cost | [#2877](../multiset_indicator_flag_20261214/) | Here |
|---|---:|---:|
| Stored forms | 61 | 57 |
| Maximum elementary degree | 12 | 11 |
| Equation terms | 15,005 | 15,005 |
| Forward coefficients | 13,137 | 13,038 |
| Affine decoder coefficients | 1,630 | 1,669 |
| Total nonzero coefficients | 29,772 | 29,712 |

The counts include constants and quadratic heads. They exclude selection indices, class certificates and lookup metadata. Decoders are stored as equivalent triples. The new design replaces the shared prefix and five branch positions with 581 selection indices. The classes and decoder disclose every point. Setup reuses the same quotient reconstruction and interpolates on twelve unions instead of eight. No runtime or secrecy claim follows. [pcc:unverified]

Run `./replay.sh` with an optional fresh destination to rebuild the export and compare all three files byte for byte. Run `exp compute -- python3 -B test_dictionary.py` for the independent Sylvester determinant checks of the coloring, selections, products, decoder, ranks and obstructions. [Dictionary.lean](Dictionary.lean) checks the conditional inequalities and induction to all degrees. The finite evidence and polynomial arguments remain outside Lean. [pcc:unverified]

PCC-20261214-e65d2a awaits independent verification. [pcc:unverified]
