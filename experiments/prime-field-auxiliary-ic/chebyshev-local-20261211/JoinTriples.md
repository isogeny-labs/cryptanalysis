# Common neighbors and triple intersections above one rotation group

Fix a reversible three-cycle $h$ in $H\le S_4$ and a field $K$.
Use the [orientation and coordinates](JoinAdjacency.md) of whole
joins whose rotations project onto $\langle h\rangle$. Write $J_x$
for the join of the oriented lift $x$ and $w_i(x)$ for entry $i$
of its normalized triple $(a,b,(ab)^{-1})$. Two distinct joins are
neighbors when an involution inverts both rotations. Their triples
then agree in exactly one position.

**Triple criterion.** A single involution inverts the rotations of
three distinct joins exactly when all three triples agree in the
same position. Call such triples aligned. For aligned triples every
common inverter of the first pair works for the third join too.
The triple intersection then equals the full intersection of the
first pair. Otherwise only the shared diagonal subgroup remains.

| Triple | Intersection order in characteristic two | In all other characteristics, including three |
| --- | ---: | ---: |
| Aligned | 2 | 8 |
| Pairwise adjacent without a simultaneous inverter | 1 | 4 |
| Contains a nonadjacent pair | 1 | 4 |

For a finite field of order $Q$, set $t=Q-1$. A common neighbor is
distinct from both endpoints and adjacent to each.

| Distinct endpoints | Common neighbors | With a simultaneous inverter | Without one |
| --- | ---: | ---: | ---: |
| Adjacent | $t$ | $t-2$ | $2$ |
| Nonadjacent | $6$ | $0$ | $6$ |

[pcc:unverified] Over the field of order 2 there is just one join.
Over the field of order 3 there are four joins, all pairwise adjacent.
Each pair has two common neighbors and no triangle has a simultaneous
inverter. For instance the triples $(1,1,1)$, $(1,-1,-1)$ and
$(-1,1,-1)$ match in three different positions. Their intersection
has order 4. The graph is complete exactly for $Q\le 3$.

## Keeping the same involution

Fix an involution $u$ inverting $x$. The projection of $xu$ reverses
$h$. After the fixed vertex relabeling it swaps two moving vertices
and leaves one moving position $i$ untouched. For any other lift $y$,
the [ratio calculation](LiftRatios.lean) tests whether $u$ also
inverts $y$ by applying this swap to the coordinates of $yx^{-1}$.
The swapped entries must be reciprocal. Since the product of the
three entries is one, this is equivalent to the untouched ratio
being one. Hence

$$
uyu^{-1}=y^{-1}\quad\Longleftrightarrow\quad w_i(x)=w_i(y).
$$

The position depends only on $x,u$. Every position occurs because
all three swaps arise from vertex reversers, and the projection of
$xu$ runs through all those reversers as $u$ varies. Thus a shared
position supplies one involution for all three lifts. Conversely,
an involution working for all three forces the same position for
both comparisons. Uniqueness of the position for distinct $x,y$
gives the stronger assertion about every inverter of that pair.

Let $D$ be the common diagonal two-torsion and $I(x,y)$ the set of
inverting involutions for a pair. The [pair decomposition](JoinIntersections.md)
gives

$$
J_x\cap J_y\cap J_z
= (D\cup I(x,y))\cap(D\cup I(x,z))
= D\cup (I(x,y)\cap I(x,z)).
$$

The last intersection of inverter sets is either empty or all of
$I(x,y)$. This gives the subgroup statement and the table of orders.

## Counting common neighbors

For a common neighbor $z$, let $i$ be the unique position where
$z$ agrees with $x$, and $j$ the one where $z$ agrees with $y$.
A simultaneous inverter exists precisely when $i=j$.

If $i=j$, the endpoints agree in that position. Keep its value
fixed and vary a second coordinate freely among the units. The
remaining coordinate is forced by the product condition. Excluding
the two distinct endpoint values from the second coordinate leaves
$t-2$ choices.

If $i\ne j$, the endpoints must differ at both $i$ and $j$.
Otherwise $z$ would agree with an endpoint twice. Conversely, take
any ordered pair of different positions where the endpoints differ.
Assign $w_i(z)=w_i(x)$ and $w_j(z)=w_j(y)$. These two entries
determine a unique triple distinct from both endpoints, and the
ordered pair can be recovered from it. Adjacent endpoints differ
in two positions, giving two ordered choices. Nonadjacent endpoints
differ in all three, giving six. This bijection works over arbitrary
fields, even though the total degree can then be infinite.

