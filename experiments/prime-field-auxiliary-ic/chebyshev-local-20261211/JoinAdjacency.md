# When two joins above one rotation share a reflection

Fix a field $K$ and a reversible vertex three-cycle $h$ in
$H\le S_4$. Reversible means $h$ is conjugate in $H$ to its inverse.
Consider all [whole joins](NormalizerJoins.md) in the
[effective group](EffectiveGroup.md) whose rotation subgroups
project onto $\langle h\rangle$. Call two distinct joins adjacent
if an involution inverts both rotations.

**Criterion.** Each join corresponds to one triple
$(a,b,c)\in(K^\times)^3$ with $abc=1$. Two distinct joins are
adjacent precisely when their triples agree in one position.
For a finite field of order $Q$, put $t=Q-1$. There are $t^2$
joins and the following counts hold for every fixed join.

| Other join | Count | Intersection order in characteristic two | In every other characteristic |
| --- | ---: | ---: | ---: |
| Adjacent | $3(t-1)$ | 2 | 8 |
| Nonadjacent | $(t-1)(t-2)$ | 1 | 4 |

[pcc:unverified] For example, over the field with 3 elements the
4 joins are pairwise adjacent. Over the field with 9 elements each
of the 64 joins has 21 neighbors and 42 nonneighbors. In both cases
adjacent joins intersect in order 8. The order for nonadjacent
joins in characteristic three is 4.

## Orientation and coordinates

Choose the generator $x$ of each rotation group projecting to $h$.
The other generator projects to $h^{-1}\ne h$. Replacing a generator
by its inverse leaves the containing subgroups of order six and
their whole join unchanged. Conversely [squares recover the rotation
subgroup](IntervalConjugacy.md), so different oriented lifts give
different joins. Thus we count precisely the lifts of order three
over $h$ lying in a nonabelian subgroup of order six.

Use the same permutation for every lift to move the stationary
vertex to zero and $h$ to the standard three-cycle. In the new
diagonal coordinates $(r,a,b,c)$ the cube equation says
$r^3=abc=1$. The [eligibility condition](SixCounts.lean) for our
reversible $h$ is $r=1$. For any units $a,b$, undoing the relabeling
on $(1,a,b,(ab)^{-1})$ and using projection $h$ constructs the
unique corresponding lift.

## From joint inversion to a swap

Suppose $z$ is an involution inverting $x$. For another lift $y$,
write $d=yx^{-1}$. Then

$$
zyz^{-1}=y^{-1}\quad\Longleftrightarrow\quad
(xz)d(xz)^{-1}=d^{-1}.
$$

Indeed the left side of the second equality simplifies to
$x(zyz^{-1})$, while $d^{-1}=xy^{-1}$. The element $d$ is diagonal
because the projections of $x,y$ agree. Conjugation on the diagonals
depends only on the vertex permutation. The projection of $xz$
reverses $h$. Conversely for any vertex reverser $w$ in $H$,
$h^{-1}w$ also reverses $h$. The [lifted reverser](StrongCycles.lean)
for $x$ above $h^{-1}w$ gives an involution $z$ with $xz$ above $w$.

In standard coordinates the vertex reversers are exactly the three
swaps of moving vertices. Each fixes zero. Relabeling is injective
and the reverser set in $H$ has cardinality three, so all swaps
occur even for proper reversible subgroups.

The last three diagonal coordinates of $d$ are the coordinatewise
ratios of the two triples. Their product is one. A swap inverts this
ratio triple exactly when the two exchanged entries are reciprocal
and the untouched entry is one. Indeed reciprocity of the exchanged
entries already forces the untouched entry to be one by the product
condition. This rules out an extra negative sign in odd characteristic.
Thus a shared coordinate is necessary and sufficient. Two matches
would force the third and give identical lifts.

## Counting the neighbors

In the two free coordinates, the neighbors of $(a,b)$ are exactly

$$
(a,v)\quad(v\ne b),\qquad
(u,b)\quad(u\ne a),\qquad
(u,u^{-1}ab)\quad(u\ne a),
$$

where $u,v$ are units. These three disjoint sets each have size
$t-1$. Removing the chosen vertex and its neighbors leaves
$t^2-1-3(t-1)=(t-1)(t-2)$ nonneighbors. The Lean calculation uses
natural subtraction and handles the singleton case $t=1$ separately.
The [intersection theorem](JoinIntersections.md) gives the orders
in the table because a common inverter contributes one extra coset
of the shared diagonal subgroup.

