# Complementary pairs of invariant partitions

Let $K$ be a field of order $Q\ge5$ and put $n=Q-1$. Fix a
subgroup $H\le S_4$ and a three-cycle $h$ conjugate to its
inverse in $H$. On the [graph of whole joins](JoinAdjacency.md)
above $\langle h\rangle$ write $X$ for the vertex set. Two
invariant equivalences $R,S$ are complementary when

$$
X\longrightarrow X/R\times X/S,\qquad x\longmapsto([x]_R,[x]_S)
$$

is bijective. Equivalently, every class of $R$ meets every
class of $S$ in exactly one vertex.

**Theorem.** The ordered complementary pairs correspond bijectively
to ordered factorizations $de=n$ with $\gcd(d,e)=1$. The class
sizes of the two partitions are $d^2$ and $e^2$, respectively.
Each partition has at most one complement. There are
$2^{\omega(n)}$ ordered complementary pairs, where $\omega(n)$
counts distinct prime factors.

For $n=6$, the ordered pairs of class sizes are $(1,36)$,
$(4,9)$, $(9,4)$ and $(36,1)$. The partitions of class sizes three
and twelve have no complements. This includes both possible orders
of the equality and universal relations.

## From the quotient map to coprime sizes

Let $a,b$ be the class sizes of $R,S$. Equality of the two
[quotient coordinates](QuotientTuples.md) is membership in
$R\cap S$. The map is injective exactly when this meet is equality.
Surjectivity means that for all representatives $x,y$ there
exists a vertex $z$ with $x\,R\,z$ and $z\,S\,y$. This says
that relational composition is universal.

By the [lattice theorem](PartitionLattice.md) the two conditions
become $\gcd(a,b)=1$ and $\operatorname{lcm}(a,b)=n^2$.
The identity relating product, gcd and lcm makes them equivalent
to $ab=n^2$ and $\gcd(a,b)=1$. For fixed $R$ the positive number
$a$ determines $b$ by cancellation. The [refinement theorem](PartitionOrder.md)
gives uniqueness of the partition at that size.

## Allocating prime powers

For a positive integer $m$ let $P(m)$ denote its ordered coprime
factorizations. Map $(u,v)\in P(m)$ to the set of prime factors
of $u$. For a subset $A$ of the primes dividing $m$, define

$$
u_A=\prod_{p\in A}p^{v_p(m)},\qquad
v_A=\prod_{\substack{p\mid m,\ p\text{ prime}\\p\notin A}}p^{v_p(m)}.
$$

The products have disjoint prime supports and multiply to $m$.
Conversely, in a coprime factorization a prime dividing $u$ cannot
divide $v$, so its exponent in $u$ is its full exponent in $m$.
The subset therefore recovers $u$, and cancellation recovers $v$.
The empty and full subsets yield the two trivial factors.
Consequently $|P(m)|=2^{\omega(m)}$.

Squaring both components gives an injection $P(n)\to P(n^2)$.
It is onto because $n$ and $n^2$ have the same prime support.
Hence $a=d^2$ and $b=e^2$ for a unique $(d,e)\in P(n)$.
Both sizes occur since $d$ and $e$ divide $n$. The corresponding
partitions are complementary by the binary criterion. Lean
constructs the equivalence and checks that its two components
square to the respective class sizes.

| Lean module | Main results |
| --- | --- |
| [PrimeAllocations](PrimeAllocations.lean) | `allocation_factors`, `allocation_coprime`, `allocation_recovers` |
| [CoprimeSquares](CoprimeSquares.lean) | `primeAllocationEquiv`, `coprime_pairs_count`, `coprimeSquareEquiv` |
| [BinaryProjection](BinaryProjection.lean) | `binary_injective`, `binary_surjective`, `binary_bijective_iff` |
| [ComplementPairs](ComplementPairs.lean) | `complement_unique`, `complementEquiv`, `complement_equiv_sizes`, `ordered_complement_count` |

## Independent enumeration

The [Rust verifier](partition_complements.rs) takes every ordered
pair of [recovered partitions](quotient_tuples.rs), including equal
inputs. It groups vertices by the two labels, then checks each
class-mask intersection against that fiber, including empty
fibers. The test accepts exactly when all the intersections are
singletons. It also checks that no first partition has two partners.

