# Orbits preserving one perfect matching

A six-vector assigns coefficients to the edges of four labelled
vertices. Fix the matching $\{01,23\}$ as an unordered pair, allowing
the two edges to be interchanged. After a vertex permutation preserving
this matching, multiply each edge $ij$ by $u v_i v_j$ with all five
scales nonzero. Call the resulting orbits matching classes.

For a field of order $Q$, put $t=Q-1$ and $h=\gcd(2,t)$. With weight
equal to the number of nonzero coefficients, the support polynomial is
$$
P(X)=1+2X+4X^2+5X^3+
\frac{4+3t+h}{2}X^4+\frac{3t+h}{2}X^5+\frac{t^2+t}{2}X^6.
$$
Each coefficient counts matching classes at that weight. For example,
over the binary field the coefficients sum to $19$. [pcc:unverified]

## Reflection quotient

[MatchingGroup.lean](MatchingGroup.lean) checks the action of the
vertex permutations on the two chosen edges. The subgroup $H$ is
the disjoint union $V\sqcup(01)V$, where $V$ is the Klein group fixing
every perfect matching. Both parts have size four, so $|H|=8$.
[pcc:unverified]

[MatchingClasses.lean](MatchingClasses.lean) quotients the Klein
classes by the reflection $S$ induced by $(01)$. The equivalence class
of $a$ is $\{a,Sa\}$ since $S^2=1$. The theorem `matching_vector_iff`
identifies equality in this quotient with the existence of a permutation
in $H$ and all five scales taking one vector to the other. In particular
a matching class contains one Klein class exactly when that Klein class
is fixed by $S$. Otherwise it contains two. The map `forgetMatching`
forgets the chosen matching and returns the joint class under every
vertex permutation. [pcc:unverified]

## Inside one joint orbit

For any selected set of matching classes let $U$ count singletons
and $B$ count pairs of Klein classes. If the set contains $L$ Klein
classes in all and $F$ of those are fixed by reflection, then
$$
U=F,\qquad U+2B=L,\qquad U+B=(L+F)/2.
$$
[MatchingFibers.lean](MatchingFibers.lean) proves these counting
identities using the one- and two-element fibers. Restricting to one
joint orbit and applying the [local reflection counts](KleinFixed.md)
gives `matching_local`. [pcc:unverified]

| Klein classes in joint orbit | Matching classes | Singletons | Pairs |
| ---: | ---: | ---: | ---: |
| 1 | 1 | 1 | 0 |
| 2 | 1 | 0 | 1 |
| 3 | 2 | 1 | 1 |
| 6 | 3 | 0 | 3 |

## By support weight

Apply the same argument to a fixed weight. Here $L$ comes from the
[Klein polynomial](KleinOrbits.md) and $F$ from the
[reflection histogram](KleinFixed.md). For instance, at full support
$L=t^2$ and $F=t$. The $t$ fixed points give singleton classes and the
remaining $t^2-t$ Klein classes pair off. [pcc:unverified]

| Weight | Matching classes | Singletons | Pairs |
| ---: | ---: | ---: | ---: |
| 0 | 1 | 1 | 0 |
| 1 | 2 | 1 | 1 |
| 2 | 4 | 2 | 2 |
| 3 | 5 | 2 | 3 |
| 4 | $(4+3t+h)/2$ | $1+h$ | $(2+3t-h)/2$ |
| 5 | $(3t+h)/2$ | $h$ | $(3t-h)/2$ |
| 6 | $(t^2+t)/2$ | $t$ | $(t^2-t)/2$ |

[MatchingPolynomial.lean](MatchingPolynomial.lean) gives all three
columns in `matching_histograms`, including zero outside the table.
The theorem `matching_polynomial` identifies the sum of the weight
monomials over the quotient with $P(X)$.

## Independent checks

[matching_orbits.rs](matching_orbits.rs) builds three partitions by
generator traversal and individual scales. It uses adjacent swaps for
joint classes and two double transpositions for Klein classes. For the
chosen matching it uses swaps inside either edge and a permutation
exchanging the edges. A second calculation filters all vertex
permutations for matching preservation and applies all allowed tuples
to one representative of each matching class. It checks containment
and coverage of every generated class. The program also verifies the
reflection quotient on every vector, the local breakdown over every
joint orbit and every histogram cell. The extension fields use
$i^2=i+1$ over the binary field and $i^2=-1$ over the ternary field.
[pcc:unverified]

Rust 1.78.0 and 1.100.1 agreed on 669,604 vectors, 119 joint classes,
243 matching classes, 400 Klein classes and 23,720,552 tuple images.
The cube-root column counts the solutions to $x^3=1$ in each field.
[pcc:unverified]

```text
Q cube_roots vectors joint matching klein singles pairs tuple_images
2 1 64 11 19 28 10 9 152
3 1 729 14 25 37 13 12 6400
4 3 4096 16 30 48 12 18 58320
5 1 15625 19 38 61 15 23 311296
7 3 117649 26 55 93 17 38 3421440
9 1 531441 33 76 133 19 57 19922944
```

## Reproduction

