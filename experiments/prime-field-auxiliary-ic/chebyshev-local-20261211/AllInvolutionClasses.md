# Full conjugacy classes of involutions

The table counts conjugacy classes of **elements of order exactly two**
in the [effective group](EffectiveGroup.md) $G=D\rtimes H$ over a finite
field. The acting group for conjugacy is all of $G$. The kernel $D$ is
the group of normalized diagonal maps. In the last column the diagonal
contribution is zero, including over the binary field.

| Vertex subgroup $H$ | Odd characteristic, in $D$ | Odd characteristic, outside $D$ | Odd total | Characteristic two total |
| --- | ---: | ---: | ---: | ---: |
| Klein | 9 | 12 | 21 | 3 |
| Preserving the first matching | 7 | 12 | 19 | 3 |
| Full | 5 | 8 | 13 | 2 |

## Diagonal conjugacy over any field

Write the normalized tuple as $(u,a,b,c)$, with common factor $u$ and
vertex factors $(1,a,b,c)$. For a diagonal map, squaring to the identity
means that each of these coordinates is a sign, a unit whose square is
one. In characteristic two each sign is one, so this gives only the
identity.

In other characteristics, record the common sign and the set $S$ of
vertices given a negative sign. One may start with an unnormalized
assignment of four signs and divide them by the sign at vertex zero.
Reversing every vertex sign leaves the same normalized tuple. In set
notation this replaces $S$ by its complement. The common factor stays
unchanged since the normalizing sign has square one.

Conjugating a diagonal by $(e,w)$ acts by the vertex relabeling $w$
followed by normalization. The diagonal part $e$ cancels because $D$
is abelian. Thus two diagonal maps squaring to one are conjugate exactly
when the common signs agree and some $H$-relabeling takes one negative
set to the other or its complement.

Before allowing relabeling there are eight patterns up to complement.

- The empty set also represents the whole vertex set.
- Each singleton also represents the complementary triple.
- Each two-element set determines an unordered partition into two pairs.
  Choose the pair containing vertex zero as representative.

All three subgroups act transitively on singletons. The Klein subgroup
fixes all three partitions. The matching subgroup fixes one partition
and exchanges the other two. The full subgroup acts transitively on
partitions. This leaves five, four and three patterns respectively.
Each has two choices of common sign. Remove only the positive common
sign on the empty pattern to obtain the diagonal counts in the table.

## Joining the two cases

The vertex projection is a homomorphism. Conjugate maps project to
conjugate vertices, so no class in $D$ intersects a class outside it.
Every square-one map outside $D$ has exact order two. The disjoint
union of nonidentity diagonal classes and the
[classes above nonidentity projections](ProjectedConjugacy.md) therefore
parametrizes all involution classes over every field.

For a finite field of order $Q$, each nonidentity vertex conjugacy
class of order two contributes $\gcd(2,Q-1)^2$ full classes. There
are three such vertex classes for the Klein and matching groups and
two for the full vertex group. Adding the diagonal contributions gives
the totals above.

## Lean proof map

- [KernelSigns](KernelSigns.lean) gives the two sign values, their
  behavior in characteristic two and `diagonal_conj_iff`.
- [VertexWords](VertexWords.lean) lists the patterns. `word_unique`
  gives uniqueness up to simultaneous reversal, and `word_transport`
  computes renormalization after relabeling.
- [KernelWords](KernelWords.lean) represents every diagonal square-one
  map and gives `kernel_all_fields` for conjugacy.
- [SignTransversals](SignTransversals.lean) checks orbit representatives
  and counts their two choices of common sign. [DiagonalClassCounts](DiagonalClassCounts.lean)
  removes the identity even for infinite fields.
- [ClassDecomposition](ClassDecomposition.lean) gives `twosEquiv`, a
  bijection onto actual conjugacy classes of elements of order two.
- [AllInvolutionClasses](AllInvolutionClasses.lean) specializes
  `all_twos_formula` in `all_twos_odd`, `all_twos_char_two` and
  `all_twos_binary`.

