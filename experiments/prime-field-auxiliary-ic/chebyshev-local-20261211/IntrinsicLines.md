# Recognizing lines in the graph of joins

Fix a reversible vertex three-cycle $h$ in $H\le S_4$. Work with
whole joins over $\langle h\rangle$ and a finite field $K$ of order
$Q\ge 5$. The [oriented lifts](JoinAdjacency.md) give one vertex
per join and normalized triples of units with product one. Two
distinct vertices are adjacent when they share an inverting
involution. Write $w_i(x)$ for the weight at position $i$ of $x$.

**Recognition rule.** A subset is a coordinate line if and only if
it is a maximum clique meeting some maximum clique in exactly one
vertex. Among the recognized lines, two are parallel precisely when
they are equal or disjoint. This gives three parallel classes of
$Q-1$ lines each using adjacency alone.

The rule recovers the classes as a collection. Labeling them by
positions and the lines within each class by units uses the chosen
coordinates. An automorphism can move these labels.

## Intersection laws

Write $L_i(a)$ for the line $w_i=a$ and $B_x$ for the set of
product-one sign changes of $x$. The statements involving sign
translates in the table assume characteristic different from two.

| Sets | Intersection size |
| --- | --- |
| $L_i(a),L_i(b)$ | $Q-1$ for $a=b$, zero otherwise |
| $L_i(a),L_j(b)$ with $i\ne j$ | One |
| $L_i(a),B_x$ | Two for $a=\pm w_i(x)$, zero otherwise |
| $B_x,B_y$ | Four for $x\in B_y$, zero otherwise |

Two specified coordinates determine a unique triple. This gives
the line intersection laws and also explains the factor of two
for a line meeting a sign translate. Fix the sign at the first
specified position. Either sign at a second position is possible
and they give distinct vertices. The remaining sign is forced by
the product. Finally, [two sign translates](CliqueCounts.md) are
equal if they share even one vertex. In characteristic two each
set of sign changes consists of the original vertex alone.

## The tie at five

By the [maximum clique classification](MaximalCliques.md) every
line is maximum. Choosing a line in a different direction always
provides a singleton intersection. When $Q>5$ these lines exhaust
the maximum cliques. At $Q=5$ the sign translates are maximum too,
but their intersections with maximum cliques have size zero, two
or four. The recognition rule therefore excludes all of them.

Fix a recognized line. The lines equal or disjoint to it are exactly
those in its direction. Each position gives one such class, and
different positions give different classes. Choosing a unit value
parametrizes the lines in each class bijectively.

## What any automorphism must do

Let $e$ be an adjacency-preserving equivalence, so an edge maps
to an edge in both directions. The induced map on subsets preserves
maximum cliques and the sizes of intersections. Consequently it
preserves recognized lines and carries each parallel class to a
parallel class.

For a fixed position $i$ write the image of $L_i(a)$ as
$L_{d(i,a)}(v_i(a))$. Comparing it with the image of $L_i(1)$
shows that $d(i,a)=d(i,1)$ for all $a$. Lines of different
directions remain nonparallel. Thus $i\mapsto d(i,1)$ is an
injection of the three positions and hence a permutation $\sigma$.
Distinct lines of a given direction have distinct images, making
each $v_i$ a permutation of the finite unit group. Incidence gives

$$
w_{\sigma(i)}(e(x))=v_i(w_i(x)).
$$

Conversely, a vertex permutation satisfying these equations preserves
adjacency since matching positions correspond under $\sigma$ and
each $v_i$ is injective. The image of every line determines its
position and value uniquely. Hence the permutations are uniquely
determined by $e$, and two vertex actions with the same permutations
agree because any two weights determine a vertex. This result
assumes a vertex permutation satisfying the equations. A proposed
family of value permutations still has to preserve the product-one
condition.

## Lean results

| Module | Main results |
| --- | --- |
| [LineIntersections](LineIntersections.lean) | `lines_meet`, `parallel_iff`, `signs_meet` |
| [LineSigns](LineSigns.lean) | `sign_pair_mem`, `line_sign_meet`, `sign_no_singleton` |
| [IntrinsicLines](IntrinsicLines.lean) | `graph_line_iff`, `graph_class_eq`, `graph_class_size`, `graph_class_count` |
| [JoinGraphMaps](JoinGraphMaps.lean) | `maximum_image`, `image_line_iff`, `image_class` |
| [DirectionMaps](DirectionMaps.lean) | `maps_weights_iff`, `image_parameters`, `intrinsic_permutations` |
| [WeightActions](WeightActions.lean) | `weight_action_preserves`, `weight_action_faithful`, `edge_iff_unique_action` |

## Independent enumeration