A separate loop removes maximal prime powers from $n$ by trial
division. It enumerates all binary assignments of these powers,
looks up the partitions by the resulting squared factors and
compares the full set of ordered pairs with the accepted pairs.

[pcc:unverified] Rust 1.78.0 and 1.100.1 agreed. Across 25 graphs,
492 ordered tests checked 97,628 class intersections and found
66 ordered complementary pairs. Counts in the table are per graph.
The field of order eight uses the direct weight graph. The others
use basis-image graphs. Use the `binary_n` lines for these counts.

| Field order | Graphs | Ordered tests | Class intersections | Complementary pairs |
| ---: | ---: | ---: | ---: | ---: |
| 5 | 8 | 9 | 441 | 2 |
| 7 | 8 | 36 | 4,225 | 4 |
| 8 | 1 | 4 | 2,500 | 2 |
| 9 | 8 | 16 | 7,225 | 2 |

```text
classes=50 vertices=49 class_pairs=2500 compatible_families=99 unique_witness=98 by_length=[50, 49]
projection_vertices=49 subsets=3 repeated=2 tuples=2501 realizable=149 injective=3 surjective=4 bijective=2
binary_n=7 ordered_tests=4 intersections=2500 singleton_hits=147 complements=2
weight_control Q=8 vertices=49 graph_autos=1764 partitions=2 checked_blocks=50 order_pairs=4
Q=2 distinct=8 orbits=5 maps=143 lifts=32 separate=16 eligible=16 inverters=48 incidences=16 central=5 products=30 normalizers=8 commutators=180 twists=48 pairs=0 intermediate=16 flags=0 point_pairs=0 line_pairs=0 complements=0 autos=0 images=0 kernels=0 ambient=48 stable=30 classes=10 conjugates=16 checks=96 same_only=0 same_extra=0 different_only=0 different_extra=6 triple_checks=0 joint=0 pairwise_only=0 line_extensions=0 exceptional=0 projections=8 singletons=8 lines=0 sign_cliques=0 max_triangles=0 largest=8 candidates=0 false_hits=0 directions=0 line_tests=0 block_line=0 graph_autos=0 translations=0 stabilizers=0 conjugations=0 partitions=0 exceptional_parts=0 checked_blocks=0 order_pairs=0 refinements=0 cross=0
Q=3 distinct=128 orbits=20 maps=2288 lifts=128 separate=64 eligible=64 inverters=768 incidences=256 central=80 products=480 normalizers=32 commutators=11520 twists=3072 pairs=192 intermediate=512 flags=672 point_pairs=672 line_pairs=672 complements=96 autos=768 images=192 kernels=128 ambient=768 stable=120 classes=80 conjugates=512 checks=12288 same_only=0 same_extra=48 different_only=0 different_extra=96 triple_checks=32 joint=0 pairwise_only=32 line_extensions=0 exceptional=32 projections=8 singletons=0 lines=0 sign_cliques=8 max_triangles=0 largest=8 candidates=0 false_hits=0 directions=0 line_tests=0 block_line=0 graph_autos=0 translations=0 stabilizers=0 conjugations=0 partitions=0 exceptional_parts=0 checked_blocks=0 order_pairs=0 refinements=0 cross=0
Q=4 distinct=72 orbits=5 maps=11583 lifts=864 separate=432 eligible=144 inverters=432 incidences=144 central=45 products=270 normalizers=72 commutators=14580 twists=432 pairs=0 intermediate=144 flags=0 point_pairs=0 line_pairs=0 complements=0 autos=0 images=0 kernels=0 ambient=3888 stable=270 classes=10 conjugates=144 checks=7776 same_only=72 same_extra=216 different_only=324 different_extra=162 triple_checks=672 joint=72 pairwise_only=144 line_extensions=0 exceptional=0 projections=8 singletons=0 lines=72 sign_cliques=0 max_triangles=144 largest=216 candidates=216 false_hits=144 directions=0 line_tests=0 block_line=0 graph_autos=0 translations=0 stabilizers=0 conjugations=0 partitions=0 exceptional_parts=0 checked_blocks=0 order_pairs=0 refinements=0 cross=0
classes=21 vertices=16 class_pairs=441 compatible_families=73 unique_witness=64 by_length=[21, 36, 16]
projection_vertices=16 subsets=7 repeated=3 tuples=442 realizable=94 injective=5 surjective=6 bijective=2
binary_n=4 ordered_tests=9 intersections=441 singleton_hits=80 complements=2
classes=21 vertices=16 class_pairs=441 compatible_families=73 unique_witness=64 by_length=[21, 36, 16]
projection_vertices=16 subsets=7 repeated=3 tuples=442 realizable=94 injective=5 surjective=6 bijective=2
binary_n=4 ordered_tests=9 intersections=441 singleton_hits=80 complements=2
classes=21 vertices=16 class_pairs=441 compatible_families=73 unique_witness=64 by_length=[21, 36, 16]
projection_vertices=16 subsets=7 repeated=3 tuples=442 realizable=94 injective=5 surjective=6 bijective=2
binary_n=4 ordered_tests=9 intersections=441 singleton_hits=80 complements=2
classes=21 vertices=16 class_pairs=441 compatible_families=73 unique_witness=64 by_length=[21, 36, 16]
projection_vertices=16 subsets=7 repeated=3 tuples=442 realizable=94 injective=5 surjective=6 bijective=2
binary_n=4 ordered_tests=9 intersections=441 singleton_hits=80 complements=2
classes=21 vertices=16 class_pairs=441 compatible_families=73 unique_witness=64 by_length=[21, 36, 16]
projection_vertices=16 subsets=7 repeated=3 tuples=442 realizable=94 injective=5 surjective=6 bijective=2
binary_n=4 ordered_tests=9 intersections=441 singleton_hits=80 complements=2
classes=21 vertices=16 class_pairs=441 compatible_families=73 unique_witness=64 by_length=[21, 36, 16]
projection_vertices=16 subsets=7 repeated=3 tuples=442 realizable=94 injective=5 surjective=6 bijective=2
binary_n=4 ordered_tests=9 intersections=441 singleton_hits=80 complements=2
classes=21 vertices=16 class_pairs=441 compatible_families=73 unique_witness=64 by_length=[21, 36, 16]
projection_vertices=16 subsets=7 repeated=3 tuples=442 realizable=94 injective=5 surjective=6 bijective=2
binary_n=4 ordered_tests=9 intersections=441 singleton_hits=80 complements=2
classes=21 vertices=16 class_pairs=441 compatible_families=73 unique_witness=64 by_length=[21, 36, 16]
projection_vertices=16 subsets=7 repeated=3 tuples=442 realizable=94 injective=5 surjective=6 bijective=2
binary_n=4 ordered_tests=9 intersections=441 singleton_hits=80 complements=2
Q=5 distinct=512 orbits=20 maps=36608 lifts=512 separate=256 eligible=256 inverters=3072 incidences=1024 central=320 products=1920 normalizers=128 commutators=184320 twists=12288 pairs=768 intermediate=2048 flags=2688 point_pairs=2688 line_pairs=2688 complements=384 autos=3072 images=768 kernels=512 ambient=12288 stable=480 classes=80 conjugates=2048 checks=196608 same_only=384 same_extra=576 different_only=768 different_extra=768 triple_checks=4480 joint=384 pairwise_only=384 line_extensions=384 exceptional=128 projections=8 singletons=0 lines=96 sign_cliques=32 max_triangles=256 largest=128 candidates=96 false_hits=0 directions=24 line_tests=1152 block_line=384 graph_autos=1536 translations=128 stabilizers=96 conjugations=1536 partitions=24 exceptional_parts=0 checked_blocks=168 order_pairs=72 refinements=48 cross=0
classes=65 vertices=36 class_pairs=4225 compatible_families=1755 unique_witness=1584 by_length=[65, 325, 597, 516, 216, 36]
projection_vertices=36 subsets=63 repeated=6 tuples=193946 realizable=1820 injective=45 surjective=16 bijective=4
binary_n=6 ordered_tests=36 intersections=4225 singleton_hits=540 complements=4
classes=65 vertices=36 class_pairs=4225 compatible_families=1755 unique_witness=1584 by_length=[65, 325, 597, 516, 216, 36]
projection_vertices=36 subsets=63 repeated=6 tuples=193946 realizable=1820 injective=45 surjective=16 bijective=4
binary_n=6 ordered_tests=36 intersections=4225 singleton_hits=540 complements=4
classes=65 vertices=36 class_pairs=4225 compatible_families=1755 unique_witness=1584 by_length=[65, 325, 597, 516, 216, 36]
projection_vertices=36 subsets=63 repeated=6 tuples=193946 realizable=1820 injective=45 surjective=16 bijective=4
binary_n=6 ordered_tests=36 intersections=4225 singleton_hits=540 complements=4
classes=65 vertices=36 class_pairs=4225 compatible_families=1755 unique_witness=1584 by_length=[65, 325, 597, 516, 216, 36]
projection_vertices=36 subsets=63 repeated=6 tuples=193946 realizable=1820 injective=45 surjective=16 bijective=4
binary_n=6 ordered_tests=36 intersections=4225 singleton_hits=540 complements=4
classes=65 vertices=36 class_pairs=4225 compatible_families=1755 unique_witness=1584 by_length=[65, 325, 597, 516, 216, 36]
projection_vertices=36 subsets=63 repeated=6 tuples=193946 realizable=1820 injective=45 surjective=16 bijective=4
binary_n=6 ordered_tests=36 intersections=4225 singleton_hits=540 complements=4
classes=65 vertices=36 class_pairs=4225 compatible_families=1755 unique_witness=1584 by_length=[65, 325, 597, 516, 216, 36]
projection_vertices=36 subsets=63 repeated=6 tuples=193946 realizable=1820 injective=45 surjective=16 bijective=4
binary_n=6 ordered_tests=36 intersections=4225 singleton_hits=540 complements=4
classes=65 vertices=36 class_pairs=4225 compatible_families=1755 unique_witness=1584 by_length=[65, 325, 597, 516, 216, 36]
projection_vertices=36 subsets=63 repeated=6 tuples=193946 realizable=1820 injective=45 surjective=16 bijective=4
binary_n=6 ordered_tests=36 intersections=4225 singleton_hits=540 complements=4
classes=65 vertices=36 class_pairs=4225 compatible_families=1755 unique_witness=1584 by_length=[65, 325, 597, 516, 216, 36]
projection_vertices=36 subsets=63 repeated=6 tuples=193946 realizable=1820 injective=45 surjective=16 bijective=4
binary_n=6 ordered_tests=36 intersections=4225 singleton_hits=540 complements=4
Q=7 distinct=1152 orbits=20 maps=185328 lifts=3456 separate=1728 eligible=576 inverters=6912 incidences=2304 central=720 products=4320 normalizers=288 commutators=933120 twists=27648 pairs=1728 intermediate=4608 flags=6048 point_pairs=6048 line_pairs=6048 complements=864 autos=6912 images=1728 kernels=1152 ambient=62208 stable=1080 classes=80 conjugates=4608 checks=995328 same_only=2880 same_extra=2160 different_only=5184 different_extra=2592 triple_checks=57120 joint=2880 pairwise_only=1440 line_extensions=8640 exceptional=288 projections=8 singletons=0 lines=144 sign_cliques=72 max_triangles=1152 largest=144 candidates=144 false_hits=0 directions=24 line_tests=2592 block_line=1296 graph_autos=3456 translations=288 stabilizers=96 conjugations=3456 partitions=48 exceptional_parts=16 checked_blocks=520 order_pairs=288 refinements=144 cross=128
classes=85 vertices=64 class_pairs=7225 compatible_families=585 unique_witness=512 by_length=[85, 228, 208, 64]
projection_vertices=64 subsets=15 repeated=4 tuples=15418 realizable=670 injective=9 surjective=8 bijective=2
binary_n=8 ordered_tests=16 intersections=7225 singleton_hits=448 complements=2
classes=85 vertices=64 class_pairs=7225 compatible_families=585 unique_witness=512 by_length=[85, 228, 208, 64]
projection_vertices=64 subsets=15 repeated=4 tuples=15418 realizable=670 injective=9 surjective=8 bijective=2
binary_n=8 ordered_tests=16 intersections=7225 singleton_hits=448 complements=2
classes=85 vertices=64 class_pairs=7225 compatible_families=585 unique_witness=512 by_length=[85, 228, 208, 64]
projection_vertices=64 subsets=15 repeated=4 tuples=15418 realizable=670 injective=9 surjective=8 bijective=2
binary_n=8 ordered_tests=16 intersections=7225 singleton_hits=448 complements=2
classes=85 vertices=64 class_pairs=7225 compatible_families=585 unique_witness=512 by_length=[85, 228, 208, 64]
projection_vertices=64 subsets=15 repeated=4 tuples=15418 realizable=670 injective=9 surjective=8 bijective=2
binary_n=8 ordered_tests=16 intersections=7225 singleton_hits=448 complements=2
classes=85 vertices=64 class_pairs=7225 compatible_families=585 unique_witness=512 by_length=[85, 228, 208, 64]
projection_vertices=64 subsets=15 repeated=4 tuples=15418 realizable=670 injective=9 surjective=8 bijective=2
binary_n=8 ordered_tests=16 intersections=7225 singleton_hits=448 complements=2
classes=85 vertices=64 class_pairs=7225 compatible_families=585 unique_witness=512 by_length=[85, 228, 208, 64]
projection_vertices=64 subsets=15 repeated=4 tuples=15418 realizable=670 injective=9 surjective=8 bijective=2
binary_n=8 ordered_tests=16 intersections=7225 singleton_hits=448 complements=2
classes=85 vertices=64 class_pairs=7225 compatible_families=585 unique_witness=512 by_length=[85, 228, 208, 64]
projection_vertices=64 subsets=15 repeated=4 tuples=15418 realizable=670 injective=9 surjective=8 bijective=2
binary_n=8 ordered_tests=16 intersections=7225 singleton_hits=448 complements=2
classes=85 vertices=64 class_pairs=7225 compatible_families=585 unique_witness=512 by_length=[85, 228, 208, 64]
projection_vertices=64 subsets=15 repeated=4 tuples=15418 realizable=670 injective=9 surjective=8 bijective=2
binary_n=8 ordered_tests=16 intersections=7225 singleton_hits=448 complements=2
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
sha256sum PrimeAllocations.lean CoprimeSquares.lean BinaryProjection.lean ComplementPairs.lean partition_complements.rs TupleSurjection.lean QuotientTuples.lean LatticeSizes.lean
rustc -O --edition 2021 -D warnings partition_complements.rs -o "$build/partition_complements"
"$build/partition_complements"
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
    QuotientTuples TupleFibers TupleImageCount TupleSurjection \
    PrimeAllocations CoprimeSquares BinaryProjection ComplementPairs
do
  lake env lean -R "$study" -o "$build/$module.olean" "$study/$module.lean"
done
lake env leanchecker -v PrimeAllocations CoprimeSquares BinaryProjection ComplementPairs
```

