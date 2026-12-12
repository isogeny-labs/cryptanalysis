# A Chinese remainder theorem for invariant classes

Fix a field $K$ of order $Q\ge5$, a subgroup $H\le S_4$ and a
three-cycle $h$ conjugate to its inverse in $H$. Work in the
[graph of joins](JoinAdjacency.md) over $\langle h\rangle$.
For a nonempty finite index set $I$, choose a graph-invariant
equivalence $R_i$ and a vertex $x_i$ for every $i\in I$. Write
$C_i=\{z:x_i\,R_i\,z\}$ and $m_i=|C_i|$.
The equivalences and representatives may repeat.

**Theorem.** The following conditions are equivalent.

* The classes have a common vertex.
* Every two classes intersect.
* For all $i,j$, the representatives $x_i,x_j$ belong to the
  same class of the least common coarsening $R_i\vee R_j$.

If the conditions hold, the intersection is one class of the
common refinement $\bigwedge_i R_i$. It has exactly
$\gcd_{i\in I}m_i$ vertices. In particular the common vertex is
unique exactly when the conditions hold and the gcd is one.

## Why pairwise compatibility suffices

Use the [partition lattice theorem](PartitionLattice.md).
The join of two invariant equivalences is their relational
composition. By symmetry of the second relation,

$$
x_i\,(R_i\vee R_j)\,x_j
\quad\Longleftrightarrow\quad
\exists z,\ x_i\,R_i\,z\ \land\ x_j\,R_j\,z.
$$

A common vertex supplies every pairwise witness. For the converse,
let $M$ denote the common refinement of a subfamily. It relates
two vertices when every relation in the subfamily relates them.
It is an invariant equivalence. Distributivity and finite induction
give, for another invariant equivalence $R$,

$$
R\vee M = \bigwedge_{j}(R\vee R_j).
$$

Take a vertex $b$ satisfying the subfamily. Suppose the class of
$a$ under $R$ meets each class in the subfamily. For each $j$ we
have $a\,(R\vee R_j)\,x_j$ and $x_j\,R_j\,b$. Hence
$a\,(R\vee R_j)\,b$ for every $j$. The identity above yields
$a\,(R\vee M)\,b$. Since this join is composition there is a
vertex $z$ with $a\,R\,z$ and $z\,M\,b$. This $z$ satisfies the
enlarged family. The induction starts with the all-ones vertex
for the empty family.

## How many witnesses there are

If $a$ satisfies the full family, then $x_i\,R_i\,z$ is equivalent
to $z\,R_i\,a$ for every $i$. Thus the entire solution set is
the common refinement class of $a$. Each invariant partition
has [uniform block size](PartitionOrder.md). Starting with a
singleton family and applying the binary meet formula at each
insertion gives the gcd of the individual class sizes. In the
incompatible case the solution set is empty. The nonempty-family
assumption for the gcd formula matters because an empty family
permits every vertex.

| Lean module | Main results |
| --- | --- |
| [FiniteRefinements](FiniteRefinements.lean) | `common_greatest`, `pairwise_test`, `comp_common` |
| [ClassCompatibility](ClassCompatibility.lean) | `intersection_class`, `extend_classes`, `common_iff_compatible`, `common_iff_pairwise` |
| [ClassIntersections](ClassIntersections.lean) | `common_size`, `intersection_count`, `unique_common_iff` |

## Independent checks

[pcc:unverified] The [Rust verifier](class_intersections.rs) uses the partitions
from the [incidence and lattice tests](partition_lattice.rs).
It represents each class by a vertex mask and verifies that all
the masks within a graph are distinct. For every ordered class
pair it compares nonempty mask intersection with the representative
test in the independently generated least common coarsening.

The search takes classes in increasing index order. The only
pruning condition is a disjoint pair, which remains disjoint in
every extension. Every nonempty pairwise compatible subset is
therefore reached exactly once. For each such subset the verifier
intersects the masks, compares the size with the gcd, and checks
membership of every vertex against the common refinement class
of a witness. An empty intersection would fail the test immediately.

A separate enumeration takes each nonempty subset of partitions
and groups vertices by their tuples of class labels. Each distinct
tuple gives one family with a common vertex. A compatible family
cannot contain two distinct classes of one partition, so this
second enumeration covers exactly the desired families if the
theorem holds. It checks counts by family length and the total
number of singleton intersections.

