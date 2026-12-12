# Projection to tuples of invariant classes

Fix a field $K$ of order $Q\ge5$, a subgroup $H\le S_4$ and a
three-cycle $h$ conjugate to its inverse in $H$. Let $X$ be the
vertex set of the [join graph](JoinAdjacency.md) above $\langle h\rangle$,
of size $N=(Q-1)^2$. Choose a nonempty finite indexed family
$(R_i)_{i\in I}$ of invariant equivalences. Write $m_i$ for the
common class size of $R_i$ and $g=\gcd_{i\in I}m_i$.

Consider the simultaneous quotient map

$$
\pi:X\longrightarrow\prod_{i\in I} X/R_i,\qquad
z\longmapsto ([z]_{R_i})_{i\in I}.
$$

**Image and fibers.** A tuple lies in the image exactly when
every two of its classes intersect. The image has $N/g$ elements,
and every tuple in the image has exactly $g$ preimages.

| Property of the map | Necessary and sufficient condition |
| --- | --- |
| Injective | $g=1$ |
| Surjective | $\operatorname{lcm}(m_i,m_j)=N$ for all distinct indices $i,j$ |
| Bijective | Both conditions hold |

For example, over the field of order seven, $N=36$. The partitions
with block sizes four and nine yield a bijection onto a product
of nine and four classes. Taking the size-four partition twice
gives a product of nine classes with themselves. Only the nine
diagonal pairs occur, each with four preimages.

## Classes and compatibility

Lean uses the dependent product `ClassTuple` of the quotient
types defined by the equivalences. A tuple $t$ is pairwise compatible
when for every $i,j$ some vertex $z$ has both $\pi(z)_i=t_i$ and
$\pi(z)_j=t_j$. This condition uses the quotient elements directly.
Choosing one representative $x_i$ per coordinate turns it into the
[finite compatibility test](ClassIntersections.md) on the classes
of $x_i$. The resulting common vertex maps to the original tuple,
and any preimage supplies all pairwise witnesses.

The fiber over $\pi(y)$ consists of all vertices equivalent to
$y$ in every $R_i$. This is exactly the class of $y$ under the
common refinement. Its size is $g$ by the finite intersection
formula. The proof can compute all $m_i$ at any one reference
vertex because [classes have uniform size](PartitionOrder.md).
Summing the constant fiber size over the range gives
$|\operatorname{im}(\pi)|g=N$. Since $g>0$, division yields
the image count. The map separates vertices exactly when this
common refinement is equality, equivalently when $g=1$.

## When all labels can be chosen independently

Suppose $\pi$ is surjective. For distinct indices $i,j$ choose
any two vertices $a,b$. Give position $i$ the class of $a$ and
all remaining positions the corresponding classes of $b$.
A preimage belongs to both prescribed classes, so $a$ and $b$
are related by $R_i\vee R_j$. Thus this join is universal.

Conversely, if each such join is universal, every pair of labels
at distinct positions is compatible. A label always meets itself
at a single position. The image criterion now gives surjectivity.
By the [lattice formula](PartitionLattice.md), the join is universal
exactly when its block size $\operatorname{lcm}(m_i,m_j)$ equals
$N$. This argument permits repeated equivalences. Two positions
carrying the same partition prevent surjectivity unless that
partition has only one class.

| Lean module | Main results |
| --- | --- |
| [QuotientTuples](QuotientTuples.lean) | `tupleProjection`, `projection_equal`, `projection_image` |
| [TupleFibers](TupleFibers.lean) | `projection_fiber_card`, `tuple_injective_iff` |
| [TupleImageCount](TupleImageCount.lean) | `tuple_image_product`, `tuple_image_count`, `compatible_tuple_count` |
| [TupleSurjection](TupleSurjection.lean) | `tuple_surjective_pairs`, `tuple_surjective_iff`, `tuple_bijective_iff` |

## Independent enumeration

The [Rust verifier](quotient_tuples.rs) takes every nonempty
subset of the [recovered partitions](class_intersections.rs).
It also tests a pair of positions carrying the same partition,
once for every partition. First it groups vertices by tuples of
canonical class labels. Then it enumerates the entire Cartesian
product by mixed radix, including tuples with no preimages. For
each tuple it checks the group of vertices found by the first
method against the full intersection of class masks, compares
membership in the image with pairwise intersection, and checks
the size of every nonempty fiber. It compares the observed image
size and all three map properties with their arithmetic criteria.

[pcc:unverified] Rust 1.78.0 and 1.100.1 agreed on 683 nonempty
subsets and 106 repeated-partition controls. Across 789 maps they
checked 1,680,949 tuples, of which 20,821 were realized. There
were 475 injective maps, 244 surjective maps and 66 bijections.
The table gives counts per graph. The field of order eight uses
one direct weight graph. Each other field uses eight basis-image
graphs.