[pcc:unverified] The [Rust verifier](intrinsic_lines.rs) extends
[the clique search](clique_counts.rs) over all 30 vertex subgroups
and fields of orders 2, 3, 4, 5, 7 and 9. It constructs edges from
basis-image intersections. The graph-only step finds connected
components and tests maximum cliques for singleton intersections
within each component. The verifier compares these components to
the projected rotation groups and the detected sets to coordinate
lines. It recovers parallel classes by disjointness, checks that
each partitions the component, and compares the recovered classes
and incidence counts with the coordinate predictions.

[pcc:unverified] Rust 1.78.0 and 1.100.1 agreed. In the 24 graphs
over fields of orders 5, 7 and 9, the search recovered 432 lines
and 72 parallel classes with no false hits. It checked 8,352 ordered
line pairs including equal pairs and 4,752 sign-translate and line
pairs. In the order-five field each graph has 16 maximum cliques.
The rule selected the 12 lines and excluded the four sign translates.

[pcc:unverified] The order-four field serves as a control. In each
of its eight graphs, all 27 maximum cliques passed the singleton
test, including 18 nonaligned triangles. Thus this test alone fails
there. The verifier skips direction recovery in these cases. The
`candidates` and `false_hits` columns include this control, while
`directions`, `line_tests` and `block_line` count the checks for
$Q\ge5$.

```text
Q=2 distinct=8 orbits=5 maps=143 lifts=32 separate=16 eligible=16 inverters=48 incidences=16 central=5 products=30 normalizers=8 commutators=180 twists=48 pairs=0 intermediate=16 flags=0 point_pairs=0 line_pairs=0 complements=0 autos=0 images=0 kernels=0 ambient=48 stable=30 classes=10 conjugates=16 checks=96 same_only=0 same_extra=0 different_only=0 different_extra=6 triple_checks=0 joint=0 pairwise_only=0 line_extensions=0 exceptional=0 projections=8 singletons=8 lines=0 sign_cliques=0 max_triangles=0 largest=8 candidates=0 false_hits=0 directions=0 line_tests=0 block_line=0
Q=3 distinct=128 orbits=20 maps=2288 lifts=128 separate=64 eligible=64 inverters=768 incidences=256 central=80 products=480 normalizers=32 commutators=11520 twists=3072 pairs=192 intermediate=512 flags=672 point_pairs=672 line_pairs=672 complements=96 autos=768 images=192 kernels=128 ambient=768 stable=120 classes=80 conjugates=512 checks=12288 same_only=0 same_extra=48 different_only=0 different_extra=96 triple_checks=32 joint=0 pairwise_only=32 line_extensions=0 exceptional=32 projections=8 singletons=0 lines=0 sign_cliques=8 max_triangles=0 largest=8 candidates=0 false_hits=0 directions=0 line_tests=0 block_line=0
Q=4 distinct=72 orbits=5 maps=11583 lifts=864 separate=432 eligible=144 inverters=432 incidences=144 central=45 products=270 normalizers=72 commutators=14580 twists=432 pairs=0 intermediate=144 flags=0 point_pairs=0 line_pairs=0 complements=0 autos=0 images=0 kernels=0 ambient=3888 stable=270 classes=10 conjugates=144 checks=7776 same_only=72 same_extra=216 different_only=324 different_extra=162 triple_checks=672 joint=72 pairwise_only=144 line_extensions=0 exceptional=0 projections=8 singletons=0 lines=72 sign_cliques=0 max_triangles=144 largest=216 candidates=216 false_hits=144 directions=0 line_tests=0 block_line=0
Q=5 distinct=512 orbits=20 maps=36608 lifts=512 separate=256 eligible=256 inverters=3072 incidences=1024 central=320 products=1920 normalizers=128 commutators=184320 twists=12288 pairs=768 intermediate=2048 flags=2688 point_pairs=2688 line_pairs=2688 complements=384 autos=3072 images=768 kernels=512 ambient=12288 stable=480 classes=80 conjugates=2048 checks=196608 same_only=384 same_extra=576 different_only=768 different_extra=768 triple_checks=4480 joint=384 pairwise_only=384 line_extensions=384 exceptional=128 projections=8 singletons=0 lines=96 sign_cliques=32 max_triangles=256 largest=128 candidates=96 false_hits=0 directions=24 line_tests=1152 block_line=384
Q=7 distinct=1152 orbits=20 maps=185328 lifts=3456 separate=1728 eligible=576 inverters=6912 incidences=2304 central=720 products=4320 normalizers=288 commutators=933120 twists=27648 pairs=1728 intermediate=4608 flags=6048 point_pairs=6048 line_pairs=6048 complements=864 autos=6912 images=1728 kernels=1152 ambient=62208 stable=1080 classes=80 conjugates=4608 checks=995328 same_only=2880 same_extra=2160 different_only=5184 different_extra=2592 triple_checks=57120 joint=2880 pairwise_only=1440 line_extensions=8640 exceptional=288 projections=8 singletons=0 lines=144 sign_cliques=72 max_triangles=1152 largest=144 candidates=144 false_hits=0 directions=24 line_tests=2592 block_line=1296
Q=9 distinct=2048 orbits=20 maps=585728 lifts=2048 separate=1024 eligible=1024 inverters=12288 incidences=4096 central=1280 products=7680 normalizers=512 commutators=2949120 twists=49152 pairs=3072 intermediate=8192 flags=10752 point_pairs=10752 line_pairs=10752 complements=1536 autos=12288 images=3072 kernels=2048 ambient=196608 stable=1920 classes=80 conjugates=8192 checks=3145728 same_only=10752 same_extra=5376 different_only=18432 different_extra=6144 triple_checks=333312 joint=10752 pairwise_only=3584 line_extensions=53760 exceptional=512 projections=8 singletons=0 lines=192 sign_cliques=128 max_triangles=3072 largest=192 candidates=192 false_hits=0 directions=24 line_tests=4608 block_line=3072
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
sha256sum LineIntersections.lean LineSigns.lean IntrinsicLines.lean JoinGraphMaps.lean DirectionMaps.lean WeightActions.lean intrinsic_lines.rs CliqueTies.lean SignBlockCounts.lean MaximumJoins.lean
rustc -O --edition 2021 -D warnings intrinsic_lines.rs -o "$build/intrinsic_lines"
"$build/intrinsic_lines"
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
    JoinCliques MaximalJoins MaximalLines SignCliques CliqueNumbers MaximumJoins \
    FrameOrdering TriangleLabels RigidCounts SignBlockCounts CoordinateLineCounts CliqueTotals CliqueTies \
    LineIntersections LineSigns IntrinsicLines JoinGraphMaps DirectionMaps WeightActions
do
  lake env lean -R "$study" -o "$build/$module.olean" "$study/$module.lean"
done
lake env leanchecker -v LineIntersections LineSigns IntrinsicLines JoinGraphMaps DirectionMaps WeightActions
```