## Lean results

| Module | Main results |
| --- | --- |
| [TripleAxes](TripleAxes.lean) | `weight_unique`, `weight_cross`, `swap_axis`, `axis_ratio` |
| [TripleInverters](TripleInverters.lean) | `inverter_weight`, `weight_inverter`, `triple_inversion`, `triple_all_inverters` |
| [TripleOrders](TripleOrders.lean) | `triple_subgroup`, `triple_order`, `triple_two`, `triple_three` |
| [NeighborCrossings](NeighborCrossings.lean) | `cross_criterion`, `crossing_exists`, `crossing_bijective` |
| [NeighborLines](NeighborLines.lean) | `line_bijective`, `line_count` |
| [NeighborCounts](NeighborCounts.lean) | `adjacent_neighbors`, `nonadjacent_neighbors`, `common_partition` |
| [SmallJoinGraphs](SmallJoinGraphs.lean) | `singleton_lifts`, `complete_at_iff`, `four_lifts` |

## Independent enumeration

[pcc:unverified] The [Rust verifier](join_triples.rs) extends the
[pair tests](join_adjacency.rs) across all 30 vertex subgroups and
fields of order 2, 3, 4, 5, 7 and 9. It constructs the neighbor sets
from nondiagonal intersections of actual basis-image sets. For each
pair above one projection it intersects the neighbor sets and tests
every third join. It checks how many of the pair's nondiagonal
elements survive, compares that number to the coordinate criterion,
and checks the full intersection size once per unordered triple.

[pcc:unverified] Rust 1.78.0 and 1.100.1 agreed on 22,464 endpoint
pairs and 395,616 unordered triples (`triple_checks`) summed over
all field and subgroup cases. Of these triples, 14,088 had a
simultaneous inverter (`joint`) and 5,584 more were triangles with
only pairwise inverters (`pairwise_only`).

```text
Q=2 distinct=8 orbits=5 maps=143 lifts=32 separate=16 eligible=16 inverters=48 incidences=16 central=5 products=30 normalizers=8 commutators=180 twists=48 pairs=0 intermediate=16 flags=0 point_pairs=0 line_pairs=0 complements=0 autos=0 images=0 kernels=0 ambient=48 stable=30 classes=10 conjugates=16 checks=96 same_only=0 same_extra=0 different_only=0 different_extra=6 triple_checks=0 joint=0 pairwise_only=0
Q=3 distinct=128 orbits=20 maps=2288 lifts=128 separate=64 eligible=64 inverters=768 incidences=256 central=80 products=480 normalizers=32 commutators=11520 twists=3072 pairs=192 intermediate=512 flags=672 point_pairs=672 line_pairs=672 complements=96 autos=768 images=192 kernels=128 ambient=768 stable=120 classes=80 conjugates=512 checks=12288 same_only=0 same_extra=48 different_only=0 different_extra=96 triple_checks=32 joint=0 pairwise_only=32
Q=4 distinct=72 orbits=5 maps=11583 lifts=864 separate=432 eligible=144 inverters=432 incidences=144 central=45 products=270 normalizers=72 commutators=14580 twists=432 pairs=0 intermediate=144 flags=0 point_pairs=0 line_pairs=0 complements=0 autos=0 images=0 kernels=0 ambient=3888 stable=270 classes=10 conjugates=144 checks=7776 same_only=72 same_extra=216 different_only=324 different_extra=162 triple_checks=672 joint=72 pairwise_only=144
Q=5 distinct=512 orbits=20 maps=36608 lifts=512 separate=256 eligible=256 inverters=3072 incidences=1024 central=320 products=1920 normalizers=128 commutators=184320 twists=12288 pairs=768 intermediate=2048 flags=2688 point_pairs=2688 line_pairs=2688 complements=384 autos=3072 images=768 kernels=512 ambient=12288 stable=480 classes=80 conjugates=2048 checks=196608 same_only=384 same_extra=576 different_only=768 different_extra=768 triple_checks=4480 joint=384 pairwise_only=384
Q=7 distinct=1152 orbits=20 maps=185328 lifts=3456 separate=1728 eligible=576 inverters=6912 incidences=2304 central=720 products=4320 normalizers=288 commutators=933120 twists=27648 pairs=1728 intermediate=4608 flags=6048 point_pairs=6048 line_pairs=6048 complements=864 autos=6912 images=1728 kernels=1152 ambient=62208 stable=1080 classes=80 conjugates=4608 checks=995328 same_only=2880 same_extra=2160 different_only=5184 different_extra=2592 triple_checks=57120 joint=2880 pairwise_only=1440
Q=9 distinct=2048 orbits=20 maps=585728 lifts=2048 separate=1024 eligible=1024 inverters=12288 incidences=4096 central=1280 products=7680 normalizers=512 commutators=2949120 twists=49152 pairs=3072 intermediate=8192 flags=10752 point_pairs=10752 line_pairs=10752 complements=1536 autos=12288 images=3072 kernels=2048 ambient=196608 stable=1920 classes=80 conjugates=8192 checks=3145728 same_only=10752 same_extra=5376 different_only=18432 different_extra=6144 triple_checks=333312 joint=10752 pairwise_only=3584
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
sha256sum TripleAxes.lean TripleInverters.lean TripleOrders.lean NeighborCrossings.lean NeighborLines.lean NeighborCounts.lean SmallJoinGraphs.lean join_triples.rs LiftJoins.lean LiftAdjacency.lean JoinMeetCoset.lean
rustc -O --edition 2021 -D warnings join_triples.rs -o "$build/join_triples"
"$build/join_triples"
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
    TripleAxes TripleInverters TripleOrders NeighborCrossings NeighborLines NeighborCounts SmallJoinGraphs
do
  lake env lean -R "$study" -o "$build/$module.olean" "$study/$module.lean"
done
lake env leanchecker -v TripleAxes TripleInverters TripleOrders NeighborCrossings NeighborLines NeighborCounts SmallJoinGraphs
```