| Field order | Maps | Tuples | Realized | Injective | Surjective | Bijective |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 5 | 10 | 442 | 94 | 5 | 6 | 2 |
| 7 | 69 | 193,946 | 1,820 | 45 | 16 | 4 |
| 8 | 5 | 2,501 | 149 | 3 | 4 | 2 |
| 9 | 19 | 15,418 | 670 | 9 | 8 | 2 |

```text
classes=50 vertices=49 class_pairs=2500 compatible_families=99 unique_witness=98 by_length=[50, 49]
projection_vertices=49 subsets=3 repeated=2 tuples=2501 realizable=149 injective=3 surjective=4 bijective=2
weight_control Q=8 vertices=49 graph_autos=1764 partitions=2 checked_blocks=50 order_pairs=4
Q=2 distinct=8 orbits=5 maps=143 lifts=32 separate=16 eligible=16 inverters=48 incidences=16 central=5 products=30 normalizers=8 commutators=180 twists=48 pairs=0 intermediate=16 flags=0 point_pairs=0 line_pairs=0 complements=0 autos=0 images=0 kernels=0 ambient=48 stable=30 classes=10 conjugates=16 checks=96 same_only=0 same_extra=0 different_only=0 different_extra=6 triple_checks=0 joint=0 pairwise_only=0 line_extensions=0 exceptional=0 projections=8 singletons=8 lines=0 sign_cliques=0 max_triangles=0 largest=8 candidates=0 false_hits=0 directions=0 line_tests=0 block_line=0 graph_autos=0 translations=0 stabilizers=0 conjugations=0 partitions=0 exceptional_parts=0 checked_blocks=0 order_pairs=0 refinements=0 cross=0
Q=3 distinct=128 orbits=20 maps=2288 lifts=128 separate=64 eligible=64 inverters=768 incidences=256 central=80 products=480 normalizers=32 commutators=11520 twists=3072 pairs=192 intermediate=512 flags=672 point_pairs=672 line_pairs=672 complements=96 autos=768 images=192 kernels=128 ambient=768 stable=120 classes=80 conjugates=512 checks=12288 same_only=0 same_extra=48 different_only=0 different_extra=96 triple_checks=32 joint=0 pairwise_only=32 line_extensions=0 exceptional=32 projections=8 singletons=0 lines=0 sign_cliques=8 max_triangles=0 largest=8 candidates=0 false_hits=0 directions=0 line_tests=0 block_line=0 graph_autos=0 translations=0 stabilizers=0 conjugations=0 partitions=0 exceptional_parts=0 checked_blocks=0 order_pairs=0 refinements=0 cross=0
Q=4 distinct=72 orbits=5 maps=11583 lifts=864 separate=432 eligible=144 inverters=432 incidences=144 central=45 products=270 normalizers=72 commutators=14580 twists=432 pairs=0 intermediate=144 flags=0 point_pairs=0 line_pairs=0 complements=0 autos=0 images=0 kernels=0 ambient=3888 stable=270 classes=10 conjugates=144 checks=7776 same_only=72 same_extra=216 different_only=324 different_extra=162 triple_checks=672 joint=72 pairwise_only=144 line_extensions=0 exceptional=0 projections=8 singletons=0 lines=72 sign_cliques=0 max_triangles=144 largest=216 candidates=216 false_hits=144 directions=0 line_tests=0 block_line=0 graph_autos=0 translations=0 stabilizers=0 conjugations=0 partitions=0 exceptional_parts=0 checked_blocks=0 order_pairs=0 refinements=0 cross=0
classes=21 vertices=16 class_pairs=441 compatible_families=73 unique_witness=64 by_length=[21, 36, 16]
projection_vertices=16 subsets=7 repeated=3 tuples=442 realizable=94 injective=5 surjective=6 bijective=2
classes=21 vertices=16 class_pairs=441 compatible_families=73 unique_witness=64 by_length=[21, 36, 16]
projection_vertices=16 subsets=7 repeated=3 tuples=442 realizable=94 injective=5 surjective=6 bijective=2
classes=21 vertices=16 class_pairs=441 compatible_families=73 unique_witness=64 by_length=[21, 36, 16]
projection_vertices=16 subsets=7 repeated=3 tuples=442 realizable=94 injective=5 surjective=6 bijective=2
classes=21 vertices=16 class_pairs=441 compatible_families=73 unique_witness=64 by_length=[21, 36, 16]
projection_vertices=16 subsets=7 repeated=3 tuples=442 realizable=94 injective=5 surjective=6 bijective=2
classes=21 vertices=16 class_pairs=441 compatible_families=73 unique_witness=64 by_length=[21, 36, 16]
projection_vertices=16 subsets=7 repeated=3 tuples=442 realizable=94 injective=5 surjective=6 bijective=2
classes=21 vertices=16 class_pairs=441 compatible_families=73 unique_witness=64 by_length=[21, 36, 16]
projection_vertices=16 subsets=7 repeated=3 tuples=442 realizable=94 injective=5 surjective=6 bijective=2
classes=21 vertices=16 class_pairs=441 compatible_families=73 unique_witness=64 by_length=[21, 36, 16]
projection_vertices=16 subsets=7 repeated=3 tuples=442 realizable=94 injective=5 surjective=6 bijective=2
classes=21 vertices=16 class_pairs=441 compatible_families=73 unique_witness=64 by_length=[21, 36, 16]
projection_vertices=16 subsets=7 repeated=3 tuples=442 realizable=94 injective=5 surjective=6 bijective=2
Q=5 distinct=512 orbits=20 maps=36608 lifts=512 separate=256 eligible=256 inverters=3072 incidences=1024 central=320 products=1920 normalizers=128 commutators=184320 twists=12288 pairs=768 intermediate=2048 flags=2688 point_pairs=2688 line_pairs=2688 complements=384 autos=3072 images=768 kernels=512 ambient=12288 stable=480 classes=80 conjugates=2048 checks=196608 same_only=384 same_extra=576 different_only=768 different_extra=768 triple_checks=4480 joint=384 pairwise_only=384 line_extensions=384 exceptional=128 projections=8 singletons=0 lines=96 sign_cliques=32 max_triangles=256 largest=128 candidates=96 false_hits=0 directions=24 line_tests=1152 block_line=384 graph_autos=1536 translations=128 stabilizers=96 conjugations=1536 partitions=24 exceptional_parts=0 checked_blocks=168 order_pairs=72 refinements=48 cross=0
classes=65 vertices=36 class_pairs=4225 compatible_families=1755 unique_witness=1584 by_length=[65, 325, 597, 516, 216, 36]
projection_vertices=36 subsets=63 repeated=6 tuples=193946 realizable=1820 injective=45 surjective=16 bijective=4
classes=65 vertices=36 class_pairs=4225 compatible_families=1755 unique_witness=1584 by_length=[65, 325, 597, 516, 216, 36]
projection_vertices=36 subsets=63 repeated=6 tuples=193946 realizable=1820 injective=45 surjective=16 bijective=4
classes=65 vertices=36 class_pairs=4225 compatible_families=1755 unique_witness=1584 by_length=[65, 325, 597, 516, 216, 36]
projection_vertices=36 subsets=63 repeated=6 tuples=193946 realizable=1820 injective=45 surjective=16 bijective=4
classes=65 vertices=36 class_pairs=4225 compatible_families=1755 unique_witness=1584 by_length=[65, 325, 597, 516, 216, 36]
projection_vertices=36 subsets=63 repeated=6 tuples=193946 realizable=1820 injective=45 surjective=16 bijective=4
classes=65 vertices=36 class_pairs=4225 compatible_families=1755 unique_witness=1584 by_length=[65, 325, 597, 516, 216, 36]
projection_vertices=36 subsets=63 repeated=6 tuples=193946 realizable=1820 injective=45 surjective=16 bijective=4
classes=65 vertices=36 class_pairs=4225 compatible_families=1755 unique_witness=1584 by_length=[65, 325, 597, 516, 216, 36]
projection_vertices=36 subsets=63 repeated=6 tuples=193946 realizable=1820 injective=45 surjective=16 bijective=4
classes=65 vertices=36 class_pairs=4225 compatible_families=1755 unique_witness=1584 by_length=[65, 325, 597, 516, 216, 36]
projection_vertices=36 subsets=63 repeated=6 tuples=193946 realizable=1820 injective=45 surjective=16 bijective=4
classes=65 vertices=36 class_pairs=4225 compatible_families=1755 unique_witness=1584 by_length=[65, 325, 597, 516, 216, 36]
projection_vertices=36 subsets=63 repeated=6 tuples=193946 realizable=1820 injective=45 surjective=16 bijective=4
Q=7 distinct=1152 orbits=20 maps=185328 lifts=3456 separate=1728 eligible=576 inverters=6912 incidences=2304 central=720 products=4320 normalizers=288 commutators=933120 twists=27648 pairs=1728 intermediate=4608 flags=6048 point_pairs=6048 line_pairs=6048 complements=864 autos=6912 images=1728 kernels=1152 ambient=62208 stable=1080 classes=80 conjugates=4608 checks=995328 same_only=2880 same_extra=2160 different_only=5184 different_extra=2592 triple_checks=57120 joint=2880 pairwise_only=1440 line_extensions=8640 exceptional=288 projections=8 singletons=0 lines=144 sign_cliques=72 max_triangles=1152 largest=144 candidates=144 false_hits=0 directions=24 line_tests=2592 block_line=1296 graph_autos=3456 translations=288 stabilizers=96 conjugations=3456 partitions=48 exceptional_parts=16 checked_blocks=520 order_pairs=288 refinements=144 cross=128
classes=85 vertices=64 class_pairs=7225 compatible_families=585 unique_witness=512 by_length=[85, 228, 208, 64]
projection_vertices=64 subsets=15 repeated=4 tuples=15418 realizable=670 injective=9 surjective=8 bijective=2
classes=85 vertices=64 class_pairs=7225 compatible_families=585 unique_witness=512 by_length=[85, 228, 208, 64]
projection_vertices=64 subsets=15 repeated=4 tuples=15418 realizable=670 injective=9 surjective=8 bijective=2
classes=85 vertices=64 class_pairs=7225 compatible_families=585 unique_witness=512 by_length=[85, 228, 208, 64]
projection_vertices=64 subsets=15 repeated=4 tuples=15418 realizable=670 injective=9 surjective=8 bijective=2
classes=85 vertices=64 class_pairs=7225 compatible_families=585 unique_witness=512 by_length=[85, 228, 208, 64]
projection_vertices=64 subsets=15 repeated=4 tuples=15418 realizable=670 injective=9 surjective=8 bijective=2
classes=85 vertices=64 class_pairs=7225 compatible_families=585 unique_witness=512 by_length=[85, 228, 208, 64]
projection_vertices=64 subsets=15 repeated=4 tuples=15418 realizable=670 injective=9 surjective=8 bijective=2
classes=85 vertices=64 class_pairs=7225 compatible_families=585 unique_witness=512 by_length=[85, 228, 208, 64]
projection_vertices=64 subsets=15 repeated=4 tuples=15418 realizable=670 injective=9 surjective=8 bijective=2
classes=85 vertices=64 class_pairs=7225 compatible_families=585 unique_witness=512 by_length=[85, 228, 208, 64]
projection_vertices=64 subsets=15 repeated=4 tuples=15418 realizable=670 injective=9 surjective=8 bijective=2
classes=85 vertices=64 class_pairs=7225 compatible_families=585 unique_witness=512 by_length=[85, 228, 208, 64]
projection_vertices=64 subsets=15 repeated=4 tuples=15418 realizable=670 injective=9 surjective=8 bijective=2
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
sha256sum QuotientTuples.lean TupleFibers.lean TupleImageCount.lean TupleSurjection.lean quotient_tuples.rs ClassIntersections.lean ClassCompatibility.lean LatticeSizes.lean
rustc -O --edition 2021 -D warnings quotient_tuples.rs -o "$build/quotient_tuples"
"$build/quotient_tuples"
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
    FiniteRefinements ClassCompatibility ClassIntersections \
    QuotientTuples TupleFibers TupleImageCount TupleSurjection
do
  lake env lean -R "$study" -o "$build/$module.olean" "$study/$module.lean"
done
lake env leanchecker -v QuotientTuples TupleFibers TupleImageCount TupleSurjection
```

