# Maximal cliques of whole joins

Let $K$ be a finite field of order $Q$ and let $h$ be a reversible
vertex three-cycle in $H\le S_4$. Take one vertex for each whole
join whose rotations project onto $\langle h\rangle$. Two distinct
joins are adjacent when an involution inverts both rotations.
Use the [normalized triples](JoinAdjacency.md) $(a,b,c)$ of units
with $abc=1$. Adjacency means agreement in one position.

A clique is **maximal** if no vertex can be added to it and
**maximum** if it has the largest possible cardinality. For
$Q\ge 4$ the maximal cliques are precisely the following sets.

| Type | Description | Size |
| --- | --- | ---: |
| Coordinate line | All triples with one fixed entry in a specified position | $Q-1$ |
| Nonextendible triangle | Three pairwise adjacent triples with no shared position and no sign edge | $3$ |
| Sign translate | All triples obtained from one triple by product-one sign changes, outside characteristic two | $4$ |

A sign edge has the same nontrivial order-two ratio in both unmatched
positions. The [extension criterion](JoinExtensions.md) gives the
same sign test on all three edges of a nonaligned triangle.

## Clique number and all maximum cliques

| Field order | Clique number | Maximum cliques |
| --- | ---: | --- |
| $2$ | $1$ | The singleton graph |
| $3$ | $4$ | The whole graph |
| $4$ | $3$ | Lines and nonextendible triangles |
| $5$ | $4$ | Lines and sign translates |
| $Q>5$ | $Q-1$ | Lines only |

[pcc:unverified] In particular the tie at $Q=5$ is genuine.
The line with first entry one and the sign translate of $(1,1,1)$
are distinct maximum cliques. The latter has no coordinate shared
by all four vertices.

## Why the list is exhaustive

Suppose a clique lies on no line. Choose a vertex $x$ and a second
vertex $y$ differing from it in the first position. They match in a
unique other position $i$. Some vertex $z$ differs from $x$ there,
so $x,y,z$ form a nonaligned triangle. This argument also covers
the small-clique issue, since an empty set lies on every line.

If this triangle has no sign edge, it has no fourth neighbor.
Otherwise it has exactly one extension $w$. Every additional member
of the original clique would have to be this same $w$. Thus the
triangle in the first case and its completion in the second are
maximal. Every maximal clique containing the triangle equals the
corresponding set.

For a coordinate line, the value at any other position parametrizes
the line bijectively by $K^\times$. A line therefore has $Q-1$
members. When $Q\ge 4$ it contains three distinct vertices. By
the aligned case of the extension theorem, every vertex adjacent
to all three already lies on the line. The full line is maximal.

## Sign translates in both directions

In the order of positions determined by a nonaligned triangle, its
unique completion, if present, has triples

$$
(a,b,c),\quad(a,-b,-c),\quad(-a,b,-c),\quad(-a,-b,c).
$$

Every member differs from the first by signs. Conversely the signs
in the first two entries determine the third entry, so this list
exhausts the translate. Outside characteristic two, start at any
$(a,b,c)$ and prescribe $(a,-b)$ and $(-a,b)$ as the first two
entries of two more vertices. Their third entries are both $-c$.
These form a nonaligned triangle with a sign edge, hence admit the
displayed completion. In characteristic two all signs coincide.

## Taking the largest size

Every clique extends to an inclusion-maximal one by finiteness.
For $Q=2,3$ the [graph is complete](JoinTriples.md), and its only
maximal clique is the full set of $(Q-1)^2$ vertices. Over the
field of order four the unit group has odd order, so exceptional
completions are impossible. For $Q\ge 5$ the line size dominates
both other sizes and ties the size of a sign translate just at
$Q=5$. In that field the unit group has order four and contains
an element of order two. This also gives a construction of the
second type of maximum clique in the tie case.

## Lean results

| Module | Main results |
| --- | --- |
| [JoinCliques](JoinCliques.lean) | `clique_alternative`, `line_clique`, `triangle_clique`, `four_clique` |
| [MaximalJoins](MaximalJoins.lean) | `rigid_bound`, `exceptional_bound`, `maximal_shapes`, `exceptional_sign_set` |
| [MaximalLines](MaximalLines.lean) | `line_size`, `line_maximal`, `maximal_join_iff`, `clique_extend_maximal` |
| [SignCliques](SignCliques.lean) | `completed_block`, `block_exceptional`, `sign_clique_iff` |
| [CliqueNumbers](CliqueNumbers.lean) | `small_maximal`, `small_maximum`, `join_clique_bound`, `join_clique_number` |
| [MaximumJoins](MaximumJoins.lean) | `maximum_four`, `maximum_five`, `five_tie`, `maximum_above_five`, `maximal_explicit` |

