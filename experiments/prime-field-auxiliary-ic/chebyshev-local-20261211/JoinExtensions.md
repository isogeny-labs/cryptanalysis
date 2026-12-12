# Extending triangles of whole joins

Fix a reversible vertex three-cycle $h$ in $H\le S_4$ and a field
$K$. Represent each whole join above $\langle h\rangle$ by its
[oriented lift](JoinAdjacency.md) with normalized unit triple
$(a,b,c)$ satisfying $abc=1$. Distinct joins are adjacent when an
involution inverts both rotations, equivalently when their triples
agree in one position. A triangle consists of three pairwise
adjacent joins. An extension is a fourth join adjacent to all three.

The [triple intersection criterion](JoinTriples.md) distinguishes
aligned triangles, whose triples agree in a single common position,
from triangles with only pairwise inverters. For an edge, call its
two unmatched ratios the quotients of the corresponding unequal
entries of its endpoint triples, using the same orientation for both.

| Triangle | All possible fourth joins | Count over a field of order $Q$ |
| --- | --- | ---: |
| Aligned | Other joins on its common coordinate line | $Q-4$ |
| Nonaligned, unmatched ratios equal | Unique completion by signs | $1$ |
| Nonaligned, unmatched ratios unequal | None | $0$ |

For a nonaligned triangle the test gives the same answer on each
edge. Equal unmatched ratios necessarily equal the same nontrivial
unit of order two. There are no exceptional completions in
characteristic two.

## Why the aligned case stays on its line

A coordinate line consists of all triples with one specified entry
fixed. Suppose three distinct triples on such a line admit a fourth
neighbor outside the line. It must match each of them in one of the
two remaining positions. Two matches must use the same position,
forcing two of the original triples to agree twice. Two entries
determine the third, a contradiction. Conversely every other triple
on the line is adjacent to all three. Choosing any second coordinate
freely parametrizes the line by the units. Deleting the original
triangle leaves $(Q-1)-3$ extensions.

## Why a nonaligned triangle has at most one completion

Name the vertices $x,y,z$. Order the three positions as $i,j,k$
according to the edges $xy,xz,yz$ on which they agree. These
positions are distinct by nonalignment. Write $x=(a,b,c)$ in this
order. The first two vertices and their unmatched ratios have form

$$
x=(a,b,c),\qquad y=(a,rb,sc),\qquad rs=1,\quad r,s\ne 1.
$$

The last equality follows from the product-one constraint. The third
vertex must be $z=(ra,b,sc)$ because it shares the second entry of
$x$ and the third of $y$.

A fourth vertex $w$ cannot share the first entry of $x,y$.
Otherwise $x,y,w$ would be aligned and the preceding argument would
force $z$ onto their line. The matches of $w$ with $x,y$ must use
the remaining positions in opposite order to those of $z$, since
using the same order would reproduce $z$. Thus the only candidate is

$$
w=(sa,rb,c).
$$

The candidate differs from each of $x,y,z$. Its only possible match
with $z$ is the first entry, and that match occurs precisely when
$r=s$. Since $rs=1$ and $r\ne 1$, this is equivalent to $r$ having
order two. Interchanging the endpoints inverts both ratios and does
not affect the test. Permuting the three vertices gives the
criterion for each of their edges.

## Sign triples and small fields

A nontrivial square root of unity in a field is $-1$. Therefore the
exceptional four triples are exactly

$$
(a,b,c),\quad(a,-b,-c),\quad(-a,b,-c),\quad(-a,-b,c).
$$

They are the coordinatewise translate by $(a,b,c)$ of all sign
triples with product one. In characteristic three the entries
of the last three triples are $(a,2b,2c)$, $(2a,b,2c)$ and
$(2a,2b,c)$ in the field. This description works over extension
fields of characteristic three as well.

[pcc:unverified] Over the field of order 2 there is just one join
and no triangle. Over the field of order 3 the graph is complete
on four vertices and every triangle extends uniquely by signs.
Over the field of order 4 an aligned triangle exhausts its line,
and the unit group has odd order, so no triangle extends.