<details>
<summary>Source digests, axiom reports and kernel replay</summary>

```text
9370541305bb355541e1bfcd2ab9619f04458c556afd84acd4a145d6f823bef2  LineIntersections.lean
91d272592938ebd5470157ab59bf669ca80b556eb62075fe5e24a11c9139c958  LineSigns.lean
94a7866cd01848b25184a61365f404e393a411699f602ff90e72503a972a37fd  IntrinsicLines.lean
66bd2c6edaea99f7408e346eb89f03f59dc13249343728cc6facc629f566fed1  JoinGraphMaps.lean
dffc7b4f83b0c3710788ed6285d1bd424c59f2a44cf1a0a6cc1f39629365fc26  DirectionMaps.lean
fb99ecc46e09da7a36f9a0fc403f9311ff2c89fe69e63a299a944b388be8db7f  WeightActions.lean
80b71a383990f775824e9e4614b9ba1d584de306dc90235a3ffc5c5a1ff50211  intrinsic_lines.rs
f1755b5efc671dc758a73bfbdc6dac7827873f26fec98b39eedbe0e4a3d97d3d  CliqueTies.lean
6c46eec2c45eb7a4493590a1eae2895bdc62b2c0f90aaf7e7de1ec1be85b87c9  SignBlockCounts.lean
5df64c688527b735994c0dcd221fa07d8c349906779cc2424b0b36a7d752a08d  MaximumJoins.lean

'ChebyshevLocal.Effective.line_through' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.lines_cross' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.parallel_disjoint' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.lines_meet' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.parallel_iff' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.sign_intersection' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.signs_meet' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.two_other_axes' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.sign_pair_mem' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.line_sign_meet' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.sign_no_singleton' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.maximum_line_cases' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.graph_line_iff' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.line_parameters' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.graph_class_eq' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.graph_class_size' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.graph_class_count' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.inverse_preserves' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.clique_image' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.image_parallel' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.maximum_image' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.graph_line_image' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.image_line_iff' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.image_class' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.maps_weights_iff' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.image_parameters' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.line_permutations_exist' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.line_permutations_unique' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.intrinsic_permutations' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.weight_action_preserves' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.weight_action_faithful' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.edge_iff_unique_action' depends on axioms: [propext, Classical.choice, Quot.sound]
replaying WeightActions
replaying DirectionMaps
replaying JoinGraphMaps
replaying IntrinsicLines
replaying LineSigns
replaying LineIntersections
```

</details>