## Independent enumeration

[pcc:unverified] The [Rust verifier](maximal_joins.rs) extends
[the triangle tests](join_extensions.rs) over all 30 vertex subgroups
and fields of orders 2, 3, 4, 5, 7 and 9. It constructs edges from
nondiagonal intersections of basis-image sets for distinct joins
above the same projection. A Bron–Kerbosch search enumerates the
maximal cliques using only those neighbor sets. Independently, the
coordinate calculation generates the predicted singletons, lines,
sign translates and nonextendible triangles. The verifier checks
equality of the two collections as sets of vertex sets, disjointness
of the predicted types and the largest size.

[pcc:unverified] Rust 1.78.0 and 1.100.1 agreed on 5,376 maximal
cliques across all field and vertex-group cases. The totals were
8 singletons, 504 lines, 240 sign translates (including the complete
graphs over the field of order 3) and 4,624 nonextendible triangles.
Of those maximal cliques, 696 attained the largest size in their
respective graphs (`largest`).

```text
Q=2 distinct=8 orbits=5 maps=143 lifts=32 separate=16 eligible=16 inverters=48 incidences=16 central=5 products=30 normalizers=8 commutators=180 twists=48 pairs=0 intermediate=16 flags=0 point_pairs=0 line_pairs=0 complements=0 autos=0 images=0 kernels=0 ambient=48 stable=30 classes=10 conjugates=16 checks=96 same_only=0 same_extra=0 different_only=0 different_extra=6 triple_checks=0 joint=0 pairwise_only=0 line_extensions=0 exceptional=0 singletons=8 lines=0 sign_cliques=0 max_triangles=0 largest=8
Q=3 distinct=128 orbits=20 maps=2288 lifts=128 separate=64 eligible=64 inverters=768 incidences=256 central=80 products=480 normalizers=32 commutators=11520 twists=3072 pairs=192 intermediate=512 flags=672 point_pairs=672 line_pairs=672 complements=96 autos=768 images=192 kernels=128 ambient=768 stable=120 classes=80 conjugates=512 checks=12288 same_only=0 same_extra=48 different_only=0 different_extra=96 triple_checks=32 joint=0 pairwise_only=32 line_extensions=0 exceptional=32 singletons=0 lines=0 sign_cliques=8 max_triangles=0 largest=8
Q=4 distinct=72 orbits=5 maps=11583 lifts=864 separate=432 eligible=144 inverters=432 incidences=144 central=45 products=270 normalizers=72 commutators=14580 twists=432 pairs=0 intermediate=144 flags=0 point_pairs=0 line_pairs=0 complements=0 autos=0 images=0 kernels=0 ambient=3888 stable=270 classes=10 conjugates=144 checks=7776 same_only=72 same_extra=216 different_only=324 different_extra=162 triple_checks=672 joint=72 pairwise_only=144 line_extensions=0 exceptional=0 singletons=0 lines=72 sign_cliques=0 max_triangles=144 largest=216
Q=5 distinct=512 orbits=20 maps=36608 lifts=512 separate=256 eligible=256 inverters=3072 incidences=1024 central=320 products=1920 normalizers=128 commutators=184320 twists=12288 pairs=768 intermediate=2048 flags=2688 point_pairs=2688 line_pairs=2688 complements=384 autos=3072 images=768 kernels=512 ambient=12288 stable=480 classes=80 conjugates=2048 checks=196608 same_only=384 same_extra=576 different_only=768 different_extra=768 triple_checks=4480 joint=384 pairwise_only=384 line_extensions=384 exceptional=128 singletons=0 lines=96 sign_cliques=32 max_triangles=256 largest=128
Q=7 distinct=1152 orbits=20 maps=185328 lifts=3456 separate=1728 eligible=576 inverters=6912 incidences=2304 central=720 products=4320 normalizers=288 commutators=933120 twists=27648 pairs=1728 intermediate=4608 flags=6048 point_pairs=6048 line_pairs=6048 complements=864 autos=6912 images=1728 kernels=1152 ambient=62208 stable=1080 classes=80 conjugates=4608 checks=995328 same_only=2880 same_extra=2160 different_only=5184 different_extra=2592 triple_checks=57120 joint=2880 pairwise_only=1440 line_extensions=8640 exceptional=288 singletons=0 lines=144 sign_cliques=72 max_triangles=1152 largest=144
Q=9 distinct=2048 orbits=20 maps=585728 lifts=2048 separate=1024 eligible=1024 inverters=12288 incidences=4096 central=1280 products=7680 normalizers=512 commutators=2949120 twists=49152 pairs=3072 intermediate=8192 flags=10752 point_pairs=10752 line_pairs=10752 complements=1536 autos=12288 images=3072 kernels=2048 ambient=196608 stable=1920 classes=80 conjugates=8192 checks=3145728 same_only=10752 same_extra=5376 different_only=18432 different_extra=6144 triple_checks=333312 joint=10752 pairwise_only=3584 line_extensions=53760 exceptional=512 singletons=0 lines=192 sign_cliques=128 max_triangles=3072 largest=192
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
sha256sum JoinCliques.lean MaximalJoins.lean MaximalLines.lean SignCliques.lean CliqueNumbers.lean MaximumJoins.lean maximal_joins.rs TriangleCriterion.lean TriangleSigns.lean SmallExtensions.lean
rustc -O --edition 2021 -D warnings maximal_joins.rs -o "$build/maximal_joins"
"$build/maximal_joins"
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
    TriangleLines TriangleFrames TriangleRatios TriangleCriterion TriangleSigns TriangleThree ExtensionCounts SmallExtensions \
    JoinCliques MaximalJoins MaximalLines SignCliques CliqueNumbers MaximumJoins
do
  lake env lean -R "$study" -o "$build/$module.olean" "$study/$module.lean"
done
lake env leanchecker -v JoinCliques MaximalJoins MaximalLines SignCliques CliqueNumbers MaximumJoins
```