[pcc:unverified] Rust 1.78.0 and 1.100.1 agreed across 25 graphs.
There were 97,628 ordered class pairs and 19,403 compatible
nonempty families. Exactly 17,378 families had one common vertex.
The table gives counts **per graph**. The order-eight control
uses a direct weight graph. The other graphs use basis-image
incidence.

| Field order | Graphs | Classes | Ordered pairs | Compatible families | Unique witness |
| ---: | ---: | ---: | ---: | ---: | ---: |
| 5 | 8 | 21 | 441 | 73 | 64 |
| 7 | 8 | 65 | 4,225 | 1,755 | 1,584 |
| 8 | 1 | 50 | 2,500 | 99 | 98 |
| 9 | 8 | 85 | 7,225 | 585 | 512 |

```text
classes=50 vertices=49 class_pairs=2500 compatible_families=99 unique_witness=98 by_length=[50, 49]
weight_control Q=8 vertices=49 graph_autos=1764 partitions=2 checked_blocks=50 order_pairs=4
Q=2 distinct=8 orbits=5 maps=143 lifts=32 separate=16 eligible=16 inverters=48 incidences=16 central=5 products=30 normalizers=8 commutators=180 twists=48 pairs=0 intermediate=16 flags=0 point_pairs=0 line_pairs=0 complements=0 autos=0 images=0 kernels=0 ambient=48 stable=30 classes=10 conjugates=16 checks=96 same_only=0 same_extra=0 different_only=0 different_extra=6 triple_checks=0 joint=0 pairwise_only=0 line_extensions=0 exceptional=0 projections=8 singletons=8 lines=0 sign_cliques=0 max_triangles=0 largest=8 candidates=0 false_hits=0 directions=0 line_tests=0 block_line=0 graph_autos=0 translations=0 stabilizers=0 conjugations=0 partitions=0 exceptional_parts=0 checked_blocks=0 order_pairs=0 refinements=0 cross=0
Q=3 distinct=128 orbits=20 maps=2288 lifts=128 separate=64 eligible=64 inverters=768 incidences=256 central=80 products=480 normalizers=32 commutators=11520 twists=3072 pairs=192 intermediate=512 flags=672 point_pairs=672 line_pairs=672 complements=96 autos=768 images=192 kernels=128 ambient=768 stable=120 classes=80 conjugates=512 checks=12288 same_only=0 same_extra=48 different_only=0 different_extra=96 triple_checks=32 joint=0 pairwise_only=32 line_extensions=0 exceptional=32 projections=8 singletons=0 lines=0 sign_cliques=8 max_triangles=0 largest=8 candidates=0 false_hits=0 directions=0 line_tests=0 block_line=0 graph_autos=0 translations=0 stabilizers=0 conjugations=0 partitions=0 exceptional_parts=0 checked_blocks=0 order_pairs=0 refinements=0 cross=0
Q=4 distinct=72 orbits=5 maps=11583 lifts=864 separate=432 eligible=144 inverters=432 incidences=144 central=45 products=270 normalizers=72 commutators=14580 twists=432 pairs=0 intermediate=144 flags=0 point_pairs=0 line_pairs=0 complements=0 autos=0 images=0 kernels=0 ambient=3888 stable=270 classes=10 conjugates=144 checks=7776 same_only=72 same_extra=216 different_only=324 different_extra=162 triple_checks=672 joint=72 pairwise_only=144 line_extensions=0 exceptional=0 projections=8 singletons=0 lines=72 sign_cliques=0 max_triangles=144 largest=216 candidates=216 false_hits=144 directions=0 line_tests=0 block_line=0 graph_autos=0 translations=0 stabilizers=0 conjugations=0 partitions=0 exceptional_parts=0 checked_blocks=0 order_pairs=0 refinements=0 cross=0
classes=21 vertices=16 class_pairs=441 compatible_families=73 unique_witness=64 by_length=[21, 36, 16]
classes=21 vertices=16 class_pairs=441 compatible_families=73 unique_witness=64 by_length=[21, 36, 16]
classes=21 vertices=16 class_pairs=441 compatible_families=73 unique_witness=64 by_length=[21, 36, 16]
classes=21 vertices=16 class_pairs=441 compatible_families=73 unique_witness=64 by_length=[21, 36, 16]
classes=21 vertices=16 class_pairs=441 compatible_families=73 unique_witness=64 by_length=[21, 36, 16]
classes=21 vertices=16 class_pairs=441 compatible_families=73 unique_witness=64 by_length=[21, 36, 16]
classes=21 vertices=16 class_pairs=441 compatible_families=73 unique_witness=64 by_length=[21, 36, 16]
classes=21 vertices=16 class_pairs=441 compatible_families=73 unique_witness=64 by_length=[21, 36, 16]
Q=5 distinct=512 orbits=20 maps=36608 lifts=512 separate=256 eligible=256 inverters=3072 incidences=1024 central=320 products=1920 normalizers=128 commutators=184320 twists=12288 pairs=768 intermediate=2048 flags=2688 point_pairs=2688 line_pairs=2688 complements=384 autos=3072 images=768 kernels=512 ambient=12288 stable=480 classes=80 conjugates=2048 checks=196608 same_only=384 same_extra=576 different_only=768 different_extra=768 triple_checks=4480 joint=384 pairwise_only=384 line_extensions=384 exceptional=128 projections=8 singletons=0 lines=96 sign_cliques=32 max_triangles=256 largest=128 candidates=96 false_hits=0 directions=24 line_tests=1152 block_line=384 graph_autos=1536 translations=128 stabilizers=96 conjugations=1536 partitions=24 exceptional_parts=0 checked_blocks=168 order_pairs=72 refinements=48 cross=0
classes=65 vertices=36 class_pairs=4225 compatible_families=1755 unique_witness=1584 by_length=[65, 325, 597, 516, 216, 36]
classes=65 vertices=36 class_pairs=4225 compatible_families=1755 unique_witness=1584 by_length=[65, 325, 597, 516, 216, 36]
classes=65 vertices=36 class_pairs=4225 compatible_families=1755 unique_witness=1584 by_length=[65, 325, 597, 516, 216, 36]
classes=65 vertices=36 class_pairs=4225 compatible_families=1755 unique_witness=1584 by_length=[65, 325, 597, 516, 216, 36]
classes=65 vertices=36 class_pairs=4225 compatible_families=1755 unique_witness=1584 by_length=[65, 325, 597, 516, 216, 36]
classes=65 vertices=36 class_pairs=4225 compatible_families=1755 unique_witness=1584 by_length=[65, 325, 597, 516, 216, 36]
classes=65 vertices=36 class_pairs=4225 compatible_families=1755 unique_witness=1584 by_length=[65, 325, 597, 516, 216, 36]
classes=65 vertices=36 class_pairs=4225 compatible_families=1755 unique_witness=1584 by_length=[65, 325, 597, 516, 216, 36]
Q=7 distinct=1152 orbits=20 maps=185328 lifts=3456 separate=1728 eligible=576 inverters=6912 incidences=2304 central=720 products=4320 normalizers=288 commutators=933120 twists=27648 pairs=1728 intermediate=4608 flags=6048 point_pairs=6048 line_pairs=6048 complements=864 autos=6912 images=1728 kernels=1152 ambient=62208 stable=1080 classes=80 conjugates=4608 checks=995328 same_only=2880 same_extra=2160 different_only=5184 different_extra=2592 triple_checks=57120 joint=2880 pairwise_only=1440 line_extensions=8640 exceptional=288 projections=8 singletons=0 lines=144 sign_cliques=72 max_triangles=1152 largest=144 candidates=144 false_hits=0 directions=24 line_tests=2592 block_line=1296 graph_autos=3456 translations=288 stabilizers=96 conjugations=3456 partitions=48 exceptional_parts=16 checked_blocks=520 order_pairs=288 refinements=144 cross=128
classes=85 vertices=64 class_pairs=7225 compatible_families=585 unique_witness=512 by_length=[85, 228, 208, 64]
classes=85 vertices=64 class_pairs=7225 compatible_families=585 unique_witness=512 by_length=[85, 228, 208, 64]
classes=85 vertices=64 class_pairs=7225 compatible_families=585 unique_witness=512 by_length=[85, 228, 208, 64]
classes=85 vertices=64 class_pairs=7225 compatible_families=585 unique_witness=512 by_length=[85, 228, 208, 64]
classes=85 vertices=64 class_pairs=7225 compatible_families=585 unique_witness=512 by_length=[85, 228, 208, 64]
classes=85 vertices=64 class_pairs=7225 compatible_families=585 unique_witness=512 by_length=[85, 228, 208, 64]
classes=85 vertices=64 class_pairs=7225 compatible_families=585 unique_witness=512 by_length=[85, 228, 208, 64]
classes=85 vertices=64 class_pairs=7225 compatible_families=585 unique_witness=512 by_length=[85, 228, 208, 64]
Q=9 distinct=2048 orbits=20 maps=585728 lifts=2048 separate=1024 eligible=1024 inverters=12288 incidences=4096 central=1280 products=7680 normalizers=512 commutators=2949120 twists=49152 pairs=3072 intermediate=8192 flags=10752 point_pairs=10752 line_pairs=10752 complements=1536 autos=12288 images=3072 kernels=2048 ambient=196608 stable=1920 classes=80 conjugates=8192 checks=3145728 same_only=10752 same_extra=5376 different_only=18432 different_extra=6144 triple_checks=333312 joint=10752 pairwise_only=3584 line_extensions=53760 exceptional=512 projections=8 singletons=0 lines=192 sign_cliques=128 max_triangles=3072 largest=192 candidates=192 false_hits=0 directions=24 line_tests=4608 block_line=3072 graph_autos=12288 translations=512 stabilizers=192 conjugations=12288 partitions=32 exceptional_parts=0 checked_blocks=680 order_pairs=128 refinements=80 cross=0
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
sha256sum FiniteRefinements.lean ClassCompatibility.lean ClassIntersections.lean class_intersections.rs LatticeSizes.lean JoinRelations.lean PartitionSizes.lean
rustc -O --edition 2021 -D warnings class_intersections.rs -o "$build/class_intersections"
"$build/class_intersections"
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
    LineIntersections LineSigns IntrinsicLines JoinGraphMaps DirectionMaps WeightActions \
    ProductTriples CompatibleLines JoinParameters JoinAutomorphisms \
    TripleAction SplitAction JoinComplements JoinStabilizer \
    TripleBlocks BlockBounds BlockResidue VertexBlocks InvariantPartitions \
    BlockOrders BlockDivisibility PartitionSizes SizeSpectrum PrimitiveJoins \
    JoinRelations SizeArithmetic SizeClosure LatticeSizes \
    FiniteRefinements ClassCompatibility ClassIntersections
do
  lake env lean -R "$study" -o "$build/$module.olean" "$study/$module.lean"
done
lake env leanchecker -v FiniteRefinements ClassCompatibility ClassIntersections
```

