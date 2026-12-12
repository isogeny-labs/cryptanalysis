# Neighbor counts between invariant blocks

Fix a finite field $K$ of order $Q\ge5$ and a three-cycle $h$ conjugate
in $H\le S_4$ to its inverse. The [whole-join graph](JoinAutomorphisms.md)
has a chart by triples $w(x)$ of units with product one. Distinct
vertices are adjacent exactly when they agree in one position.

Every [invariant partition](InvariantPartitions.md) is **equitable**.
For a vertex $x$ and a block containing $y$, the number of neighbors of
$x$ in that block depends only on the two blocks.

## Formula

Let $D\le K^\times$ have order $d$. Write $A_D$ for the subgroup of
product-one triples with all entries in $D$ and $B_D$ for the subgroup
whose entries are equal modulo $D$. In each case, the blocks are
cosets of the chosen subgroup. Put $a_i=w_i(x)/w_i(y)$.

For either type the number inside the source block is $3(d-1)$.
For a different target block the following formulas apply.

| Subgroup | Neighbors of $x$ in the block of $y$ | Possible external values |
| --- | --- | --- |
| $A_D$ | $d\cdot\#\{i:a_i\in D\}$ | $0,d$ |
| $B_D$ | $d\cdot\#\{i:a_i^3\in D\}$ | $0,d,3d$ |

The last column gives bounds on the possible values across all
parameters. A given partition need not realize every value.

[pcc:unverified] For example over $\mathbb F_7$, take $D=\{1\}$ and
weights $(1,2,4)$ and $(1,1,1)$. Their ratio is nonconstant and
each entry cubes to one. The two vertices lie in distinct $B_D$
blocks. The first vertex is adjacent to all three vertices of the
second block, with weights $(1,1,1)$, $(2,2,2)$ and $(4,4,4)$.

## Derivation

Let $U$ be either subgroup. Write a candidate target vertex $z$
as $w(z)=u\,w(y)$ with $u\in U$. Matching $x$ in position $i$
then amounts to $u_i=a_i$. Swapping coordinates reduces any such
slice to the first coordinate. If nonempty, division by one solution
identifies the slice with the slice at one. In both subgroups the
latter has exactly the triples $(1,c,c^{-1})$ with $c\in D$.

For $A_D$, the first coordinate can be $t$ precisely when $t\in D$,
as witnessed by $(t,t^{-1},1)$. For $B_D$, the common residue must
cube to one by the product constraint. Conversely, $t^3\in D$
makes $(t,t,t^{-2})$ a valid witness. Thus each matching coordinate
contributes either zero or $d$ candidates.

Two positions determine the third, so each neighbor occurs in just
one slice. Within the source block $x$ itself belongs to all three
slices and must be removed from each. For an external block it never
occurs. Summing the three contributions gives both formulas.

For either membership test let $S$ be the subgroup of units passing
it. Changing either representative multiplies each ratio by an
element of $S$. Hence the matching positions and the neighbor count
depend only on the two blocks. The invariant partition classification
exhausts the possibilities for $U$.

Finally, since the ratios multiply to one, two entries in $S$ force
the third into $S$. For $A_D$ all three hits would put $x$ in the
target block. For $B_D$ they can have different residues, as in the
example above.

| Lean module | Main results |
| --- | --- |
| [BlockSlices](BlockSlices.lean) | `block_slice_count`, `small_slice_exists`, `large_slice_exists` |
| [BlockNeighbors](BlockNeighbors.lean) | `matchSlice`, `neighborAxis`, `degree_by_axis` |
| [BlockDegrees](BlockDegrees.lean) | `internal_degree`, `small_external`, `large_external` |
| [ExternalCounts](ExternalCounts.lean) | `coordinate_hits`, `small_external_values`, `large_external_values` |
| [EquitableBlocks](EquitableBlocks.lean) | `hit_invariant`, `invariant_equitable`, `invariant_internal` |

