# Order-three lifts with nonidentity projection

Let $G=D\rtimes H$ be the [effective group](EffectiveGroup.md) over
a field $K$, with $D=(K^\times)^4$ and $H\le S_4$. This result
classifies elements of order three whose vertex projection is
nonidentity. Diagonal elements of order three are outside this count.

For finite $K$ put $Q=\lvert K\rvert$, $t=Q-1$ and $g=\gcd(3,t)$.
Above each $H$-conjugacy class of three-cycles of size $a$ there
are exactly $g$ full conjugacy classes. Each has size $at^2$.

| Vertex group | Classes | Size per class | Elements |
| --- | ---: | ---: | ---: |
| Klein | 0 | — | 0 |
| Preserving the first matching | 0 | — | 0 |
| Full | $g$ | $8t^2$ | $8gt^2$ |

For the full group, characteristic three gives one class. In
characteristic two with $Q=2^m$, there are three classes for even
$m$ and one for odd $m$. In particular the binary field gives one
class of eight elements.

## Cube test and diagonal normal form

Use the split coordinates $x=(d,h)$ with $d=(u,a,b,c)$ and
vertex factors $v=(1,a,b,c)$. Write $\alpha_h$ for the normalized
relabeling. Multiplication gives the criterion over any field

$$
x^3=1 \quad\Longleftrightarrow\quad h^3=1
\quad\text{and}\quad d\,\alpha_h(d)\,\alpha_{h^2}(d)=1.
$$

If $h\ne1$, it must be a three-cycle. When it fixes zero, either
orientation gives the tuple $(u^3,abc,abc,abc)$ for the product.
Thus $u^3=1$ and $abc=1$. For $h=(123)$ the action sends
$(u,a,b,c)$ to $(u,c,a,b)$. Conjugating the model with tuple
$(u,1,1,1)$ by the diagonal $e=(1,a,ab,1)$ multiplies that tuple by
$e/\alpha_h(e)$ and gives exactly $(u,a,b,c)$.

For any three-cycle choose $w$ taking $h$ to $(123)$ by conjugation.
In the relabeled tuple put $r$ equal to the common factor. Equivalently,
if $f$ is the unique fixed vertex of $h$, normalization gives
$r=u v_f^2$. In those coordinates construct the preceding diagonal
witness and transport it back by $\alpha_{w^{-1}}$. The model
$(r,1,1,1)$ is fixed by every vertex relabeling. Its common factor
cannot change under diagonal conjugation in the standard fiber, so
two such models in the same fiber are diagonally conjugate exactly
when their labels agree. This also gives uniqueness independent of
the chosen change of labels. The proof uses classical choice for $w$.

## Full conjugacy and size

Two lifts are conjugate in $G$ exactly when their projections are
conjugate **in $H$** and their cube-root labels agree. Write
$e_x,e_y$ for the witnesses taking the models to $x,y$. If $w\in H$
takes the first projection to the second, then
$e_y\,\sigma(w)\,e_x^{-1}$ is a conjugator, with $\sigma$ the pure
vertex section. Conversely any full conjugator factors as a diagonal
and a pure vertex element. The latter carries a model to the model
with the same label over the conjugate projection. Uniqueness then
forces the labels to agree.

For $(123)$ the fixed diagonal subgroup consists of the tuples
$(u,a,a,a)$, of order $t^2$. Every diagonal orbit in the fiber
therefore has size $t^4/t^2=t^2$. A full class intersects each
conjugate projection fiber in one such orbit. The label set is the
kernel of cubing on the cyclic unit group and has order $g$.

## Lean proof map

- [CubeCriterion](CubeCriterion.lean) gives `cube_iff`, the permutation
  test `three_row` and both orientations of `cube_test_at_zero`.
- [CubeTransport](CubeTransport.lean) gives the transported witness and
  `cube_scalar_unique`. [CubeNormalForms](CubeNormalForms.lean) gives
  `cycle_realizes`, `cycle_conjugator` and `cycle_label_iff`.