Use Lean 4.35.0 and Mathlib `56a005855ea17e0b0958f73ec801ae140b0a1679`.
Set `MATHLIB_PROJECT` to the absolute path of the
[pinned Lake project](README.md#reproduction) and run from the repository
root. The commands rebuild dependencies. Local replay used cached
imports and a fresh output directory for the four new modules. [pcc:unverified]

```sh
set -eu
study="$PWD/experiments/prime-field-auxiliary-ic/chebyshev-local-20261211"
build=$(mktemp -d)
cd "$study"
sha256sum MatchingGroup.lean MatchingClasses.lean MatchingFibers.lean MatchingPolynomial.lean matching_orbits.rs KleinFixedHistograms.lean KleinLocalCounts.lean KleinReflection.lean KleinGroup.lean
rustc -O --edition 2021 -D warnings matching_orbits.rs -o "$build/matching_orbits"
"$build/matching_orbits"
cd "$MATHLIB_PROJECT"
export LEAN_PATH="$build"
for module in LocalDimension Sharpness DualModel Sparse Layers Higher MiddleRank Spectrum \
    PairCounts SingularCounts TriangleCounts RankCounts Couplings WeightCounts LocalTotals DimensionCounts \
    SquareOperator ThirdRoots PlaneCounts JointRanks ProductSwap SupportSwap SupportCounts \
    DiagonalAction DiagonalInvariants FullOrbits PairFibers OrbitSizes OrbitHistogram \
    VariablePerms LabelStabilizers CombinedClasses PermutationCounts \
    EdgeRelabel SupportGraphs InversionClasses TwoProducts GraphFibers AllOrbitCounts \
    JointStabilizers LabelledSupports OuterSizes ReciprocalSizes JointSizeLaw \
    TupleKernel SharpOrbits ExtremalDiamonds ExtremalCounts \
    CyclePositions WeightedSolutions WeightedCounts EdgeFixedCounts \
    CycleSupport ExactCycleCounts CycleEnumerator EdgeEnumerator \
    WeightedBurnside BurnsideCounts BurnsidePolynomial \
    DiagonalPermutations ScaleFibers ScalePolynomials \
    FixedFullLabels FixedFullCounts VertexCycleTable \
    StableMasks MaskRatios MaskPolynomial \
    MaskTerms CycleRows FivePolynomials \
    EvenClasses EvenBurnside EvenPolynomial \
    OddRelabelling OrbitSplitting SplitPolynomial \
    OddMatchings SplitProducts DirectSplit \
    SplitLabelCounts SplitMaskCounts SplitVectors \
    EvenVectorSizes ParityStabilizers EvenSizeLaw \
    EvenSharp EvenKernel EvenExtremeCounts \
    KleinGroup KleinBurnside KleinPolynomial KleinRotation KleinSplitting \
    KleinMasks KleinProducts DirectKlein KleinMaskCounts KleinVectors \
    KleinReflection DirectRefinement TwoKleinClasses RefinementCounts \
    KleinFixedPoints KleinLocalCounts JointMultiplicityCounts KleinFixedHistograms \
    MatchingGroup MatchingClasses MatchingFibers MatchingPolynomial
do
  lake env lean -R "$study" -o "$build/$module.olean" "$study/$module.lean"
done
lake env leanchecker -v MatchingGroup MatchingClasses MatchingFibers MatchingPolynomial
```

<details>
<summary>SHA-256 checksums, theorem audits and kernel replay</summary>

```text
89a286bed2eb10c86669adf8cb19c96211f8eae58e107b03308b04b70bf182d1  MatchingGroup.lean
209dcc779fcad9bf056499045f82e36f1447137e1af3dd9e6287c31ba59e35f8  MatchingClasses.lean
094f1072ff35f38a60a2cbabf807646ccb3401202c9006c26f16c3a45c1e3349  MatchingFibers.lean
663f8cd74b7dd113d883a0a5a1d9a3219e9ccb8f9c2fba92ba4be148ee9fb731  MatchingPolynomial.lean
ef001fb0d8f2f8ecf2931708f143b6ee5f59f1ed9990a3d36d92887272e7ee06  matching_orbits.rs
4c88aba52050afba61f61b06c75a6273eb7c072150f87b1e7b5b01e688572f13  KleinFixedHistograms.lean
c236c903b5c229ff05afd034a2981ad570db75136e77f51dd619b0ea1851085f  KleinLocalCounts.lean
be9fba81de2dc79772d57c6db07853f79be8129b25b46762dc4ff17de249e002  KleinReflection.lean
d0862f7c85c19d88ec91eae2164c6f9e93d5353e880dd16519722284ddec3f7c  KleinGroup.lean

'ChebyshevLocal.preserves_coset' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.preserves_disjoint' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.preserves_first_mul' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.matching_mem' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.klein_matching' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.matching_cosets' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.matching_card' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.matching_equivalence' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.matching_eq' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.matching_diagonal_iff' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.matching_vector_iff' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.forget_matching_vector' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.matching_weight_mk' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.matching_vector_weight' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.matching_multiplicity' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.matching_one_or_two' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.matching_partition' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.matching_total' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.matching_lift' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.matching_weighted' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.matching_singletons' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.matching_over_single' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.matching_over_weighted' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.matching_local' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.matching_expansion' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.matching_single_bin' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.matching_bin_total' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.matching_bin_weighted' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.matching_table_solve' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.matching_histograms' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.matching_polynomial' depends on axioms: [propext, Classical.choice, Quot.sound]
replaying MatchingPolynomial
replaying MatchingFibers
replaying MatchingClasses
replaying MatchingGroup
```

</details>
