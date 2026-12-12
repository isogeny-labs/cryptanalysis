# Counting maximal and maximum cliques of joins

Fix a reversible three-cycle $h$ in $H\le S_4$ and a field $K$ of
order $Q$. Consider one graph of whole joins above the projected
rotation group $\langle h\rangle$. Use the [oriented triples](JoinAdjacency.md)
$(a,b,c)$ with $abc=1$, and set

$$
t=Q-1,\qquad g=\#\{r\in K^\times:r^2=1\}.
$$

Here $g=1$ in characteristic two and $g=2$ otherwise.
A maximal clique cannot be enlarged. A maximum clique has the
largest possible size. By the [classification](MaximalCliques.md),
for $Q\ge 4$ there are three disjoint types of maximal cliques.

| Type | Number in this graph |
| --- | ---: |
| Full coordinate lines | $3t$ |
| Nonaligned triangles with no extension | $t^2(t-g)$ |
| Exceptional sign translates | $E=0$ in characteristic two, $E=t^2/4$ otherwise |

Thus the number of maximal cliques is $3t+t^2(t-g)+E$ for $Q\ge 4$.
The table gives the totals including the smaller fields.

| Field order | Maximal cliques | Maximum cliques |
| --- | ---: | ---: |
| $2$ | $1$ | $1$ |
| $3$ | $1$ | $1$ |
| $4$ | $27$ | $27$ |
| $5$ | $48$ | $16$ |
| $Q>5$ | $3t+t^2(t-g)+E$ | $3t$ |

## Counting each unordered triangle once

In a nonaligned triangle, label the edges by the positions in
which their endpoints agree. These positions are distinct. Order
the vertices $x,y,z$ so that $xy$ matches at position zero, $xz$
at one and $yz$ at two. This ordering exists by permuting the
vertices. Each vertex is determined by the two edge labels incident
to it, so the ordering is unique.

Write $x=(a,b,c)$ and take $r$ to be the ratio of the second
entries of $y$ and $x$. By the product constraint the triples are

$$
x=(a,b,c),\qquad y=(a,rb,c/r),\qquad z=(ra,b,c/r).
$$

[pcc:unverified] The unmatched ratios on $xy$ are $r$ and $r^{-1}$. They agree
exactly when $r^2=1$. For distinct vertices this is exactly the
[exceptional extension condition](JoinExtensions.md). Conversely,
given any $x$ and a unit $r$ with $r^2\ne1$, the displayed formulas
produce a nonaligned triangle in the specified order. It has no
extension. Lean verifies the bijection with unordered vertex sets
in `labeled_bijective`. There are $t^2$ choices for $x$ and $t-g$
for $r$. The unique ordering accounts for the multiplicity.

## Lines, signs and disjointness

A line is specified by a position and a unit. Lines in the same
position are equal only when the units agree. For two different
positions, prescribe the value on the first line and choose a value
different from the second line's defining value. Two coordinates
determine a vertex, so this distinguishes the lines whenever the
unit group has at least two elements.

Outside characteristic two, send each vertex $x$ to its sign
translate $B_x$. This consists of all triples obtained by changing
the signs of an even number of its entries. The equality
$B_x=B_y$ holds exactly when $x\in B_y$. Thus the preimage of any
sign translate is its own four-element vertex set. Summing these
preimage sizes gives $4E=t^2$. The proof uses the sizes of the
actual preimages. In characteristic two the signs coincide and
there are no exceptional cliques.

A nonaligned triangle cannot be a line because it has no common
position. An exceptional clique contains such a triangle and hence
also cannot be a line. The triangle and exceptional types have
different sizes. This justifies adding the counts even when the
size of a line coincides with one of the other sizes.

## Ties and small fields

[pcc:unverified] At $Q=2,3$ the graph is complete, so its entire
vertex set is its only maximal clique. At $Q=4$ the 9 lines and
18 nonextendible triangles all have size 3. At $Q=5$ the 12 lines
and 4 exceptional cliques have size 4, while the remaining 32
maximal cliques are triangles. Above five only lines attain the
largest size.

## Lean results

| Module | Main results |
| --- | --- |
| [FrameOrdering](FrameOrdering.lean) | `canonical_frame`, `frame_first`, `frame_unique` |
| [TriangleLabels](TriangleLabels.lean) | `rigid_frame_iff`, `frame_at_ratio`, `frame_ratio_unique` |
| [RigidCounts](RigidCounts.lean) | `labeled_bijective`, `nonsign_card`, `rigid_count` |
| [SignBlockCounts](SignBlockCounts.lean) | `sign_block_eq`, `sign_fiber_card`, `sign_multiplicity`, `exceptional_count` |
| [CoordinateLineCounts](CoordinateLineCounts.lean) | `entry_bijective`, `line_count_distinct`, `disjoint_clique_types` |
| [CliqueTotals](CliqueTotals.lean) | `maximal_total`, `small_clique_counts`, `maximum_total_large` |
| [CliqueTies](CliqueTies.lean) | `clique_counts_four`, `clique_counts_five`, `maximum_total` |