- [CubeConjugacy](CubeConjugacy.lean) gives `cycle_full_iff` and
  `cycle_full_conjugator`. [CubeClassSizes](CubeClassSizes.lean)
  derives `cube_diag_size` and `cube_class_size`.
- [CubeClassCounts](CubeClassCounts.lean) counts the fibers on actual
  conjugacy classes. [CubeTotals](CubeTotals.lean) specializes the
  counts and [CubeElements](CubeElements.lean) counts individual maps.

## Independent enumeration

[pcc:unverified] The [Rust checker](projected_threes.rs) cubes maps
on basis images. It normalizes at the fixed vertex and solves for
diagonal factors directly around the moving cycle. It checks the
witness equation for every qualifying lift and enumerates both
diagonal and full orbits by composition. A cyclic subgroup generated
by a three-cycle tests two distinct vertex conjugacy classes within
the same permutation type.

[pcc:unverified] Rust 1.78.0 and 1.100.1 agreed on 224,094 maps
across 24 cases with overlapping groups counted separately. The
2,200 qualifying lifts gave 100 diagonal orbits and 30 full classes.
The extension models of orders four and nine use $i^2=i+1$ and
$i^2=-1$ respectively.

```text
Q=2 Klein maps=4 projected=0 diagonal_orbits=0 classes=0
Q=2 matching maps=8 projected=0 diagonal_orbits=0 classes=0
Q=2 full maps=24 projected=8 diagonal_orbits=8 classes=1
Q=2 cyclic maps=3 projected=2 diagonal_orbits=2 classes=2
Q=3 Klein maps=64 projected=0 diagonal_orbits=0 classes=0
Q=3 matching maps=128 projected=0 diagonal_orbits=0 classes=0
Q=3 full maps=384 projected=32 diagonal_orbits=8 classes=1
Q=3 cyclic maps=48 projected=8 diagonal_orbits=2 classes=2
Q=4 Klein maps=324 projected=0 diagonal_orbits=0 classes=0
Q=4 matching maps=648 projected=0 diagonal_orbits=0 classes=0
Q=4 full maps=1944 projected=216 diagonal_orbits=24 classes=3
Q=4 cyclic maps=243 projected=54 diagonal_orbits=6 classes=6
Q=5 Klein maps=1024 projected=0 diagonal_orbits=0 classes=0
Q=5 matching maps=2048 projected=0 diagonal_orbits=0 classes=0
Q=5 full maps=6144 projected=128 diagonal_orbits=8 classes=1
Q=5 cyclic maps=768 projected=32 diagonal_orbits=2 classes=2
Q=7 Klein maps=5184 projected=0 diagonal_orbits=0 classes=0
Q=7 matching maps=10368 projected=0 diagonal_orbits=0 classes=0
Q=7 full maps=31104 projected=864 diagonal_orbits=24 classes=3
Q=7 cyclic maps=3888 projected=216 diagonal_orbits=6 classes=6
Q=9 Klein maps=16384 projected=0 diagonal_orbits=0 classes=0
Q=9 matching maps=32768 projected=0 diagonal_orbits=0 classes=0
Q=9 full maps=98304 projected=512 diagonal_orbits=8 classes=1
Q=9 cyclic maps=12288 projected=128 diagonal_orbits=2 classes=2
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
sha256sum CubeCriterion.lean CubeTransport.lean CubeNormalForms.lean CubeConjugacy.lean CubeClassSizes.lean CubeClassCounts.lean CubeTotals.lean CubeElements.lean projected_threes.rs EffectiveSplit.lean DiagonalOrbitSizes.lean ProjectedConjugacy.lean
rustc -O --edition 2021 -D warnings projected_threes.rs -o "$build/projected_threes"
"$build/projected_threes"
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
    ConjugacySizes ProjectedSizes VertexClassSizes WordClassSizes InvolutionCentralizers \
    InvolutionHistogram KernelHistogram ProjectionHistogram ProjectionRows HistogramFormulas HistogramCollisions \
    CubeCriterion CubeTransport CubeNormalForms CubeConjugacy CubeClassSizes CubeClassCounts CubeTotals CubeElements
do
  lake env lean -R "$study" -o "$build/$module.olean" "$study/$module.lean"
done
lake env leanchecker -v CubeCriterion CubeTransport CubeNormalForms CubeConjugacy CubeClassSizes CubeClassCounts CubeTotals CubeElements
```