## Independent enumeration

[pcc:unverified] The [Rust checker](all_involution_classes.rs)
squares each map on six basis images, excludes the identity, and
forms full conjugacy orbits by direct composition with every group
element and its inverse. It then separates classes according to
projection and checks disjointness and the counts. For every ordered
pair of diagonal involutions it compares actual orbit membership
with the sign and complement criterion.

[pcc:unverified] The 18 field-and-group cases cover 206,856 maps,
3,102 involutions, 2,700 ordered diagonal comparisons and 228 classes,
counting overlapping groups separately. The field models of orders
four and nine use $i^2=i+1$ and $i^2=-1$ respectively. Rust 1.78.0
and 1.100.1 gave identical output.

```text
Q=2 Klein maps=4 involutions=3 kernel_pairs=0 kernel_classes=0 other_classes=3 all_classes=3
Q=2 matching maps=8 involutions=5 kernel_pairs=0 kernel_classes=0 other_classes=3 all_classes=3
Q=2 full maps=24 involutions=9 kernel_pairs=0 kernel_classes=0 other_classes=2 all_classes=2
Q=3 Klein maps=64 involutions=39 kernel_pairs=225 kernel_classes=9 other_classes=12 all_classes=21
Q=3 matching maps=128 involutions=55 kernel_pairs=225 kernel_classes=7 other_classes=12 all_classes=19
Q=3 full maps=384 involutions=87 kernel_pairs=225 kernel_classes=5 other_classes=8 all_classes=13
Q=4 Klein maps=324 involutions=27 kernel_pairs=0 kernel_classes=0 other_classes=3 all_classes=3
Q=4 matching maps=648 involutions=33 kernel_pairs=0 kernel_classes=0 other_classes=3 all_classes=3
Q=4 full maps=1944 involutions=45 kernel_pairs=0 kernel_classes=0 other_classes=2 all_classes=2
Q=5 Klein maps=1024 involutions=111 kernel_pairs=225 kernel_classes=9 other_classes=12 all_classes=21
Q=5 matching maps=2048 involutions=143 kernel_pairs=225 kernel_classes=7 other_classes=12 all_classes=19
Q=5 full maps=6144 involutions=207 kernel_pairs=225 kernel_classes=5 other_classes=8 all_classes=13
Q=7 Klein maps=5184 involutions=231 kernel_pairs=225 kernel_classes=9 other_classes=12 all_classes=21
Q=7 matching maps=10368 involutions=279 kernel_pairs=225 kernel_classes=7 other_classes=12 all_classes=19
Q=7 full maps=31104 involutions=375 kernel_pairs=225 kernel_classes=5 other_classes=8 all_classes=13
Q=9 Klein maps=16384 involutions=399 kernel_pairs=225 kernel_classes=9 other_classes=12 all_classes=21
Q=9 matching maps=32768 involutions=463 kernel_pairs=225 kernel_classes=7 other_classes=12 all_classes=19
Q=9 full maps=98304 involutions=591 kernel_pairs=225 kernel_classes=5 other_classes=8 all_classes=13
```

## Reproduction

