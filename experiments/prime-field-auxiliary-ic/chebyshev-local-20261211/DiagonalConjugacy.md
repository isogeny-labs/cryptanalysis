# Diagonal conjugacy of involutions

Conjugate by the normalized diagonal subgroup $D=(K^\times)^4$
of the [effective group](EffectiveGroup.md). The number of diagonal
orbits of elements of exact order two depends only on the parity of
the finite field order $Q$ for each of the three vertex groups.

| Vertex subgroup | $Q$ even, including $Q=2$ | $Q$ odd |
| --- | ---: | ---: |
| Klein | 3 | 27 |
| Preserving the first matching | 5 | 35 |
| Full vertex group | 9 | 51 |

The acting group is $D$ throughout. Allowing conjugation by vertex
permutations as well could identify more classes.

## Action and stabilizer

Work over any field. In split coordinates write $x=(d,h)$, where
$h$ belongs to the vertex subgroup $H$ and $d=(u,a,b,c)$ represents
the common factor $u$ and vertex factors $(1,a,b,c)$. Let $\alpha_h$
be the action that relabels and then normalizes the vertex factors.
The split product gives

$$
(e,1)(d,h)(e,1)^{-1}=(d\,e/\alpha_h(e),h).
$$

Thus the action preserves the projection and preserves $x^2=1$.
In a fixed fiber it multiplies the first coordinate by the image of
$e$ under the homomorphism $e\mapsto e/\alpha_h(e)$. Two lifts with
coordinates $d,d'$ are in the same orbit precisely when $d'/d$ lies
in that image. The stabilizer of every lift is

$$
D^h=\{e\in D:\alpha_h(e)=e\}.
$$