## Lean results

| Module | Main results |
| --- | --- |
| [TriangleLines](TriangleLines.lean) | `aligned_fourth`, `line_extension_iff` |
| [TriangleFrames](TriangleFrames.lean) | `frame_exists`, `fourth_axes`, `fourth_unique` |
| [TriangleRatios](TriangleRatios.lean) | `edge_reciprocal`, `triangle_ratio`, `opposite_ratio`, `opposite_vertices` |
| [TriangleCriterion](TriangleCriterion.lean) | `fourth_ratio_iff`, `equal_ratio_order`, `extension_criterion`, `no_exceptional_two` |
| [TriangleSigns](TriangleSigns.lean) | `fourth_patterns`, `sign_translate_eq`, `exceptional_translate` |
| [TriangleThree](TriangleThree.lean) | `fourth_three`, `all_sign_edges` |
| [ExtensionCounts](ExtensionCounts.lean) | `furtherPoints`, `aligned_count`, `nonaligned_count`, `extension_count` |
| [SmallExtensions](SmallExtensions.lean) | `no_triangle_field_two`, `extension_field_three`, `extension_field_four` |

## Independent enumeration

[pcc:unverified] The [Rust verifier](join_extensions.rs) extends
[the triple tests](join_triples.rs) over all 30 vertex subgroups
and fields of orders 2, 3, 4, 5, 7 and 9. It builds neighbor sets
from intersections of joins on actual basis images. For each
triangle it intersects the three neighbor sets. For aligned
triangles it checks the count and the shared coordinate of every
extension. For other triangles it checks the unmatched ratios on
each edge, the order-two condition and the number of extensions.
For each exceptional completion it compares the actual four triples
with the entire set obtained by multiplying by product-one signs.

[pcc:unverified] Rust 1.78.0 and 1.100.1 agreed on all 19,672
triangles. The 14,088 aligned triangles contributed 62,784 extensions
(`line_extensions`), and the 5,584 nonaligned triangles contributed
960 (`exceptional`). These columns count a triangle together with
a fourth join, so each four-vertex clique contributes four times.
Totals sum over all field and vertex-group cases.