<details>
<summary>Source digests, axiom reports and kernel replay</summary>

```text
a747935158ee39c4d3e566d1b842e8ac1329c564a45662f33807d00e60010d47  TripleAxes.lean
8e47c0b6e659a91e95ce15b1f3f036448cf46f7bbc61ce55400d14ada14f4b03  TripleInverters.lean
74c6df10f935a3257cdf5a63012a2ef864d5f448140b3f858c5fbfb7017b9c6c  TripleOrders.lean
dc25fdb7c6f525db630fff1d3e1e2b6a993cf7fafda554636283be5ed1ad6e0c  NeighborCrossings.lean
37aec704ec508a19803afe1b3f7d8665ea9bf6514688639f1c5f29b356f07d6c  NeighborLines.lean
9f3fb2c5f79da2fa4ad942e70794e7bcfe6fb6449f0b66f42fef8e2b533c26dd  NeighborCounts.lean
b8b52d2555041a5ff4901dc6af1c65f74fea98868f355374164a8e1e50dc517f  SmallJoinGraphs.lean
02622cc6015576cf6ee45e72c41de0dfeeb8c608481843b9b4a970a9ae247f9d  join_triples.rs
e0419426c31739cc4133f1f270f84a52d88ae9d50b5aafdb84b2e4412f8b4787  LiftJoins.lean
61ba8d24028a6536354775cddd618d78456e5692f35646a02284fe03c5c620c8  LiftAdjacency.lean
6b6fe304536395f2090e10d3fd2b020edfb42201948f99d0d35d7c786540f83c  JoinMeetCoset.lean

'ChebyshevLocal.Effective.weight_match' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.weight_unique' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.weight_cross' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.swap_axis' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.axis_ratio' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.inverter_vertex_surjective' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.inverter_weight' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.weight_inverter' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.triple_inversion' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.triple_all_inverters' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.oriented_union' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.triple_union' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.triple_subgroup' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.triple_order' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.triple_two' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.triple_three' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.cross_criterion' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.crossing_exists' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.crossing_bijective' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.line_weight' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.line_bijective' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.remaining_card' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.line_count' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.adjacent_crossings' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.nonadjacent_crossings' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.nonadjacent_neighbors' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.common_partition' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.adjacent_neighbors' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.singleton_lifts' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.complete_at_iff' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.four_lifts' depends on axioms: [propext, Classical.choice, Quot.sound]
replaying SmallJoinGraphs
replaying NeighborCounts
replaying NeighborLines
replaying NeighborCrossings
replaying TripleOrders
replaying TripleInverters
replaying TripleAxes
```

</details>
