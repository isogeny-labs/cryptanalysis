# The lattice of invariant join partitions

Fix a finite field $K$ of order $Q\ge5$, a subgroup $H\le S_4$
and a three-cycle $h$ conjugate to its inverse in $H$. Consider the
[graph of whole joins](JoinAdjacency.md) over $\langle h\rangle$.
Order its automorphism-invariant equivalences by refinement.
Write $s(R)$ for the common size of the classes of $R$.

**Theorem.** These partitions form a distributive lattice.
The meet is intersection and the join is relational composition
in either order. Their sizes satisfy

$$
s(R\cap S)=\gcd(s(R),s(S)),\qquad
s(R\circ S)=\operatorname{lcm}(s(R),s(S)).
$$

For example, in the field of order seven, the partitions of
sizes four and nine meet in equality and generate the universal
relation. The partitions of sizes four and twelve meet in the
former and generate the latter.

## Reversing a path

Use $R\circ S$ for the relation given by a path $x\,R\,z\,S\,y$.
By the [subgroup description](InvariantPartitions.md), these two
steps test membership of $w(x)/w(z)$ and $w(z)/w(y)$ in the
respective subgroups of product-one triples. Choose the unique
vertex $v$ with

$$
w(v)=w(x)w(z)^{-1}w(y).
$$

Now $w(x)/w(v)=w(z)/w(y)$ and $w(v)/w(y)=w(x)/w(z)$.
This gives $x\,S\,v\,R\,y$ and hence commutation by symmetry
of the argument.

Composition is reflexive. Reversing a path and commuting the
relations gives symmetry. In two consecutive paths, commute the
middle pair of steps, then combine adjacent steps of the same
relation. This gives transitivity. Graph automorphisms take
witnesses to witnesses, so the composition is invariant.

Each input refines the composition by reflexivity. Any equivalence
coarser than both contains the composition by transitivity, even
if that common coarsening is not invariant. Intersection has the
dual property directly.

## Closure of the size spectrum

Let $n=Q-1$. By the [refinement theorem](PartitionOrder.md), the
admissible sizes are $d^2$ for $d\mid n$ and $3d^2$ for $3d\mid n$.
An equivalent description is

$$
a\mid n^2,\qquad
d^2\mid a\mid 3d^2\quad\text{for some }d>0.
$$

Indeed, $a/d^2$ must be one or three. In the second case,
$3d^2\mid n^2$ implies $3d\mid n$ by cancelling $d^2$ and using
primality of three.

Suppose $a,b$ have witnesses $d,e$. For the gcd use
$\gcd(d,e)$ as witness, and for the lcm use $\operatorname{lcm}(d,e)$.
Both operations preserve divisibility, commute with squaring and
factor out a common multiplier. Thus the lower and upper bounds
are preserved, and both results divide $n^2$.

Every admissible size occurs once, and refinement is exactly
divisibility. Therefore the partitions with these gcd and lcm
sizes realize the greatest lower bound and least upper bound.
For each prime the two size operations take the minimum and
maximum of the corresponding exponents. These operations distribute
over each other. Uniqueness at each size transfers both distributive
laws to equality of relations.

| Lean module | Main results |
| --- | --- |
| [JoinRelations](JoinRelations.lean) | `meet_invariant`, `meet_greatest`, `comp_least`, `comp_commutes`, `comp_invariant` |
| [SizeArithmetic](SizeArithmetic.lean) | `size_bounds`, `gcd_square`, `lcm_square`, `gcd_distributes`, `lcm_distributes` |
| [SizeClosure](SizeClosure.lean) | `admissible_gcd`, `admissible_lcm`, `gcd_partition`, `lcm_partition` |
| [LatticeSizes](LatticeSizes.lean) | `meet_size`, `comp_size`, `meet_distributes`, `comp_distributes` |

## Independent checks

The [Rust verifier](partition_lattice.rs) extends the
[refinement enumeration](partition_order.rs). For each ordered
pair of partitions it intersects the label relations and merges
classes along the second relation to obtain the generated
equivalence. For every ordered vertex pair it checks the
intersection and independently searches for intermediate vertices
in both orders of composition. It checks the universal properties
against every enumerated partition, compares class sizes with the
Euclidean gcd and corresponding lcm, and locates both outputs in
the original partition set. It then tests both distributive
identities on all ordered triples.