<details>
<summary>Source digests, axiom reports and kernel replay</summary>

```text
1f13187ecfcf88d558c73fac510ceba2cb47c47ce2cf8df8772334fdd5bce8b1  FiniteRefinements.lean
f530689cb8aad198e3469594952c97379bf4fc49d5bb38b72efea8f04556ac8c  ClassCompatibility.lean
576941c7d41b425f2f5ad6457b6ac3604928895f4250f98ff3df60bfdfc220e0  ClassIntersections.lean
08ef767a7abb2650c630881f6d455c897734ec41e6dbf90b4eab4813bdaf62be  class_intersections.rs
58c82cd8746851ac94d888c682ee813c0e934ad0089e559ec1b7b7fbfb62bb11  LatticeSizes.lean
591afef41727c2b4886cc5a90600b0f8d5229c623261991d28780ea3eaefdab9  JoinRelations.lean
fefacdd1372dfe8710fe79b9f3173544857f0837f3f7059443ce58ce16c34663  PartitionSizes.lean

'ChebyshevLocal.Effective.common_invariant' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.common_greatest' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.common_insert' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.common_singleton' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.pair_test' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.pairwise_test' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.comp_common' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.common_implies_compatible' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.intersection_class' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.compatible_subset' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.extend_classes' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.compatible_implies_common' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.common_iff_compatible' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.common_iff_pairwise' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.intersection_count_at' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.unique_iff_card_one' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.common_size' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.compatible_count' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.intersection_count' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.unique_common_iff' depends on axioms: [propext, Classical.choice, Quot.sound]
replaying ClassIntersections
replaying ClassCompatibility
replaying FiniteRefinements
```

</details>