## Independent checks

The [Rust verifier](equitable_blocks.rs) extends
[invariant partition enumeration](invariant_partitions.rs).
It recovers partitions from automorphism orbits, then counts
neighbors by scanning graph adjacency for each source vertex.
It compares the entire vector of counts within each source block
before checking the formula for every target block. Coincident
partitions are counted once.

[pcc:unverified] The order-eight control builds adjacency directly
from weight triples. The other graphs use basis-image incidence.
Rust 1.78.0 and 1.100.1 produced identical output on all 25 graphs.
The 67,378 vertex–block comparisons included 1,152 external
occurrences of $3d$. Counts in the last three columns are per graph.

| Field order | Graphs | Partitions | Comparisons | External $3d$ |
| ---: | ---: | ---: | ---: | ---: |
| 5 | 8 | 3 | 336 | 0 |
| 7 | 8 | 6 | 2340 | 144 |
| 8 | 1 | 2 | 2450 | 0 |
| 9 | 8 | 4 | 5440 | 0 |

```text
equitable_q=8 partitions=2 vertex_block_checks=2450 exceptional=0
weight_control Q=8 vertices=49 graph_autos=1764 partitions=2
Q=2 distinct=8 orbits=5 maps=143 lifts=32 separate=16 eligible=16 inverters=48 incidences=16 central=5 products=30 normalizers=8 commutators=180 twists=48 pairs=0 intermediate=16 flags=0 point_pairs=0 line_pairs=0 complements=0 autos=0 images=0 kernels=0 ambient=48 stable=30 classes=10 conjugates=16 checks=96 same_only=0 same_extra=0 different_only=0 different_extra=6 triple_checks=0 joint=0 pairwise_only=0 line_extensions=0 exceptional=0 projections=8 singletons=8 lines=0 sign_cliques=0 max_triangles=0 largest=8 candidates=0 false_hits=0 directions=0 line_tests=0 block_line=0 graph_autos=0 translations=0 stabilizers=0 conjugations=0 partitions=0 exceptional_parts=0
Q=3 distinct=128 orbits=20 maps=2288 lifts=128 separate=64 eligible=64 inverters=768 incidences=256 central=80 products=480 normalizers=32 commutators=11520 twists=3072 pairs=192 intermediate=512 flags=672 point_pairs=672 line_pairs=672 complements=96 autos=768 images=192 kernels=128 ambient=768 stable=120 classes=80 conjugates=512 checks=12288 same_only=0 same_extra=48 different_only=0 different_extra=96 triple_checks=32 joint=0 pairwise_only=32 line_extensions=0 exceptional=32 projections=8 singletons=0 lines=0 sign_cliques=8 max_triangles=0 largest=8 candidates=0 false_hits=0 directions=0 line_tests=0 block_line=0 graph_autos=0 translations=0 stabilizers=0 conjugations=0 partitions=0 exceptional_parts=0
Q=4 distinct=72 orbits=5 maps=11583 lifts=864 separate=432 eligible=144 inverters=432 incidences=144 central=45 products=270 normalizers=72 commutators=14580 twists=432 pairs=0 intermediate=144 flags=0 point_pairs=0 line_pairs=0 complements=0 autos=0 images=0 kernels=0 ambient=3888 stable=270 classes=10 conjugates=144 checks=7776 same_only=72 same_extra=216 different_only=324 different_extra=162 triple_checks=672 joint=72 pairwise_only=144 line_extensions=0 exceptional=0 projections=8 singletons=0 lines=72 sign_cliques=0 max_triangles=144 largest=216 candidates=216 false_hits=144 directions=0 line_tests=0 block_line=0 graph_autos=0 translations=0 stabilizers=0 conjugations=0 partitions=0 exceptional_parts=0
equitable_q=5 partitions=3 vertex_block_checks=336 exceptional=0
equitable_q=5 partitions=3 vertex_block_checks=336 exceptional=0
equitable_q=5 partitions=3 vertex_block_checks=336 exceptional=0
equitable_q=5 partitions=3 vertex_block_checks=336 exceptional=0
equitable_q=5 partitions=3 vertex_block_checks=336 exceptional=0
equitable_q=5 partitions=3 vertex_block_checks=336 exceptional=0
equitable_q=5 partitions=3 vertex_block_checks=336 exceptional=0
equitable_q=5 partitions=3 vertex_block_checks=336 exceptional=0
Q=5 distinct=512 orbits=20 maps=36608 lifts=512 separate=256 eligible=256 inverters=3072 incidences=1024 central=320 products=1920 normalizers=128 commutators=184320 twists=12288 pairs=768 intermediate=2048 flags=2688 point_pairs=2688 line_pairs=2688 complements=384 autos=3072 images=768 kernels=512 ambient=12288 stable=480 classes=80 conjugates=2048 checks=196608 same_only=384 same_extra=576 different_only=768 different_extra=768 triple_checks=4480 joint=384 pairwise_only=384 line_extensions=384 exceptional=128 projections=8 singletons=0 lines=96 sign_cliques=32 max_triangles=256 largest=128 candidates=96 false_hits=0 directions=24 line_tests=1152 block_line=384 graph_autos=1536 translations=128 stabilizers=96 conjugations=1536 partitions=24 exceptional_parts=0
equitable_q=7 partitions=6 vertex_block_checks=2340 exceptional=144
equitable_q=7 partitions=6 vertex_block_checks=2340 exceptional=144
equitable_q=7 partitions=6 vertex_block_checks=2340 exceptional=144
equitable_q=7 partitions=6 vertex_block_checks=2340 exceptional=144
equitable_q=7 partitions=6 vertex_block_checks=2340 exceptional=144
equitable_q=7 partitions=6 vertex_block_checks=2340 exceptional=144
equitable_q=7 partitions=6 vertex_block_checks=2340 exceptional=144
equitable_q=7 partitions=6 vertex_block_checks=2340 exceptional=144
Q=7 distinct=1152 orbits=20 maps=185328 lifts=3456 separate=1728 eligible=576 inverters=6912 incidences=2304 central=720 products=4320 normalizers=288 commutators=933120 twists=27648 pairs=1728 intermediate=4608 flags=6048 point_pairs=6048 line_pairs=6048 complements=864 autos=6912 images=1728 kernels=1152 ambient=62208 stable=1080 classes=80 conjugates=4608 checks=995328 same_only=2880 same_extra=2160 different_only=5184 different_extra=2592 triple_checks=57120 joint=2880 pairwise_only=1440 line_extensions=8640 exceptional=288 projections=8 singletons=0 lines=144 sign_cliques=72 max_triangles=1152 largest=144 candidates=144 false_hits=0 directions=24 line_tests=2592 block_line=1296 graph_autos=3456 translations=288 stabilizers=96 conjugations=3456 partitions=48 exceptional_parts=16
equitable_q=9 partitions=4 vertex_block_checks=5440 exceptional=0
equitable_q=9 partitions=4 vertex_block_checks=5440 exceptional=0
equitable_q=9 partitions=4 vertex_block_checks=5440 exceptional=0
equitable_q=9 partitions=4 vertex_block_checks=5440 exceptional=0
equitable_q=9 partitions=4 vertex_block_checks=5440 exceptional=0
equitable_q=9 partitions=4 vertex_block_checks=5440 exceptional=0
equitable_q=9 partitions=4 vertex_block_checks=5440 exceptional=0
equitable_q=9 partitions=4 vertex_block_checks=5440 exceptional=0
Q=9 distinct=2048 orbits=20 maps=585728 lifts=2048 separate=1024 eligible=1024 inverters=12288 incidences=4096 central=1280 products=7680 normalizers=512 commutators=2949120 twists=49152 pairs=3072 intermediate=8192 flags=10752 point_pairs=10752 line_pairs=10752 complements=1536 autos=12288 images=3072 kernels=2048 ambient=196608 stable=1920 classes=80 conjugates=8192 checks=3145728 same_only=10752 same_extra=5376 different_only=18432 different_extra=6144 triple_checks=333312 joint=10752 pairwise_only=3584 line_extensions=53760 exceptional=512 projections=8 singletons=0 lines=192 sign_cliques=128 max_triangles=3072 largest=192 candidates=192 false_hits=0 directions=24 line_tests=4608 block_line=3072 graph_autos=12288 translations=512 stabilizers=192 conjugations=12288 partitions=32 exceptional_parts=0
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
sha256sum BlockSlices.lean BlockNeighbors.lean BlockDegrees.lean ExternalCounts.lean EquitableBlocks.lean equitable_blocks.rs TripleBlocks.lean BlockBounds.lean BlockResidue.lean InvariantPartitions.lean
rustc -O --edition 2021 -D warnings equitable_blocks.rs -o "$build/equitable_blocks"
"$build/equitable_blocks"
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
    PrimeAllocations CoprimeSquares BinaryProjection ComplementPairs \
    CoordinatePowers AllocationCriteria CartesianFamilies CartesianCounts \
    LabelKernels RelabelFamilies FamilyStabilizers UnlabeledFamilies \
    LabelAction LabelFixedPoints LabelBurnside \
    BlockSlices BlockNeighbors BlockDegrees ExternalCounts EquitableBlocks
do
  lake env lean -R "$study" -o "$build/$module.olean" "$study/$module.lean"
done
lake env leanchecker -v BlockSlices BlockNeighbors BlockDegrees ExternalCounts EquitableBlocks
```