[pcc:unverified] The order-eight control starts directly from the
weight graph. Elements are binary polynomials reduced modulo
$X^3+X+1$, irreducible since it is cubic with no binary root.
Each pair of units determines a third by the product-one condition.
Two distinct vertices are adjacent if they share a coordinate.
The same maximal clique, line, incidence permutation and pair
orbit procedures recover 1,764 automorphisms on 49 vertices and
exactly two invariant partitions. This checks the primitive case
with seven units. The other fields use basis-image graphs.

[pcc:unverified] Rust 1.78.0 and 1.100.1 agreed across 25 graphs.
There were 106 partitions, 492 ordered pairs and 2,464 ordered
triples. Pairs and triples include repeated inputs. Each row
totals the tests within its graphs.

| Field order | Graphs | Partitions | Ordered pairs | Ordered triples |
| ---: | ---: | ---: | ---: | ---: |
| 5 | 8 | 24 | 72 | 216 |
| 7 | 8 | 48 | 288 | 1,728 |
| 8 | 1 | 2 | 4 | 8 |
| 9 | 8 | 32 | 128 | 512 |

```text
weight_control Q=8 vertices=49 graph_autos=1764 partitions=2 checked_blocks=50 order_pairs=4
Q=2 distinct=8 orbits=5 maps=143 lifts=32 separate=16 eligible=16 inverters=48 incidences=16 central=5 products=30 normalizers=8 commutators=180 twists=48 pairs=0 intermediate=16 flags=0 point_pairs=0 line_pairs=0 complements=0 autos=0 images=0 kernels=0 ambient=48 stable=30 classes=10 conjugates=16 checks=96 same_only=0 same_extra=0 different_only=0 different_extra=6 triple_checks=0 joint=0 pairwise_only=0 line_extensions=0 exceptional=0 projections=8 singletons=8 lines=0 sign_cliques=0 max_triangles=0 largest=8 candidates=0 false_hits=0 directions=0 line_tests=0 block_line=0 graph_autos=0 translations=0 stabilizers=0 conjugations=0 partitions=0 exceptional_parts=0 checked_blocks=0 order_pairs=0 refinements=0 cross=0
Q=3 distinct=128 orbits=20 maps=2288 lifts=128 separate=64 eligible=64 inverters=768 incidences=256 central=80 products=480 normalizers=32 commutators=11520 twists=3072 pairs=192 intermediate=512 flags=672 point_pairs=672 line_pairs=672 complements=96 autos=768 images=192 kernels=128 ambient=768 stable=120 classes=80 conjugates=512 checks=12288 same_only=0 same_extra=48 different_only=0 different_extra=96 triple_checks=32 joint=0 pairwise_only=32 line_extensions=0 exceptional=32 projections=8 singletons=0 lines=0 sign_cliques=8 max_triangles=0 largest=8 candidates=0 false_hits=0 directions=0 line_tests=0 block_line=0 graph_autos=0 translations=0 stabilizers=0 conjugations=0 partitions=0 exceptional_parts=0 checked_blocks=0 order_pairs=0 refinements=0 cross=0
Q=4 distinct=72 orbits=5 maps=11583 lifts=864 separate=432 eligible=144 inverters=432 incidences=144 central=45 products=270 normalizers=72 commutators=14580 twists=432 pairs=0 intermediate=144 flags=0 point_pairs=0 line_pairs=0 complements=0 autos=0 images=0 kernels=0 ambient=3888 stable=270 classes=10 conjugates=144 checks=7776 same_only=72 same_extra=216 different_only=324 different_extra=162 triple_checks=672 joint=72 pairwise_only=144 line_extensions=0 exceptional=0 projections=8 singletons=0 lines=72 sign_cliques=0 max_triangles=144 largest=216 candidates=216 false_hits=144 directions=0 line_tests=0 block_line=0 graph_autos=0 translations=0 stabilizers=0 conjugations=0 partitions=0 exceptional_parts=0 checked_blocks=0 order_pairs=0 refinements=0 cross=0
Q=5 distinct=512 orbits=20 maps=36608 lifts=512 separate=256 eligible=256 inverters=3072 incidences=1024 central=320 products=1920 normalizers=128 commutators=184320 twists=12288 pairs=768 intermediate=2048 flags=2688 point_pairs=2688 line_pairs=2688 complements=384 autos=3072 images=768 kernels=512 ambient=12288 stable=480 classes=80 conjugates=2048 checks=196608 same_only=384 same_extra=576 different_only=768 different_extra=768 triple_checks=4480 joint=384 pairwise_only=384 line_extensions=384 exceptional=128 projections=8 singletons=0 lines=96 sign_cliques=32 max_triangles=256 largest=128 candidates=96 false_hits=0 directions=24 line_tests=1152 block_line=384 graph_autos=1536 translations=128 stabilizers=96 conjugations=1536 partitions=24 exceptional_parts=0 checked_blocks=168 order_pairs=72 refinements=48 cross=0
Q=7 distinct=1152 orbits=20 maps=185328 lifts=3456 separate=1728 eligible=576 inverters=6912 incidences=2304 central=720 products=4320 normalizers=288 commutators=933120 twists=27648 pairs=1728 intermediate=4608 flags=6048 point_pairs=6048 line_pairs=6048 complements=864 autos=6912 images=1728 kernels=1152 ambient=62208 stable=1080 classes=80 conjugates=4608 checks=995328 same_only=2880 same_extra=2160 different_only=5184 different_extra=2592 triple_checks=57120 joint=2880 pairwise_only=1440 line_extensions=8640 exceptional=288 projections=8 singletons=0 lines=144 sign_cliques=72 max_triangles=1152 largest=144 candidates=144 false_hits=0 directions=24 line_tests=2592 block_line=1296 graph_autos=3456 translations=288 stabilizers=96 conjugations=3456 partitions=48 exceptional_parts=16 checked_blocks=520 order_pairs=288 refinements=144 cross=128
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
sha256sum JoinRelations.lean SizeArithmetic.lean SizeClosure.lean LatticeSizes.lean partition_lattice.rs PrimitiveJoins.lean SizeSpectrum.lean PartitionSizes.lean
rustc -O --edition 2021 -D warnings partition_lattice.rs -o "$build/partition_lattice"
"$build/partition_lattice"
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
    JoinRelations SizeArithmetic SizeClosure LatticeSizes
do
  lake env lean -R "$study" -o "$build/$module.olean" "$study/$module.lean"
done
lake env leanchecker -v JoinRelations SizeArithmetic SizeClosure LatticeSizes
```