## Independent enumeration

[pcc:unverified] The [Rust verifier](clique_counts.rs) extends the
[maximal-clique search](maximal_joins.rs) on basis-image neighbor
sets. It runs over all 30 vertex subgroups for each of the fields
of orders 2, 3, 4, 5, 7 and 9. It checks the counts separately for
each projected rotation group before summing. Starting with the
observed nonextendible triangles it recovers the unique ordered
labels and checks that the resulting parameter set contains each
allowed vertex and ratio pair exactly once. Every vertex of each
exceptional clique must regenerate that clique, and these cliques
must partition all vertices in odd characteristic.

[pcc:unverified] Rust 1.78.0 and 1.100.1 agreed on 48 graphs, with
8 projected graphs per field across the vertex subgroups. They
contained 5,376 maximal cliques, of which 696 were maximum. The
`sign_cliques` column includes the entire four-vertex graph for
each projection at $Q=3$. The `singletons` column records the
whole graph at $Q=2$.

```text
Q=2 distinct=8 orbits=5 maps=143 lifts=32 separate=16 eligible=16 inverters=48 incidences=16 central=5 products=30 normalizers=8 commutators=180 twists=48 pairs=0 intermediate=16 flags=0 point_pairs=0 line_pairs=0 complements=0 autos=0 images=0 kernels=0 ambient=48 stable=30 classes=10 conjugates=16 checks=96 same_only=0 same_extra=0 different_only=0 different_extra=6 triple_checks=0 joint=0 pairwise_only=0 line_extensions=0 exceptional=0 projections=8 singletons=8 lines=0 sign_cliques=0 max_triangles=0 largest=8
Q=3 distinct=128 orbits=20 maps=2288 lifts=128 separate=64 eligible=64 inverters=768 incidences=256 central=80 products=480 normalizers=32 commutators=11520 twists=3072 pairs=192 intermediate=512 flags=672 point_pairs=672 line_pairs=672 complements=96 autos=768 images=192 kernels=128 ambient=768 stable=120 classes=80 conjugates=512 checks=12288 same_only=0 same_extra=48 different_only=0 different_extra=96 triple_checks=32 joint=0 pairwise_only=32 line_extensions=0 exceptional=32 projections=8 singletons=0 lines=0 sign_cliques=8 max_triangles=0 largest=8
Q=4 distinct=72 orbits=5 maps=11583 lifts=864 separate=432 eligible=144 inverters=432 incidences=144 central=45 products=270 normalizers=72 commutators=14580 twists=432 pairs=0 intermediate=144 flags=0 point_pairs=0 line_pairs=0 complements=0 autos=0 images=0 kernels=0 ambient=3888 stable=270 classes=10 conjugates=144 checks=7776 same_only=72 same_extra=216 different_only=324 different_extra=162 triple_checks=672 joint=72 pairwise_only=144 line_extensions=0 exceptional=0 projections=8 singletons=0 lines=72 sign_cliques=0 max_triangles=144 largest=216
Q=5 distinct=512 orbits=20 maps=36608 lifts=512 separate=256 eligible=256 inverters=3072 incidences=1024 central=320 products=1920 normalizers=128 commutators=184320 twists=12288 pairs=768 intermediate=2048 flags=2688 point_pairs=2688 line_pairs=2688 complements=384 autos=3072 images=768 kernels=512 ambient=12288 stable=480 classes=80 conjugates=2048 checks=196608 same_only=384 same_extra=576 different_only=768 different_extra=768 triple_checks=4480 joint=384 pairwise_only=384 line_extensions=384 exceptional=128 projections=8 singletons=0 lines=96 sign_cliques=32 max_triangles=256 largest=128
Q=7 distinct=1152 orbits=20 maps=185328 lifts=3456 separate=1728 eligible=576 inverters=6912 incidences=2304 central=720 products=4320 normalizers=288 commutators=933120 twists=27648 pairs=1728 intermediate=4608 flags=6048 point_pairs=6048 line_pairs=6048 complements=864 autos=6912 images=1728 kernels=1152 ambient=62208 stable=1080 classes=80 conjugates=4608 checks=995328 same_only=2880 same_extra=2160 different_only=5184 different_extra=2592 triple_checks=57120 joint=2880 pairwise_only=1440 line_extensions=8640 exceptional=288 projections=8 singletons=0 lines=144 sign_cliques=72 max_triangles=1152 largest=144
Q=9 distinct=2048 orbits=20 maps=585728 lifts=2048 separate=1024 eligible=1024 inverters=12288 incidences=4096 central=1280 products=7680 normalizers=512 commutators=2949120 twists=49152 pairs=3072 intermediate=8192 flags=10752 point_pairs=10752 line_pairs=10752 complements=1536 autos=12288 images=3072 kernels=2048 ambient=196608 stable=1920 classes=80 conjugates=8192 checks=3145728 same_only=10752 same_extra=5376 different_only=18432 different_extra=6144 triple_checks=333312 joint=10752 pairwise_only=3584 line_extensions=53760 exceptional=512 projections=8 singletons=0 lines=192 sign_cliques=128 max_triangles=3072 largest=192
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
sha256sum FrameOrdering.lean TriangleLabels.lean RigidCounts.lean SignBlockCounts.lean CoordinateLineCounts.lean CliqueTotals.lean CliqueTies.lean clique_counts.rs MaximumJoins.lean SignCliques.lean TriangleCriterion.lean
rustc -O --edition 2021 -D warnings clique_counts.rs -o "$build/clique_counts"
"$build/clique_counts"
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
    FrameOrdering TriangleLabels RigidCounts SignBlockCounts CoordinateLineCounts CliqueTotals CliqueTies
do
  lake env lean -R "$study" -o "$build/$module.olean" "$study/$module.lean"
done
lake env leanchecker -v FrameOrdering TriangleLabels RigidCounts SignBlockCounts CoordinateLineCounts CliqueTotals CliqueTies
```