<details>
<summary>Source digests, axiom reports and kernel replay</summary>

```text
2ca297fbc02e8141890b26c4c4758f079827f476424698f66b89572f58a310d5  CubeCriterion.lean
0d4ea77eaaada8427c6dcdb3980f912b002b936d6f7e37f80e9122a11d6ddf6a  CubeTransport.lean
be6b14a18b4d482ac82097438deec3464f6a4f18c17b9e46291a4385d4819948  CubeNormalForms.lean
5a740fc35128330ab632f18e9df8a39e4a23d8a7bd5ebafa8a1132b4cde6c108  CubeConjugacy.lean
74424b04131378d0022e0025f09e477825f7da8efa908b8cb31c909d80699023  CubeClassSizes.lean
7b47587a4f2fb40066527fa92eb5001ceb9e84573fbf38d49a7c0325568dfcd6  CubeClassCounts.lean
2b6879cd05e7fdfadc521f082580a20d7aaff0dfe62e4a19db17b81f253a6a09  CubeTotals.lean
d0b419393746eb8498fc188c2499f53ef873b83116d65b9fe44a1933b4ef646e  CubeElements.lean
1f3fa6e40362166f5851ba9c0f3bbe4b68586342f975a94e0f3a48db1372e1c0  projected_threes.rs
3f0f9a33296893d7e21b04fca444404bd1cb8fa494efecbc815d5409d7528f67  EffectiveSplit.lean
43458398989f5a8a99a644a27b23f7884ebbc94ec1bbd1298c84e604144bc2bc  DiagonalOrbitSizes.lean
fe5c0a891882f5e7da56ac2a0c0485ed003278c873f7d2dd309b350bf5746b79  ProjectedConjugacy.lean

'ChebyshevLocal.Effective.cube_iff' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.three_row' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.three_fixes_zero' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.cycle_three_action' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.cube_test_at_zero' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.cube_signs_card' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.scalar_relabel' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.cube_move' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.three_change' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.cube_shift_at_zero' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.cube_transport_normal' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.cube_scalar_unique' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.three_vertex_row' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.cube_order' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.model_coords' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.cycle_normal' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.cycle_realizes' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.cycle_witness' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.cycle_conjugator' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.model_unique' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.cycle_label_iff' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.cycle_model_move' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.cube_model_iff' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.cycle_isConj' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.cycle_full_iff' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.cycle_same_fiber' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.cycle_full_conjugator' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.class_by_slices' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.cube_fixed_card' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.cube_diag_size' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.cube_class_size' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.projected_cube' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.cube_class_bijective' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.cube_class_carrier' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.cube_classes_over' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.projected_three_total' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.no_matching_three' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.no_klein_three' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.full_three_vertex_count' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.full_three_vertex_size' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.klein_three_classes' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.matching_three_classes' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.full_three_classes' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.full_three_size' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.full_three_char_three' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.full_three_power_two' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.three_element_fiber' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.klein_no_three_elements' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.matching_no_three_elements' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.full_three_elements' depends on axioms: [propext, Classical.choice, Quot.sound]
replaying CubeElements
replaying CubeTotals
replaying CubeClassCounts
replaying CubeClassSizes
replaying CubeConjugacy
replaying CubeNormalForms
replaying CubeTransport
replaying CubeCriterion
```

</details>