## Lean results

| Module | Main results |
| --- | --- |
| [LiftPairs](LiftPairs.lean) | `lift_tuple`, `lift_pair_injective`, `lift_pair_surjective`, `liftChart` |
| [LiftRatios](LiftRatios.lean) | `reverse_ratio`, `diagonal_ratio`, `joint_ratio_iff` |
| [LiftSwaps](LiftSwaps.lean) | `reverse_swap_all`, `ratio_move_iff`, `joint_swap_iff` |
| [LiftAdjacency](LiftAdjacency.lean) | `swap_inverse_iff`, `lift_adjacency`, `unique_match` |
| [LiftNeighbors](LiftNeighbors.lean) | `neighbor_bijective`, `neighborChart` |
| [LiftDegrees](LiftDegrees.lean) | `lift_count`, `lift_degree`, `lift_partition`, `lift_nonneighbors` |
| [LiftJoins](LiftJoins.lean) | `oriented_injective`, `orient_join`, `oriented_intersection`, `oriented_two`, `oriented_three` |

## Independent enumeration

[pcc:unverified] The [Rust verifier](join_adjacency.rs) extends
[the intersection verifier](join_intersections.rs). It constructs
actual joins by closure on basis images and intersects the sets.
It independently scans for inverting involutions. For each pair
with equal projected rotations, it checks both orientations.
It normalizes the vertex weights at the fixed vertex, checks the
product and uniqueness of the coordinates, and compares the number
of matching positions to the presence of a nondiagonal element
in the intersection. It checks the chart size, total degree,
nonneighbor count and each of the three separate neighbor counts.

[pcc:unverified] Across all 30 vertex subgroups and fields of orders
2, 3, 4, 5, 7 and 9, Rust 1.78.0 and 1.100.1 agreed on 2,080
oriented lifts for 1,040 joins. Of the 22,464 unordered pairs
with equal projections, 8,376 were adjacent (`same_extra`) and
14,088 were nonadjacent (`same_only`). The `different` columns
retain the earlier intersection checks for unequal projections.

```text
Q=2 distinct=8 orbits=5 maps=143 lifts=32 separate=16 eligible=16 inverters=48 incidences=16 central=5 products=30 normalizers=8 commutators=180 twists=48 pairs=0 intermediate=16 flags=0 point_pairs=0 line_pairs=0 complements=0 autos=0 images=0 kernels=0 ambient=48 stable=30 classes=10 conjugates=16 checks=96 same_only=0 same_extra=0 different_only=0 different_extra=6
Q=3 distinct=128 orbits=20 maps=2288 lifts=128 separate=64 eligible=64 inverters=768 incidences=256 central=80 products=480 normalizers=32 commutators=11520 twists=3072 pairs=192 intermediate=512 flags=672 point_pairs=672 line_pairs=672 complements=96 autos=768 images=192 kernels=128 ambient=768 stable=120 classes=80 conjugates=512 checks=12288 same_only=0 same_extra=48 different_only=0 different_extra=96
Q=4 distinct=72 orbits=5 maps=11583 lifts=864 separate=432 eligible=144 inverters=432 incidences=144 central=45 products=270 normalizers=72 commutators=14580 twists=432 pairs=0 intermediate=144 flags=0 point_pairs=0 line_pairs=0 complements=0 autos=0 images=0 kernels=0 ambient=3888 stable=270 classes=10 conjugates=144 checks=7776 same_only=72 same_extra=216 different_only=324 different_extra=162
Q=5 distinct=512 orbits=20 maps=36608 lifts=512 separate=256 eligible=256 inverters=3072 incidences=1024 central=320 products=1920 normalizers=128 commutators=184320 twists=12288 pairs=768 intermediate=2048 flags=2688 point_pairs=2688 line_pairs=2688 complements=384 autos=3072 images=768 kernels=512 ambient=12288 stable=480 classes=80 conjugates=2048 checks=196608 same_only=384 same_extra=576 different_only=768 different_extra=768
Q=7 distinct=1152 orbits=20 maps=185328 lifts=3456 separate=1728 eligible=576 inverters=6912 incidences=2304 central=720 products=4320 normalizers=288 commutators=933120 twists=27648 pairs=1728 intermediate=4608 flags=6048 point_pairs=6048 line_pairs=6048 complements=864 autos=6912 images=1728 kernels=1152 ambient=62208 stable=1080 classes=80 conjugates=4608 checks=995328 same_only=2880 same_extra=2160 different_only=5184 different_extra=2592
Q=9 distinct=2048 orbits=20 maps=585728 lifts=2048 separate=1024 eligible=1024 inverters=12288 incidences=4096 central=1280 products=7680 normalizers=512 commutators=2949120 twists=49152 pairs=3072 intermediate=8192 flags=10752 point_pairs=10752 line_pairs=10752 complements=1536 autos=12288 images=3072 kernels=2048 ambient=196608 stable=1920 classes=80 conjugates=8192 checks=3145728 same_only=10752 same_extra=5376 different_only=18432 different_extra=6144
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
sha256sum LiftPairs.lean LiftRatios.lean LiftSwaps.lean LiftAdjacency.lean LiftNeighbors.lean LiftDegrees.lean LiftJoins.lean join_adjacency.rs JoinMeetOrders.lean CubeNormalForms.lean StrongCycles.lean
rustc -O --edition 2021 -D warnings join_adjacency.rs -o "$build/join_adjacency"
"$build/join_adjacency"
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
    LiftPairs LiftRatios LiftSwaps LiftAdjacency LiftNeighbors LiftDegrees LiftJoins
do
  lake env lean -R "$study" -o "$build/$module.olean" "$study/$module.lean"
done
lake env leanchecker -v LiftPairs LiftRatios LiftSwaps LiftAdjacency LiftNeighbors LiftDegrees LiftJoins
```