<details>
<summary>Source digests, axiom reports and kernel replay</summary>

```text
83eb2d746a47bc4b041b8ac11e4a6607f368c6a4c72c86dfa93a587421a0d365  QuotientTuples.lean
ff28f49e4eb9836cf8ebc0ca94fabc01565cf2185ee8219a187d129872a4cb79  TupleFibers.lean
aed7978bf85a7b2a8b0ec7029405699f056db7a7bd68e3b41341738435c7a5c8  TupleImageCount.lean
89905111f80cb43bf826a030857c50d184f4fae051f881cb44bbda433cca281d  TupleSurjection.lean
850910564c81715480cf4b8edbc938d76fad299102af9aae0e2e63bb60c7aa38  quotient_tuples.rs
576941c7d41b425f2f5ad6457b6ac3604928895f4250f98ff3df60bfdfc220e0  ClassIntersections.lean
f530689cb8aad198e3469594952c97379bf4fc49d5bb38b72efea8f04556ac8c  ClassCompatibility.lean
58c82cd8746851ac94d888c682ee813c0e934ad0089e559ec1b7b7fbfb62bb11  LatticeSizes.lean

'ChebyshevLocal.Effective.tuple_representatives' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.projection_coordinate' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.projection_tuple' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.projection_equal' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.tuple_compatibility' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.tuple_in_range' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.projection_image' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.projection_gcd' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.projection_gcd_pos' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.projection_fiber' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.projection_fiber_card' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.tuple_injective_iff' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.uniform_range_count' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.tuple_image_product' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.tuple_image_count' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.compatible_tuple_count' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.tuple_surjective_pairs' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.tuple_pair_full' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.tuple_surjective_iff' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.tuple_bijective_iff' depends on axioms: [propext, Classical.choice, Quot.sound]
replaying TupleSurjection
replaying TupleImageCount
replaying TupleFibers
replaying QuotientTuples
```

</details>