<details>
<summary>Source digests, axiom reports and kernel replay</summary>

```text
3a0694e8030bb540dc64468a48037efd3ff0e9c5453d4e5ba4cc17691dcbc401  PrimeAllocations.lean
f85876b1dcc73ca94ad9efa03d80031305a4bcb880592a54bb6818ac57f16996  CoprimeSquares.lean
8cfff086a1556c7d2c21b03fa56b766e1bc513ef282eda71034d5795cc43a58f  BinaryProjection.lean
f5b03c1de8c38fc9d588fd5e8b011a4137e0a38d7ffca242ace31671538261e6  ComplementPairs.lean
d88962b2fc287038ad9943f5fb6d321ef6c41a06567cc41cbfeb42f84ed2c251  partition_complements.rs
89905111f80cb43bf826a030857c50d184f4fae051f881cb44bbda433cca281d  TupleSurjection.lean
83eb2d746a47bc4b041b8ac11e4a6607f368c6a4c72c86dfa93a587421a0d365  QuotientTuples.lean
58c82cd8746851ac94d888c682ee813c0e934ad0089e559ec1b7b7fbfb62bb11  LatticeSizes.lean

'ChebyshevLocal.Effective.allocation_support' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.allocation_factors' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.allocation_product' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.allocation_coprime' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.allocation_recovers' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.pair_support_injective' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.pair_support_surjective' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.coprime_pairs_count' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.square_pair_injective' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.square_pair_bijective' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.binary_equal' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.binary_injective' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.binary_surjective' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.binary_bijective_sizes' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.binary_bijective_iff' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.complement_unique' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.complement_arithmetic' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.complement_sizes_injective' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.complement_sizes_surjective' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.complement_equiv_sizes' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.ordered_complement_count' depends on axioms: [propext, Classical.choice, Quot.sound]
replaying ComplementPairs
replaying BinaryProjection
replaying CoprimeSquares
replaying PrimeAllocations
```

</details>
