# Involution class sizes and centralizer orders

Let $G=D\rtimes H$ be the [effective group](EffectiveGroup.md)
with $D=(K^\times)^4$ and vertex subgroup $H\le S_4$. For a finite
field of order $Q$, write $t=Q-1$, $g=\gcd(2,t)$ and $d=t^2/g$.
The following tables give the size of the conjugacy class of an
individual involution $x$ and the order of its centralizer in $G$.
Their product is $\lvert H\rvert t^4$.

## Nonidentity vertex projection

For each nonidentity projection $h$ occurring below, there are $g^2$
[full classes above its vertex conjugacy class](ProjectedConjugacy.md).
All have the indicated size. The matching group preserves the partition
with parts $\{0,1\}$ and $\{2,3\}$.

| Vertex group | Projection | Class size | Centralizer order |
| --- | --- | ---: | ---: |
| Klein | Any double transposition | $d$ | $4t^2g$ |
| Matching | Transposition | $2t$ | $4t^3$ |
| Matching | $(01)(23)$ | $d$ | $8t^2g$ |
| Matching | Other double transposition | $2d$ | $4t^2g$ |
| Full | Transposition | $6t$ | $4t^3$ |
| Full | Double transposition | $3d$ | $8t^2g$ |

For arbitrary $H$, put $a=\lvert h^H\rvert$ and $b=\lvert C_H(h)\rvert$.
The class and centralizer sizes are respectively $(at,bt^3)$ for a
transposition and $(ad,bt^2g)$ for a double transposition.

To see this, project the conjugacy class of $x$ onto the class of $h$.
Its fiber over $h$ is exactly the [diagonal orbit](DiagonalConjugacy.md)
of $x$ by the vertex centralizer result. Conjugation by a pure vertex
lift carries that fiber bijectively to the fiber over any conjugate of
$h$. This gives the class size by multiplication. The full centralizer
order follows by canceling the class size in the orbit-stabilizer
identity. Equivalently it is $b$ times the number of diagonals fixed
by $h$.

In characteristic two, $g=1$. Over the binary field $t=1$ as well,
so both sizes reduce to those of the projected permutation.

## Diagonal involutions

There are no diagonal involutions in characteristic two. Otherwise the
[vertex sign pattern](AllInvolutionClasses.md) consists of the negative
vertices up to complement. The common sign is fixed under conjugation.
Distinct normalized patterns give distinct maps for that sign. Thus
the full class has size $n$, the size of the pattern orbit under $H$,
and centralizer order $\lvert H\rvert t^4/n$.

| Sign pattern | Klein $n$ | Matching $n$ | Full $n$ |
| --- | ---: | ---: | ---: |
| Empty, negative common sign | 1 | 1 | 1 |
| Singleton | 4 | 4 | 4 |
| Pair partition $01,23$ | 1 | 1 | 3 |
| Other pair partition | 1 | 2 | 3 |

Both common signs occur for each nonempty pattern. The empty pattern
with positive common sign gives the identity and is excluded.

Distinct projection types can give the same size. For example, when
$Q=5$ in the full group, $6t=3d=24$. Each projection type contributes
four classes of this size. Conjugation cannot identify the two types
since their projections have different cycle structures.

## Lean proof map

- [ConjugacySizes](ConjugacySizes.lean) defines `conjSize` using
  `IsConj` and `centralOrder` using the centralizer subgroup. It counts
  conjugators over each target and derives `class_product`.
- [pcc:unverified] [ProjectedSizes](ProjectedSizes.lean) proves the fiber calculation
  in `projection_slice` and the two general formulas in
  `projected_class_size` and `projected_central_order`.
- [VertexClassSizes](VertexClassSizes.lean) computes the vertex data
  by counting commuting permutations in each subgroup.
- [WordClassSizes](WordClassSizes.lean) identifies the actual class
  with the orbit of a pattern in `pattern_bijective` and computes all
  eight pattern sizes for each subgroup.
- [InvolutionCentralizers](InvolutionCentralizers.lean) specializes
  both sizes to each group. The theorems `char_two_lift_orders` and
  `binary_lift_orders` give the small-characteristic reductions.

## Independent enumeration

[pcc:unverified] The [Rust checker](involution_centralizers.rs)
selects involutions by squaring the six basis images. It forms each
orbit by direct conjugation with every map. For every member it counts
all commuting maps by comparing the two compositions in opposite
orders. It checks both predictions separately, the class product
and the total number of classes. The output maps each class size to
its multiplicity, adding contributions when sizes coincide.

[pcc:unverified] The two runs with Rust 1.78.0 and 1.100.1 agreed.
Each covered 3,102 involutions and 97,399,800 commutation tests
across 18 cases, counting overlapping groups separately. The extension
models use $i^2=i+1$ over the binary field and $i^2=-1$ over the field
of order three.