<details>
<summary>Source digests, axiom reports and kernel replay</summary>

```text
591afef41727c2b4886cc5a90600b0f8d5229c623261991d28780ea3eaefdab9  JoinRelations.lean
b9d296f21f5f20949508c25a1e64e0b94fc07dbf313c423868df5fdb12309806  SizeArithmetic.lean
ab6d73e221c163ccebe02504ce55fcbe7723fd76b07a0b5c35b17e1d70382892  SizeClosure.lean
58c82cd8746851ac94d888c682ee813c0e934ad0089e559ec1b7b7fbfb62bb11  LatticeSizes.lean
f9133768d06642cba00f89073362bffffc91c36fac88b1fb9c0dcaef26017c6c  partition_lattice.rs
51d2bde6925dc9a09d976d9cb6021a572673f617793ade631c830fb2201e85e7  PrimitiveJoins.lean
84f1f98be8be6120bdc3b27a8624d47affc3caf7a990e89ce13c5fcd0ff88311  SizeSpectrum.lean
fefacdd1372dfe8710fe79b9f3173544857f0837f3f7059443ce58ce16c34663  PartitionSizes.lean

'ChebyshevLocal.Effective.meet_invariant' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.meet_greatest' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.comp_least' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.reverse_block_path' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.comp_commutes' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.comp_invariant' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.gcd_square' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.lcm_square' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.gcd_distributes' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.lcm_distributes' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.size_bounds' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.admissible_gcd' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.admissible_lcm' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.size_nonzero' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.gcd_partition' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.lcm_partition' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.meet_size' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.comp_size' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.meet_distributes' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.comp_distributes' depends on axioms: [propext, Classical.choice, Quot.sound]
replaying LatticeSizes
replaying SizeClosure
replaying SizeArithmetic
replaying JoinRelations
```

</details>