[pcc:unverified] Set `MATHLIB_PROJECT` to the absolute path of the
[pinned Lake project](README.md#reproduction) with Lean 4.35.0 and
Mathlib `56a005855ea17e0b0958f73ec801ae140b0a1679`. The recorded run
used cached imports for earlier work and a fresh build directory for
all new modules. From the repository root, the following commands
rebuild the full local import chain and replay the new modules.

```sh
set -eu
study="$PWD/experiments/prime-field-auxiliary-ic/chebyshev-local-20261211"
build=$(mktemp -d)
cd "$study"
sha256sum KernelSigns.lean VertexWords.lean KernelWords.lean SignTransversals.lean DiagonalClassCounts.lean ClassDecomposition.lean AllInvolutionClasses.lean all_involution_classes.rs ProjectionCounts.lean ProjectionFibers.lean EffectiveConjugation.lean
rustc -O --edition 2021 -D warnings all_involution_classes.rs -o "$build/all_involution_classes"
"$build/all_involution_classes"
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
    DiagonalConjugacy FixedDiagonals DiagonalOrbitSizes DiagonalOrbitCounts DiagonalClassTotals InvolutionClasses \
    UnitSquareClasses LiftForms DoubleForms TransportForms FiberForms \
    CentralizerLabels CentralizerOrbits ProjectedConjugacy ConjugacyCriterion ProjectionFibers VertexTransversals ProjectionCounts \
    KernelSigns VertexWords KernelWords SignTransversals DiagonalClassCounts ClassDecomposition AllInvolutionClasses
do
  lake env lean -R "$study" -o "$build/$module.olean" "$study/$module.lean"
done
lake env leanchecker -v KernelSigns VertexWords KernelWords SignTransversals DiagonalClassCounts ClassDecomposition AllInvolutionClasses
```

<details>
<summary>Source digests, axiom reports and kernel replay</summary>

```text
b8343c2bd9007214ae6768c2acecaa037715be4198fff96fca9dafc4ca3ec6d7  KernelSigns.lean
4888422452b7d5232a19f64e4829614b8f7dc3be96c4902e0e5cc6864340f149  VertexWords.lean
cc084ea3a1a190a718328e7b92dcb2dc16e3133afd19d2a8644193405162b36b  KernelWords.lean
6db95076f841fbc356569726f794f159af44c9d58774dda33e2235c06e7ae6c7  SignTransversals.lean
56002d0bb2424904c1de01d0c4187d71c176c6ec319ab9cb67135171820167ac  DiagonalClassCounts.lean
1d280da5b01a19721e1924b8509b2ec8895e294484e5044ded1f68ff7c87e010  ClassDecomposition.lean
88980df17fa7b6594d4079d27161fb9df425e211589135ba6c5550eb9e73f017  AllInvolutionClasses.lean
f348e758f8505b61d47202be059ed8eaa9b78a58a9084bda16a7c6e7e1ef882d  all_involution_classes.rs
18b1c2b4880deaec7d8ec4dc914ad336446ddf1b574d1cf615122d72764672c8  ProjectionCounts.lean
e3962e4faeaef5217d9a47ea8ce9406812514f57378558e7441a113b20479dbf  ProjectionFibers.lean
38025adb42a300dbcc0edac2de3abd49efb4e96dd1d4077b93b95f9d4bb7a6f1  EffectiveConjugation.lean

'ChebyshevLocal.Effective.bitSign_square' depends on axioms: [propext, Quot.sound]
'ChebyshevLocal.Effective.bitSign_ratio' depends on axioms: [propext, Quot.sound]
'ChebyshevLocal.Effective.bitSign_surj' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.bitSign_inj' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.bitSign_two' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.diagonal_square' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.diagonal_conjugate_all' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.diagonal_conj_iff' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.word_coverage' depends on axioms: [propext, Quot.sound]
'ChebyshevLocal.Effective.word_unique' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.word_action_iff' depends on axioms: [propext, Quot.sound]
'ChebyshevLocal.Effective.word_vertices' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.word_transport' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.word_kernel' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.kernel_word' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.word_relabel_iff' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.kernel_word_iff' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.kernel_char_two' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.kernel_all_fields' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.kernel_surjection' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.sign_transversal_count' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.klein_signs' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.matching_signs' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.full_signs' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.kernel_remove_one' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.kernel_class_char_two' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.klein_kernel_classes' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.matching_kernel_classes' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.full_kernel_classes' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.twosEquiv' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.disjoint_twos' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.twos_bijective' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.all_twos_total' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.all_twos_formula' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.all_twos_char_two' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.all_twos_odd' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.all_twos_binary' depends on axioms: [propext, Classical.choice, Quot.sound]
replaying AllInvolutionClasses
replaying ClassDecomposition
replaying DiagonalClassCounts
replaying SignTransversals
replaying KernelWords
replaying VertexWords
replaying KernelSigns
```

</details>