```text
Q=2 Klein involutions=3 pairs=12 sizes={1: 3}
Q=2 matching involutions=5 pairs=40 sizes={1: 1, 2: 2}
Q=2 full involutions=9 pairs=216 sizes={3: 1, 6: 1}
Q=3 Klein involutions=39 pairs=2496 sizes={1: 7, 2: 12, 4: 2}
Q=3 matching involutions=55 pairs=7040 sizes={1: 3, 2: 6, 4: 10}
Q=3 full involutions=87 pairs=33408 sizes={1: 1, 3: 2, 4: 2, 6: 4, 12: 4}
Q=4 Klein involutions=27 pairs=8748 sizes={9: 3}
Q=4 matching involutions=33 pairs=21384 sizes={6: 1, 9: 1, 18: 1}
Q=4 full involutions=45 pairs=87480 sizes={18: 1, 27: 1}
Q=5 Klein involutions=111 pairs=113664 sizes={1: 7, 4: 2, 8: 12}
Q=5 matching involutions=143 pairs=292864 sizes={1: 3, 2: 2, 4: 2, 8: 8, 16: 4}
Q=5 full involutions=207 pairs=1271808 sizes={1: 1, 3: 2, 4: 2, 24: 8}
Q=7 Klein involutions=231 pairs=1197504 sizes={1: 7, 4: 2, 18: 12}
Q=7 matching involutions=279 pairs=2892672 sizes={1: 3, 2: 2, 4: 2, 12: 4, 18: 4, 36: 4}
Q=7 full involutions=375 pairs=11664000 sizes={1: 1, 3: 2, 4: 2, 36: 4, 54: 4}
Q=9 Klein involutions=399 pairs=6537216 sizes={1: 7, 4: 2, 32: 12}
Q=9 matching involutions=463 pairs=15171584 sizes={1: 3, 2: 2, 4: 2, 16: 4, 32: 4, 64: 4}
Q=9 full involutions=591 pairs=58097664 sizes={1: 1, 3: 2, 4: 2, 48: 4, 96: 4}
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
sha256sum ConjugacySizes.lean ProjectedSizes.lean VertexClassSizes.lean WordClassSizes.lean InvolutionCentralizers.lean involution_centralizers.rs ProjectedConjugacy.lean KernelWords.lean DiagonalOrbitSizes.lean
rustc -O --edition 2021 -D warnings involution_centralizers.rs -o "$build/involution_centralizers"
"$build/involution_centralizers"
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
    KernelSigns VertexWords KernelWords SignTransversals DiagonalClassCounts ClassDecomposition AllInvolutionClasses \
    ConjugacySizes ProjectedSizes VertexClassSizes WordClassSizes InvolutionCentralizers
do
  lake env lean -R "$study" -o "$build/$module.olean" "$study/$module.lean"
done
lake env leanchecker -v ConjugacySizes ProjectedSizes VertexClassSizes WordClassSizes InvolutionCentralizers
```

<details>
<summary>Source digests, axiom reports and kernel replay</summary>

```text
e5978971ef488330d4e5178329a45728ca1406f58c3e13e4d73bc3efe7819287  ConjugacySizes.lean
d6590b9cf0797636c393084974987134f8c839cd133069581e5d58195159e815  ProjectedSizes.lean
cda23a5f05b986235c9c827afa28a2bbfdec656a07c651169216b808629ee998  VertexClassSizes.lean
5424e6756b6a331eaaf5ddee2d58c3ea1f4b90d9669b1a35490475322320b758  WordClassSizes.lean
901a60dfd583f4317f197c3e6a1d3bd3a01b1ca8e34b91812841cd6e9a79dbaa  InvolutionCentralizers.lean
fc3229b99eb0d369a33ee4f071a32624a65e2a412f376ffba095bb22318fbfdd  involution_centralizers.rs
fe5c0a891882f5e7da56ac2a0c0485ed003278c873f7d2dd309b350bf5746b79  ProjectedConjugacy.lean
cc084ea3a1a190a718328e7b92dcb2dc16e3133afd19d2a8644193405162b36b  KernelWords.lean
43458398989f5a8a99a644a27b23f7884ebbc94ec1bbd1298c84e604144bc2bc  DiagonalOrbitSizes.lean

'ChebyshevLocal.Effective.conjugator_count' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.class_product' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.central_formula' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.class_formula' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.effective_order' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.effective_central' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.orbit_as_slice' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.projection_slice' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.projected_class_size' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.projected_central_order' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.single_class_orders' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.double_class_orders' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.vertex_commuters' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.klein_order' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.matching_order' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.all_vertex_order' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.klein_vertex_orders' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.matching_vertex_orders' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.full_vertex_orders' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.word_injective' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.pattern_bijective' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.word_class_size' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.word_central_order' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.diagonal_class_orders' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.pattern_tally' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.klein_pattern_size' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.matching_pattern_size' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.full_pattern_size' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.lift_orders' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.klein_lift_orders' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.matching_lift_orders' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.full_lift_orders' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.char_two_lift_orders' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.binary_lift_orders' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.klein_word_orders' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.matching_word_orders' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.full_word_orders' depends on axioms: [propext, Classical.choice, Quot.sound]
replaying InvolutionCentralizers
replaying WordClassSizes
replaying VertexClassSizes
replaying ProjectedSizes
replaying ConjugacySizes
```

</details>