```text
Q=2 distinct=8 orbits=5 maps=143 lifts=32 separate=16 eligible=16 inverters=48 incidences=16 central=5 products=30 normalizers=8 commutators=180 twists=48 pairs=0 intermediate=16 flags=0 point_pairs=0 line_pairs=0 complements=0 autos=0 images=0 kernels=0 ambient=48 stable=30 classes=10 conjugates=16 checks=96 same_only=0 same_extra=0 different_only=0 different_extra=6 triple_checks=0 joint=0 pairwise_only=0 line_extensions=0 exceptional=0
Q=3 distinct=128 orbits=20 maps=2288 lifts=128 separate=64 eligible=64 inverters=768 incidences=256 central=80 products=480 normalizers=32 commutators=11520 twists=3072 pairs=192 intermediate=512 flags=672 point_pairs=672 line_pairs=672 complements=96 autos=768 images=192 kernels=128 ambient=768 stable=120 classes=80 conjugates=512 checks=12288 same_only=0 same_extra=48 different_only=0 different_extra=96 triple_checks=32 joint=0 pairwise_only=32 line_extensions=0 exceptional=32
Q=4 distinct=72 orbits=5 maps=11583 lifts=864 separate=432 eligible=144 inverters=432 incidences=144 central=45 products=270 normalizers=72 commutators=14580 twists=432 pairs=0 intermediate=144 flags=0 point_pairs=0 line_pairs=0 complements=0 autos=0 images=0 kernels=0 ambient=3888 stable=270 classes=10 conjugates=144 checks=7776 same_only=72 same_extra=216 different_only=324 different_extra=162 triple_checks=672 joint=72 pairwise_only=144 line_extensions=0 exceptional=0
Q=5 distinct=512 orbits=20 maps=36608 lifts=512 separate=256 eligible=256 inverters=3072 incidences=1024 central=320 products=1920 normalizers=128 commutators=184320 twists=12288 pairs=768 intermediate=2048 flags=2688 point_pairs=2688 line_pairs=2688 complements=384 autos=3072 images=768 kernels=512 ambient=12288 stable=480 classes=80 conjugates=2048 checks=196608 same_only=384 same_extra=576 different_only=768 different_extra=768 triple_checks=4480 joint=384 pairwise_only=384 line_extensions=384 exceptional=128
Q=7 distinct=1152 orbits=20 maps=185328 lifts=3456 separate=1728 eligible=576 inverters=6912 incidences=2304 central=720 products=4320 normalizers=288 commutators=933120 twists=27648 pairs=1728 intermediate=4608 flags=6048 point_pairs=6048 line_pairs=6048 complements=864 autos=6912 images=1728 kernels=1152 ambient=62208 stable=1080 classes=80 conjugates=4608 checks=995328 same_only=2880 same_extra=2160 different_only=5184 different_extra=2592 triple_checks=57120 joint=2880 pairwise_only=1440 line_extensions=8640 exceptional=288
Q=9 distinct=2048 orbits=20 maps=585728 lifts=2048 separate=1024 eligible=1024 inverters=12288 incidences=4096 central=1280 products=7680 normalizers=512 commutators=2949120 twists=49152 pairs=3072 intermediate=8192 flags=10752 point_pairs=10752 line_pairs=10752 complements=1536 autos=12288 images=3072 kernels=2048 ambient=196608 stable=1920 classes=80 conjugates=8192 checks=3145728 same_only=10752 same_extra=5376 different_only=18432 different_extra=6144 triple_checks=333312 joint=10752 pairwise_only=3584 line_extensions=53760 exceptional=512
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
sha256sum TriangleLines.lean TriangleFrames.lean TriangleRatios.lean TriangleCriterion.lean TriangleSigns.lean TriangleThree.lean ExtensionCounts.lean SmallExtensions.lean join_extensions.rs TripleAxes.lean NeighborLines.lean SmallJoinGraphs.lean
rustc -O --edition 2021 -D warnings join_extensions.rs -o "$build/join_extensions"
"$build/join_extensions"
cd "$MATHLIB_PROJECT"
lake build Mathlib.GroupTheory.SemidirectProduct Mathlib.GroupTheory.SpecificGroups.Dihedral Mathlib.GroupTheory.IndexNormal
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
    CubeCriterion CubeTransport CubeNormalForms CubeConjugacy CubeClassSizes CubeClassCounts CubeTotals CubeElements \
    CubeColors ColorCycles ColorOrbits ColorCounts ThreeDecomposition ThreeElementCounts ThreeProfiles \
    ThreeInversion CyclicGenerators GeneratorPairs AlternatingCycles InversionAverage RealThreeClasses InversionTotals \
    StrongInversion StrongCycles FourCycleWords StrongObstruction FourPatterns WeakNormalForm StrongTotals \
    VertexReversers ReverserSigns SectionInverters SectionOrbits LiftInverters InverterOrbits InverterCounts \
    DihedralLift SixStructure SixReflections SixExhaustion SixFusion SixCounts \
    SubgroupConjugation SixFamily SixIntersections SixNormalizers SixGlobalCounts SixFullGroup \
    SixCentralizer InnerSixAction SixDirectProduct SixCenterStructure SixCenterCounts \
    RotationNormalizer RotationCommutators NormalizerTower NormalizerClasses NormalizerMultiplicities \
    CentralTwos CentralTwists TwistFiber CentralJoin PairJoin WholeFiberJoin \
    JoinQuotient IntervalFactors IntervalProducts IntervalLines IntervalSix IntervalPairs IntervalTwelve FiberInterval \
    FanoLayers FanoMeets FanoJoins FanoLines FanoPencils FanoDirections FanoPlane \
    FanoPairAction FanoExtensions FanoAutomorphisms FanoRestriction FanoKernel FanoKlein FanoAmbient \
    IntervalSquares IntervalCentralizers IntervalCentralProduct IntervalOrbits IntervalTotals \
    JoinMeetSquares JoinMeetInverters JoinMeetCoset SharedDiagonals JoinMeetSigns JoinMeetOrders \
    LiftPairs LiftRatios LiftSwaps LiftAdjacency LiftNeighbors LiftDegrees LiftJoins \
    TripleAxes TripleInverters TripleOrders NeighborCrossings NeighborLines NeighborCounts SmallJoinGraphs \
    TriangleLines TriangleFrames TriangleRatios TriangleCriterion TriangleSigns TriangleThree ExtensionCounts SmallExtensions
do
  lake env lean -R "$study" -o "$build/$module.olean" "$study/$module.lean"
done
lake env leanchecker -v TriangleLines TriangleFrames TriangleRatios TriangleCriterion TriangleSigns TriangleThree ExtensionCounts SmallExtensions
```

