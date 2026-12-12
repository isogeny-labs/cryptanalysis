# Refinement of invariant partitions

Let $K$ be a field of order $Q\ge5$ and put $n=Q-1$. Fix a
subgroup $H\le S_4$ and a three-cycle $h$ conjugate in $H$ to
its inverse. Consider the [graph of joins](JoinAdjacency.md)
above $\langle h\rangle$ with its full automorphism group.

**Theorem.** Each invariant partition has uniform block size.
There is exactly one invariant partition of each size in

$$
\{d^2:d\mid n\}\ \cup\ \{3d^2:3d\mid n\},
$$

and there are no others. One partition refines another precisely
when its block size divides the other block size. The action is
primitive exactly when $n$ is prime.

## Where the factor of three enters

By the [classification of invariant partitions](InvariantPartitions.md),
each class is a translate of a stable subgroup of the product-one
triples $T$. More explicitly, if the relation comes from $U\le T$,
the map $y\mapsto w(y)/w(x)$ takes the class of $x$ bijectively to
$U$. Its inverse sends $a$ to the vertex with weights $a w(x)$.
This gives uniformity and identifies refinement with subgroup
inclusion by testing the class of the all-ones vertex.

For $D\le K^\times$ of order $d$, write $A_D$ for the triples with
all entries in $D$, and $B_D$ for those with all entries in the
same coset of $D$. Choosing two entries freely gives $|A_D|=d^2$.
On $B_D$ the common coset map has kernel $A_D$ and image the cube
roots of one in $K^\times/D$. The quotient is cyclic of order $n/d$,
so the image has order $\gcd(3,n/d)$. Hence

$$
|B_D|=d^2\gcd(3,n/d).
$$

If three does not divide the index, $B_D=A_D$. Henceforth use the
second family only when $3d$ divides $n$. Every divisor $d$ of
$n$ occurs as a subgroup order, by taking the kernel of the
$d$th power map on the units. This realizes the full size spectrum.

## Why divisibility suffices

Let $D,E$ have orders $d,e$. Inclusion always implies divisibility
by Lagrange's theorem. For the converse the four cases are as follows.

| Finer subgroup | Coarser subgroup | Size condition | Consequence |
| --- | --- | --- | --- |
| $A_D$ | $A_E$ | $d^2\mid e^2$ | $d\mid e$ |
| $B_D$ | $B_E$ | $3d^2\mid 3e^2$ | $d\mid e$ |
| $A_D$ | $B_E$ | $d^2\mid 3e^2$ | $d\mid e$ |
| $B_D$ | $A_E$ | $3d^2\mid e^2$ | $3d\mid e$ |

For the last implication, first write $e=dm$ since $d^2\mid e^2$.
Cancelling $d^2$ shows $3\mid m^2$, hence $3\mid m$. For the
third implication multiply by three to get $3d^2\mid(3e)^2$,
apply the last implication and cancel three.

In the first three cases $D\le E$ by cyclicity, and both families
are monotone in the unit subgroup. For the third case also use
$A_E\le B_E$. In the fourth case every coordinate $u_i$ of a
triple in $B_D$ satisfies $u_i^3\in D$. Thus $u_i^{3d}=1$.
Since $3d\mid e$, each $u_i$ lies in the kernel of the $e$th
power map, which is $E$. This gives the required inclusion in all
cases. Equal sizes imply mutual refinement and therefore equality.

## Primitivity

Equality has block size one and the universal relation has size
$n^2$. A proper divisor $1<d<n$ yields an intermediate size $d^2$.
Conversely, a prime $n\ge4$ has no such divisor and cannot be
divisible by three. Only the two extreme partitions remain.
Transitivity follows from the [regular translations](JoinSemidirect.md).

| Lean module | Main results |
| --- | --- |
| [BlockOrders](BlockOrders.lean) | `small_order`, `large_order`, `stable_cases` |
| [BlockDivisibility](BlockDivisibility.lean) | `large_le_small`, `stable_le_iff_dvd` |
| [PartitionSizes](PartitionSizes.lean) | `uniform_size`, `refines_iff_dvd`, `partition_unique` |
| [SizeSpectrum](SizeSpectrum.lean) | `realize_size`, `unique_size_spectrum` |
| [PrimitiveJoins](PrimitiveJoins.lean) | `only_extreme_sizes`, `primitive_iff_prime` |