<details>
<summary>Source digests, axiom reports and kernel replay</summary>

```text
fe8ed8fabdb7be98a7555af8a55a599a3ee3b9795a5bd176aa86d326b5d142c5  JoinCliques.lean
9e92efeb51eae13e436f8c8d3b3e860fe64e8db7271e2a7ae528c7df4bce0561  MaximalJoins.lean
49e4251c66c11a29edf9aa0892a4cb82ef7c716b51a6c491bb60a9f53294d801  MaximalLines.lean
0502d7cee80624406daa9495189997ec67f6c83348c2ab8d3e421b3bb55f1751  SignCliques.lean
2249384ab6594341ee7748be962bbf52141f74223656aaa68ffcbf50d6b8c26e  CliqueNumbers.lean
5df64c688527b735994c0dcd221fa07d8c349906779cc2424b0b36a7d752a08d  MaximumJoins.lean
d89fd9d122083d774234e0e95bcc81a7b442b6888bddaccf332cdf1dad2ed6fc  maximal_joins.rs
ff9e3cbdb4d463521eeb4d715e1866b6a9dfb45d9634ea59155d4be8cd6e63b7  TriangleCriterion.lean
4855f5c165c9626ca7a978745576acbf033d5eb25435fdbd896d4a8eac0a8ff1  TriangleSigns.lean
c4e364d66809744c1e716a794ff363e7483752eefe6f9b9e0069f4f15ac6e9fa  SmallExtensions.lean

'ChebyshevLocal.Effective.line_clique' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.clique_insert' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.triangle_clique' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.four_clique' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.outside_triangle' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.clique_alternative' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.rigid_bound' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.exceptional_bound' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.rigid_maximal' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.exceptional_maximal' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.maximal_shapes' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.exceptional_sign_set' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.rigid_size' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.exceptional_size' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.join_line_chart' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.line_size' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.line_maximal' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.maximal_join_iff' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.clique_extend_maximal' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.two_weights_determine' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.completed_block' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.unit_ne_neg' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.block_exceptional' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.sign_clique_iff' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.exceptional_not_line' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.maximum_maximal' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.small_complete' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.small_maximal' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.small_maximum' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.no_four_over_four' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.join_clique_bound' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.large_maximum' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.join_clique_number' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.maximum_four' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.maximum_five' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.five_tie' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.maximum_above_five' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.maximal_explicit' depends on axioms: [propext, Classical.choice, Quot.sound]
replaying MaximumJoins
replaying CliqueNumbers
replaying SignCliques
replaying MaximalLines
replaying MaximalJoins
replaying JoinCliques
```

</details>