For $(12)$ the action sends $(u,a,b,c)$ to $(u,b,a,c)$, so the
fixed condition is $b=a$. For $(03)(12)$ the result is
$(uc^2,b/c,a/c,1/c)$. Fixing the first and second entries forces
$c^2=1$ and $b=ac$, which also fix the remaining two entries.
For $h'=w^{-1}hw$, the automorphism $\alpha_{w^{-1}}$ identifies
$D^h$ with $D^{h'}$. This change of labels works in the full vertex
group even when $w$ lies outside $H$. It transports the count without
merging any orbits across projections.

## Finite fields

Put $t=Q-1$ and $g=\gcd(2,t)$. There are $g$ choices for a sign
$c$ with $c^2=1$. Combine the [lift counts](EffectiveInvolutions.md)
with the orbit size $t^4/\lvert D^h\rvert$.

| Projection type | Lifts with square one | Stabilizer order | Orbit size | Orbits |
| --- | ---: | ---: | ---: | ---: |
| Identity | $g^4$ | $t^4$ | $1$ | $g^4$ |
| Transposition | $tg^2$ | $t^3$ | $t$ | $g^2$ |
| Double transposition | $t^2g$ | $t^2g$ | $t^2/g$ | $g^2$ |
| Three-cycle or four-cycle | $0$ | — | — | $0$ |

Every row concerns a single permutation. An empty fiber has no orbit.
In Lean the two unused orbit-size entries are zero, and the size
theorem requires an actual element. For the count, the identity

$$
\#\text{orbits over } h \cdot t^4 =
\#\text{lifts over }h \cdot |D^h|
$$

also holds for empty fibers. It avoids division by a zero table entry.

If $H$ has $k$ transpositions and $l$ double transpositions, summing
over projections and removing the singleton identity orbit gives
$g^4+(k+l)g^2-1$. The three groups have $k=0,2,6$ respectively and
all have $l=3$. The powers of $t$ have canceled. The remaining $g$
is one for even $Q$ and two for odd $Q$. At $Q=2$ the diagonal group
is trivial, so each involution is its own orbit.

## Lean proof map

- [pcc:unverified] [DiagonalConjugacy](DiagonalConjugacy.lean) proves `conj_translation`,
  `conj_stabilizer` and preservation of the projection and square condition.
- [FixedDiagonals](FixedDiagonals.lean) parametrizes the fixed tuples and
  transports them by arbitrary vertex relabelings.
- [DiagonalOrbitSizes](DiagonalOrbitSizes.lean) counts conjugators
  giving each orbit member and derives `diag_orbit_size`.
- [DiagonalOrbitCounts](DiagonalOrbitCounts.lean) uses sets of actual
  conjugate maps to represent orbits. The equivalence `classMembers`
  identifies each fiber of the orbit map with that orbit. The theorem
  `diagonal_class_count` gives the last column.
- [pcc:unverified] [DiagonalClassTotals](DiagonalClassTotals.lean) proves that forgetting
  the projection label is bijective on the disjoint union of fiber
  classes. The theorem `order_two_class_total` removes the identity.
- [InvolutionClasses](InvolutionClasses.lean) gives the three formulas
  and specializes them by parity, characteristic two and binary field.

## Independent enumeration

[pcc:unverified] The [Rust checker](diagonal_conjugacy.rs) squares
six basis images to select lifts. For each lift it computes every
diagonal conjugate by composition and compares the result to the
entrywise ratio of original and permuted weights. It checks the
stabilizer condition on every pair. A separate traversal removes
one orbit at a time from each fiber and checks its size, stabilizer
order and the number of classes. The traversal uses no predicted
size to select or terminate an orbit.

[pcc:unverified] The run covered 3,120 lifts across 216 fibers and
7,245,120 lift-diagonal pairs, counting overlapping groups separately.
The conjugation column excludes the second traversal. The extension
fields use $i^2=i+1$ over the binary field and $i^2=-1$ over the
field of order three. Rust 1.78.0 and 1.100.1 agreed.

```text
Q=2 Klein lifts=4 conjugations=4 order_two_classes=3
Q=2 matching lifts=6 conjugations=6 order_two_classes=5
Q=2 full lifts=10 conjugations=10 order_two_classes=9
Q=3 Klein lifts=40 conjugations=640 order_two_classes=27
Q=3 matching lifts=56 conjugations=896 order_two_classes=35
Q=3 full lifts=88 conjugations=1408 order_two_classes=51
Q=4 Klein lifts=28 conjugations=2268 order_two_classes=3
Q=4 matching lifts=34 conjugations=2754 order_two_classes=5
Q=4 full lifts=46 conjugations=3726 order_two_classes=9
Q=5 Klein lifts=112 conjugations=28672 order_two_classes=27
Q=5 matching lifts=144 conjugations=36864 order_two_classes=35
Q=5 full lifts=208 conjugations=53248 order_two_classes=51
Q=7 Klein lifts=232 conjugations=300672 order_two_classes=27
Q=7 matching lifts=280 conjugations=362880 order_two_classes=35
Q=7 full lifts=376 conjugations=487296 order_two_classes=51
Q=9 Klein lifts=400 conjugations=1638400 order_two_classes=27
Q=9 matching lifts=464 conjugations=1900544 order_two_classes=35
Q=9 full lifts=592 conjugations=2424832 order_two_classes=51
```

## Reproduction

[pcc:unverified] Set `MATHLIB_PROJECT` to the absolute path of the
[pinned Lake project](README.md#reproduction) with Lean 4.35.0 and
Mathlib `56a005855ea17e0b0958f73ec801ae140b0a1679`. From the repository
root, the commands below build the full local import chain in a temporary
directory. The recorded run used cached imports for the earlier work
and a fresh output directory for the six new modules.

```sh
set -eu
study="$PWD/experiments/prime-field-auxiliary-ic/chebyshev-local-20261211"
build=$(mktemp -d)
cd "$study"
sha256sum DiagonalConjugacy.lean FixedDiagonals.lean DiagonalOrbitSizes.lean DiagonalOrbitCounts.lean DiagonalClassTotals.lean InvolutionClasses.lean diagonal_conjugacy.rs SquareFibers.lean SquareCounts.lean InvolutionCounts.lean
rustc -O --edition 2021 -D warnings diagonal_conjugacy.rs -o "$build/diagonal_conjugacy"
"$build/diagonal_conjugacy"
cd "$MATHLIB_PROJECT"
lake build Mathlib.GroupTheory.SemidirectProduct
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
    MatchingGroup MatchingClasses MatchingFibers MatchingPolynomial \
    MatchingLifts DirectMatching MatchingMaskCounts MatchingVectors \
    KleinWidth MatchingSizes SubgroupStabilizers \
    SubgroupKernel MatchingSharp MatchingExtrema \
    DistributionMasks VectorDistributions ClassDistributions \
    SpectrumCodes SpectrumMass SpectrumOccupancy SpectrumCounts \
    SizeCoincidences SizeCounts SizeFixers SizeProjections \
    NormalizeTuples TransformFibers EffectiveStabilizers \
    EffectiveGroup EffectiveDiagonal EffectiveConjugation EffectiveSplit \
    EffectiveCenter CentralScales BinaryCenter CenterOrders \
    SquareFibers SquareParameters SquareCounts InvolutionCounts \
    DiagonalConjugacy FixedDiagonals DiagonalOrbitSizes DiagonalOrbitCounts DiagonalClassTotals InvolutionClasses
do
  lake env lean -R "$study" -o "$build/$module.olean" "$study/$module.lean"
done
lake env leanchecker -v DiagonalConjugacy FixedDiagonals DiagonalOrbitSizes DiagonalOrbitCounts DiagonalClassTotals InvolutionClasses
```

<details>
<summary>Source digests, axiom reports and kernel replay</summary>

```text
211524a0fbccad94dbfad7503356fc37ab68c854b46673b644391bbfc8c3572f  DiagonalConjugacy.lean
f709e93c6397e3967cbe699ccb70aba8efde121df8cce51cb6e0b7f9b731224f  FixedDiagonals.lean
43458398989f5a8a99a644a27b23f7884ebbc94ec1bbd1298c84e604144bc2bc  DiagonalOrbitSizes.lean
df75798100d05beed4f2a26e114b4180bd99d46554c10eafce04e8c3c9f3825c  DiagonalOrbitCounts.lean
738198c3527fc5d7c5fe36bb76e951984e571a4bc2ea6bd3c455b96e0bfab256  DiagonalClassTotals.lean
42730281ab50eec854117a5db6066617dc5dbaab680766fef67c4472a490df8c  InvolutionClasses.lean
3b68dba3bae8fd724699623a63f16b913d1074ea43e49fdeef520e9edf389ae0  diagonal_conjugacy.rs
821226186b2c6a606617a436a5de7ed9cd0e41629d93684998f26859c522e7b8  SquareFibers.lean
19c581ab403381a4f9b1ce925565538494b34552c78321675c7748810eb7adca  SquareCounts.lean
26902f224e5a421ee2d01f54b42c33cb67688d6314af39c5a82c65c76511270d  InvolutionCounts.lean

'ChebyshevLocal.Effective.conj_one_diag' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.conj_mul_diag' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.conj_projection' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.conj_square' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.conj_translation' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.conj_stabilizer' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.diagOrbit_eq' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.orbit_preserves_fiber' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.fixed_single' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.fixed_double' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.fixed_row' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.diag_card' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.fixed_identity_card' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.fixed_single_card' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.fixed_double_card' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.conj_fiber_size' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.conj_orbit_stabilizer' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.size_times_fixed' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.diag_orbit_size' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.class_mass' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.class_table_mass' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.diagonal_class_count' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.orbit_one_iff' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.square_class_iff' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.forget_bijective' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.square_class_total' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.order_two_class_total' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.klein_class_count' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.matching_class_count' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.full_class_count' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.even_class_counts' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.odd_class_counts' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.char_two_class_counts' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.binary_class_counts' depends on axioms: [propext, Classical.choice, Quot.sound]
replaying InvolutionClasses
replaying DiagonalClassTotals
replaying DiagonalOrbitCounts
replaying DiagonalOrbitSizes
replaying FixedDiagonals
replaying DiagonalConjugacy
```

</details>