<details>
<summary>Source digests, axiom reports and kernel replay</summary>

```text
563bd5f40ce05f39e94c40a0ce8d29f92eb8b1696b0fbf8a5c8e7df07d196186  TriangleLines.lean
2cdb9971bdfd430aaf20f842be258a822602480a87c889da4ca9655e5850678d  TriangleFrames.lean
444f1cc166cf1cf5fd66a280e67b12ec6c73ef23589f8036f9fde210bf4a543b  TriangleRatios.lean
ff9e3cbdb4d463521eeb4d715e1866b6a9dfb45d9634ea59155d4be8cd6e63b7  TriangleCriterion.lean
4855f5c165c9626ca7a978745576acbf033d5eb25435fdbd896d4a8eac0a8ff1  TriangleSigns.lean
d5f715c73d5ad533eb7b81c2c8a0fd946be8905ce30168592a9838c6c6a56c2a  TriangleThree.lean
fad7ee7fe499ad3193ce43ff5e54f7548046c912948ce41a46d1b337e0f0fad4  ExtensionCounts.lean
c4e364d66809744c1e716a794ff363e7483752eefe6f9b9e0069f4f15ac6e9fa  SmallExtensions.lean
fbd99b5c05aa1b0b49bfddf112757da9587bd1d620a7946e82fd305480716cc9  join_extensions.rs
a747935158ee39c4d3e566d1b842e8ac1329c564a45662f33807d00e60010d47  TripleAxes.lean
37aec704ec508a19803afe1b3f7d8665ea9bf6514688639f1c5f29b356f07d6c  NeighborLines.lean
b8b52d2555041a5ff4901dc6af1c65f74fea98868f355374164a8e1e50dc517f  SmallJoinGraphs.lean

'ChebyshevLocal.Effective.edge_match' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.fourth_swap' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.three_cover' depends on axioms: [propext, Quot.sound]
'ChebyshevLocal.Effective.aligned_fourth' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.line_extension_iff' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.frame_exists' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.fourth_axes' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.fourth_unique' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.weight_prod' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.ratio_prod' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.ratio_equal' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.ratio_unit' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.edge_reciprocal' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.triangle_ratio' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.opposite_ratio' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.opposite_vertices' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.fourth_ratio_iff' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.equal_ratio_order' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.sign_edge_iff' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.extension_criterion' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.order_two_negative' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.no_exceptional_two' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.ratio_neg_iff' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.fourth_negative' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.fourth_patterns' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.sign_translate_eq' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.exceptional_translate' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.fourth_three' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.join_edge_symm' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.all_sign_edges' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.aligned_count' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.nonaligned_count' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.extension_count' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.no_triangle_field_two' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.extension_field_three' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.extension_field_four' depends on axioms: [propext, Classical.choice, Quot.sound]
replaying SmallExtensions
replaying ExtensionCounts
replaying TriangleThree
replaying TriangleSigns
replaying TriangleCriterion
replaying TriangleRatios
replaying TriangleFrames
replaying TriangleLines
```

</details>