<details>
<summary>Source digests, axiom reports and kernel replay</summary>

```text
3dedfba618d17cc23ffad63a61ec01676b230ae86b96b0593f1ec47c2c88acdf  LiftPairs.lean
6316d6744b8d490f3dbfe6b09ba9ab55d0942785cfa05e464f9d6e2ca77196a3  LiftRatios.lean
acc85b929eb9f3267b121dd61e879eeda207443dd382d8ef0aed13bb674cea85  LiftSwaps.lean
61ba8d24028a6536354775cddd618d78456e5692f35646a02284fe03c5c620c8  LiftAdjacency.lean
2b6748bfbaf26472ff9e0747e99f599df7cd6bf9f2f33c2d23e7c7e3b9bfbdfe  LiftNeighbors.lean
b13c793966f22c68a340bb46cd5ecbbc5c5e42b1fbd3b7170c1d93f8927cf4f9  LiftDegrees.lean
e0419426c31739cc4133f1f270f84a52d88ae9d50b5aafdb84b2e4412f8b4787  LiftJoins.lean
9e73414a7476043b5630150b97b6091fca25cd4b2cb2094f724bab18b7ebd9cf  join_adjacency.rs
b82e84c7659180df5d1bff5c081c73c65ae0af4745c38d19c94decbc6ce2412b  JoinMeetOrders.lean
be6b14a18b4d482ac82097438deec3464f6a4f18c17b9e46291a4385d4819948  CubeNormalForms.lean
9bfdcc89bb8e44df4d7f468755f0b0af0130ff562621f434f7199c2335383afe  StrongCycles.lean

'ChebyshevLocal.Effective.lift_tuple' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.lift_pair_injective' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.lift_pair_surjective' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.reverse_ratio' depends on axioms: [propext]
'ChebyshevLocal.Effective.rotate_reverse' depends on axioms: [propext]
'ChebyshevLocal.Effective.diagonal_ratio' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.both_reverse_iff' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.joint_ratio_iff' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.reverse_swap' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.reverse_swap_all' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.ratio_move_iff' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.joint_swap_iff' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.swap_action' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.swap_inverse_iff' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.triple_ratio' depends on axioms: [propext, Quot.sound]
'ChebyshevLocal.Effective.lift_adjacency' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.unique_match' depends on axioms: [propext, Quot.sound]
'ChebyshevLocal.Effective.neighbor_bijective' depends on axioms: [propext, Quot.sound]
'ChebyshevLocal.Effective.excluded_card' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.lift_count' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.lift_degree' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.lift_partition' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.lift_nonneighbors' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.oriented_join_eq' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.oriented_rotation_ne' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.oriented_squares' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.oriented_injective' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.orient_join' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.oriented_intersection' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.oriented_three' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.oriented_two' depends on axioms: [propext, Classical.choice, Quot.sound]
replaying LiftJoins
replaying LiftDegrees
replaying LiftNeighbors
replaying LiftAdjacency
replaying LiftSwaps
replaying LiftRatios
replaying LiftPairs
```

</details>