<details>
<summary>Source digests, axiom reports and kernel replay</summary>

```text
09dd226e3684ae906b7c368dc9a27da4914035f7c7a02acc36e4e77cd05b1c2c  BlockSlices.lean
311924eae3a0cb2f378daf732c6098112c312b92c4984d1ec496ce0e21fedb4d  BlockNeighbors.lean
798f6d763217ed39dbbd9af278c5ac2be7fb3c765df8ec83486b07756c5abc16  BlockDegrees.lean
aa6be7f90352294f6c507a8631c1ca9143d5988d6b92b0053ded7da9177dfac6  ExternalCounts.lean
b9004de3c202dab5ee690d9976a8b1a300deb13cfcefad8bb3e0673954b36f46  EquitableBlocks.lean
9a9d39a356241aa4f4a795fdcb3aad241e766abda8d119beab66c8c6e215be45  equitable_blocks.rs
0352f9c0b95a657ca9810ac8f1778e0a52ae1ab6097592d33b6edd1077ebc001  TripleBlocks.lean
f667637aabf9d0c2f19fac2833eecd2a60ffee92a6ca958bfad840484c09ad0c  BlockBounds.lean
72694145f0674a3ba993f2e6c47634045c3ed8192faf4ace1bcf05fde037b8be  BlockResidue.lean
26e549a55d5dc1897b2748c7d89643b98257e053407f059c7f33cb808003387d  InvariantPartitions.lean

'ChebyshevLocal.Effective.small_slice_exists' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.large_slice_exists' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.switch_twice' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.block_slice_count' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.card_delete_match' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.degree_by_axis' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.small_rule' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.large_rule' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.rule_entry' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.rule_match' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.internal_degree' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.external_degree' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.small_external' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.large_external' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.coordinate_hits' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.small_external_values' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.large_external_values' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.hit_invariant' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.equitable_rule' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.invariant_equitable' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.invariant_internal' depends on axioms: [propext, Classical.choice, Quot.sound]
replaying EquitableBlocks
replaying ExternalCounts
replaying BlockDegrees
replaying BlockNeighbors
replaying BlockSlices
```

</details>