<details>
<summary>Source digests, axiom reports and kernel replay</summary>

```text
b2eacfb0223be825027ab4ceb668a4584a5940af1e76c3a556d35370cc074003  FrameOrdering.lean
c2bcab090a3126b54bca3ba0a961c9674ff9db0fe2268bf1f17e378dba9ae20c  TriangleLabels.lean
741ed716caf87e2543e637d27dcf622c90633544acbbfa0ab442a266dcc25dca  RigidCounts.lean
6c46eec2c45eb7a4493590a1eae2895bdc62b2c0f90aaf7e7de1ec1be85b87c9  SignBlockCounts.lean
e987706724c8e4f7995aa88e7482295634bc277cd05b13982ab49fa99a00edf4  CoordinateLineCounts.lean
a32881f75ee562710b47f284d6ccfdc3452d20e131ea409c08e7fba465cf24d9  CliqueTotals.lean
f1755b5efc671dc758a73bfbdc6dac7827873f26fec98b39eedbe0e4a3d97d3d  CliqueTies.lean
4f008b17758db5cd717942e1716ffe9c3c84e96e4787f3d513f4f1666aebdd41  clique_counts.rs
5df64c688527b735994c0dcd221fa07d8c349906779cc2424b0b36a7d752a08d  MaximumJoins.lean
0502d7cee80624406daa9495189997ec67f6c83348c2ab8d3e421b3bb55f1751  SignCliques.lean
ff9e3cbdb4d463521eeb4d715e1866b6a9dfb45d9634ea59155d4be8cd6e63b7  TriangleCriterion.lean

'ChebyshevLocal.Effective.frame_swap_xy' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.frame_swap_yz' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.frame_nonaligned' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.canonical_frame' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.frame_omits' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.frame_first' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.frame_unique' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.frame_sign_square' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.rigid_frame_iff' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.frame_at_ratio' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.frame_ratio_unique' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.labels_triangle_exists' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.labels_triangle_unique' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.labels_unique' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.labeled_bijective' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.nonsign_card' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.rigid_count' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.sign_block_eq' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.sign_fiber' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.sign_fiber_card' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.sign_multiplicity' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.exceptional_count' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.entry_bijective' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.line_count_distinct' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.rigid_not_line' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.exceptional_not_rigid' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.disjoint_clique_types' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.split_types' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.maximal_total' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.small_clique_counts' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.maximum_total_large' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.clique_counts_four' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.clique_counts_five' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.maximum_total' depends on axioms: [propext, Classical.choice, Quot.sound]
replaying CliqueTies
replaying CliqueTotals
replaying CoordinateLineCounts
replaying SignBlockCounts
replaying RigidCounts
replaying TriangleLabels
replaying FrameOrdering
```

</details>