## Independent checks

The [Rust verifier](partition_order.rs) uses partitions generated
from the [permutation orbits](invariant_partitions.rs). It counts
the occurrences of each canonical label to check every block,
rejects repeated sizes and compares the observed size set to the
formula. For each ordered pair, including equal partitions, it
tests whether vertices sharing a label in the first also share a
label in the second. It compares the result to divisibility.

[pcc:unverified] Rust 1.78.0 and 1.100.1 agreed. Across 24 graphs
the verifier counted 1,368 blocks and checked 488 ordered comparisons,
of which 272 were refinements. The 128 comparisons between different
families all came from the order-seven field. All three fields have
composite unit group order, so the positive primitive case is covered
by the Lean proof only in this study.

[pcc:unverified] The sizes below are per graph. Counts sum over
eight graphs for each field.

| Field order | Sizes | Blocks | Ordered pairs | Refinements |
| ---: | --- | ---: | ---: | ---: |
| 5 | 1, 4, 16 | 168 | 72 | 48 |
| 7 | 1, 3, 4, 9, 12, 36 | 520 | 288 | 144 |
| 9 | 1, 4, 16, 64 | 680 | 128 | 80 |

```text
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
sha256sum BlockOrders.lean BlockDivisibility.lean PartitionSizes.lean SizeSpectrum.lean PrimitiveJoins.lean partition_order.rs InvariantPartitions.lean TripleBlocks.lean BlockResidue.lean
rustc -O --edition 2021 -D warnings partition_order.rs -o "$build/partition_order"
"$build/partition_order"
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
    BlockOrders BlockDivisibility PartitionSizes SizeSpectrum PrimitiveJoins
do
  lake env lean -R "$study" -o "$build/$module.olean" "$study/$module.lean"
done
lake env leanchecker -v BlockOrders BlockDivisibility PartitionSizes SizeSpectrum PrimitiveJoins
```

<details>
<summary>Source digests, axiom reports and kernel replay</summary>

```text
b57150fffefd24888671e532bddef10c61742eb0799207fd9f7eb577543512c2  BlockOrders.lean
edb601910ec0fc8441423a6ff19f9692c472534a7e1c2aeebc7f983879750c02  BlockDivisibility.lean
fefacdd1372dfe8710fe79b9f3173544857f0837f3f7059443ce58ce16c34663  PartitionSizes.lean
84f1f98be8be6120bdc3b27a8624d47affc3caf7a990e89ce13c5fcd0ff88311  SizeSpectrum.lean
51d2bde6925dc9a09d976d9cb6021a572673f617793ade631c830fb2201e85e7  PrimitiveJoins.lean
338bb652f4de1b23c731005b7e778346702bddfa692ec2424bf5c2b90b6d6944  partition_order.rs
26e549a55d5dc1897b2748c7d89643b98257e053407f059c7f33cb808003387d  InvariantPartitions.lean
0352f9c0b95a657ca9810ac8f1778e0a52ae1ab6097592d33b6edd1077ebc001  TripleBlocks.lean
72694145f0674a3ba993f2e6c47634045c3ed8192faf4ace1bcf05fde037b8be  BlockResidue.lean

'ChebyshevLocal.Effective.small_order' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.common_coset_range' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.large_order' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.large_order_three' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.large_eq_small' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.stable_cases' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.triple_square_dvd' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.square_dvd_triple' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.small_mono' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.large_mono' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.block_cube' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.unit_kernel' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.large_le_small' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.stable_le_iff_dvd' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.class_size_block' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.refines_block_iff' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.uniform_size' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.refines_iff_dvd' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.partition_unique' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.size_units' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.size_index_iff' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.units_of_size' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.stable_size' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.realize_size' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.size_spectrum' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.unique_size_spectrum' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.only_extreme_sizes' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.join_eq_invariant' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.join_all_invariant' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.eq_class_size' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.all_class_size' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.primitive_iff_prime' depends on axioms: [propext, Classical.choice, Quot.sound]
replaying PrimitiveJoins
replaying SizeSpectrum
replaying PartitionSizes
replaying BlockDivisibility
replaying BlockOrders
```

</details>
