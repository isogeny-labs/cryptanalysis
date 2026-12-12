# The Fano plane of intermediate subgroups

Let $G$ be the [effective group](EffectiveGroup.md) over a field
$K$ with vertex subgroup $H\le S_4$. Fix an order-three lift $x$ of
a three-cycle and a nonabelian subgroup of order six through $x$.
Write $R=\langle x\rangle$ and $J$ for the join of the corresponding
[normalizer fiber](NormalizerJoins.md).

In characteristic different from two, the [closed interval](FiberInterval.md)
$[R,J]$ gives a Fano plane. The points are its seven subgroups of
order six. The lines are its seven subgroups of order twelve.
Incidence means inclusion. The join of two distinct points is
their unique common line. The intersection of two distinct lines
is their unique common point. Each point and line has degree three.

## Reading the incidence table

Label the four nonabelian points $A,B,C,D$ in any order. Name the
cyclic points $p,q,r$ by the lines through $A$ and $B,C,D$ respectively.
Write $E$ for the two-torsion of the normalizer center.

| Subgroup representing the line | Points on the line |
| --- | --- |
| $R\vee E$ | $p,q,r$ |
| $A\vee B$ | $A,B,p$ |
| $C\vee D$ | $C,D,p$ |
| $A\vee C$ | $A,C,q$ |
| $B\vee D$ | $B,D,q$ |
| $A\vee D$ | $A,D,r$ |
| $B\vee C$ | $B,C,r$ |

For example, the intersection of $A\vee B$ with $C\vee D$ is
cyclic, while the intersection of $A\vee B$ with $A\vee C$ is
the nonabelian group $A$. The four nonabelian points form a
quadrangle. No three of them lie on one line.

## Derivation in the subgroup lattice

**Intersections.** Each line has index two in $J$. The relative
index of an intersection is at most the product of the two relative
indices. Hence the intersection of two lines has index at most
four in $J$, ruling out $R$. For distinct lines the intersection
cannot itself be a line, since containment of subgroups of the same
finite order forces equality. The interval classification leaves
only a point. Every common point lies in this intersection and has
its order, proving uniqueness.

**Joins.** Two cyclic points lie in the abelian line $R\vee E$.
Two nonabelian points give one of the previously classified pair
joins. For a mixed pair, write the cyclic point as
$R\vee\langle c\rangle$ with $c\in E$ nonidentity. Adjoining it to
a nonabelian point $U$ gives $U\vee\langle c\rangle$, a pair join
by the central twist construction. Thus a common line always
exists. The join cannot be a point if the points are distinct.
It is a line and must equal any common line by equality of orders.

**Degrees.** The abelian line contains precisely the three cyclic
points. Every other line meets it in exactly one point, and the
pair incidence theorem gives exactly two nonabelian points on that
line. Fix a point $A$ and send each of the other six points $B$ to
$A\vee B$. Every line through $A$ has exactly two preimages, its
points other than $A$. This gives three lines through $A$.

**Complementary pairs.** For a pair of nonabelian points, its
direction is the intersection of their line with the abelian line.
Two distinct pairs sharing a nonabelian point already have that
point as their unique intersection, so their directions differ.
For disjoint pairs there is no common nonabelian point. Their
intersection is therefore cyclic and is the direction of both.
Among four nonabelian points each pair has a unique disjoint pair.

The statements include characteristic zero and specialize to
characteristic three. In characteristic two the interval is just
$R,J$, so there is one point and no line. This last statement uses
actual subgroup orders in the interval.

## Lean entry points

| Source | Statements |
| --- | --- |
| [FanoLayers](FanoLayers.lean) | `point_iff`, `line_iff` |
| [FanoMeets](FanoMeets.lean) | `line_meet_point`, `unique_meet_point`, `cyclic_point_iff` |
| [FanoJoins](FanoJoins.lean) | `point_join_line`, `unique_join_line`, `abelian_points` |
| [FanoLines](FanoLines.lean) | `unique_cyclic_on_pair`, `pair_points`, `line_degree` |
| [FanoPencils](FanoPencils.lean) | `line_from_count`, `point_degree` |
| [FanoDirections](FanoDirections.lean) | `shared_direction`, `unique_complement` |
| [FanoPlane](FanoPlane.lean) | `no_three_affine`, `fano_incidence`, `fano_three`, `fano_two` |

## Independent enumeration

[pcc:unverified] The [Rust verifier](fano_incidence.rs) builds
subgroups from basis images for all 30 vertex subgroups over
fields of sizes 2, 3, 4, 5, 7 and 9. Within each closed interval
it enumerates all unions of rotation cosets containing the identity
coset and retains the sets closed under multiplication. It uses
orders to select points and lines and subset tests for incidence.
It generates every point-pair join by closure, intersects every
line pair, checks both uniqueness assertions, and tests disjoint
pairs against cyclic intersections.

[pcc:unverified] Of 1,040 intervals, 960 give planes and 80 exhibit
the characteristic-two degeneration. The `flags`, `point_pairs`
and `line_pairs` columns each sum to 20,160. The `complements`
column counts 2,880 unordered pairs of nonabelian lines meeting in
a cyclic point. The older `incidences` column counts lift and
subgroup incidences during construction. Rust 1.78.0 and 1.100.1
returned identical output.

```text
Q=2 distinct=8 orbits=5 maps=143 lifts=32 separate=16 eligible=16 inverters=48 incidences=16 central=5 products=30 normalizers=8 commutators=180 twists=48 pairs=0 intermediate=16 flags=0 point_pairs=0 line_pairs=0 complements=0
Q=3 distinct=128 orbits=20 maps=2288 lifts=128 separate=64 eligible=64 inverters=768 incidences=256 central=80 products=480 normalizers=32 commutators=11520 twists=3072 pairs=192 intermediate=512 flags=672 point_pairs=672 line_pairs=672 complements=96
Q=4 distinct=72 orbits=5 maps=11583 lifts=864 separate=432 eligible=144 inverters=432 incidences=144 central=45 products=270 normalizers=72 commutators=14580 twists=432 pairs=0 intermediate=144 flags=0 point_pairs=0 line_pairs=0 complements=0
Q=5 distinct=512 orbits=20 maps=36608 lifts=512 separate=256 eligible=256 inverters=3072 incidences=1024 central=320 products=1920 normalizers=128 commutators=184320 twists=12288 pairs=768 intermediate=2048 flags=2688 point_pairs=2688 line_pairs=2688 complements=384
Q=7 distinct=1152 orbits=20 maps=185328 lifts=3456 separate=1728 eligible=576 inverters=6912 incidences=2304 central=720 products=4320 normalizers=288 commutators=933120 twists=27648 pairs=1728 intermediate=4608 flags=6048 point_pairs=6048 line_pairs=6048 complements=864
Q=9 distinct=2048 orbits=20 maps=585728 lifts=2048 separate=1024 eligible=1024 inverters=12288 incidences=4096 central=1280 products=7680 normalizers=512 commutators=2949120 twists=49152 pairs=3072 intermediate=8192 flags=10752 point_pairs=10752 line_pairs=10752 complements=1536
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
sha256sum FanoLayers.lean FanoMeets.lean FanoJoins.lean FanoLines.lean FanoPencils.lean FanoDirections.lean FanoPlane.lean fano_incidence.rs FiberInterval.lean IntervalPairs.lean IntervalTwelve.lean
rustc -O --edition 2021 -D warnings fano_incidence.rs -o "$build/fano_incidence"
"$build/fano_incidence"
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
    FanoLayers FanoMeets FanoJoins FanoLines FanoPencils FanoDirections FanoPlane
do
  lake env lean -R "$study" -o "$build/$module.olean" "$study/$module.lean"
done
lake env leanchecker -v FanoLayers FanoMeets FanoJoins FanoLines FanoPencils FanoDirections FanoPlane
```

<details>
<summary>Source digests, axiom reports and kernel replay</summary>

```text
50efdaa424b9fae64b162173b286a02b3e2698ec2249aa8a822cbf6562ef2c7a  FanoLayers.lean
45d8fa6ff352b9973f82ab8f795a8e0559262e01c3faa4819e5c3c4369bcb30f  FanoMeets.lean
ffb6cd6fda43173753328d165aa1edf1a72b31498e3d10a3cb34435bae07f512  FanoJoins.lean
67d2d5461a817f00c5b1b6d36600b31cd4e5b234780047a8bed0db404ca4a483  FanoLines.lean
721277e0580ddadce044e8873cc6e1d440d714e75b3915fde3830abad273f0da  FanoPencils.lean
e2cdab3b66b88d00d6292a1def6658780d5f3e75d512e15778da7c63413d18d5  FanoDirections.lean
e73dc978a35dce03ef18521a3294ce602172b102d11b8c7921777bdd1ddc8184  FanoPlane.lean
334fc013d35c8b2de1d420749f8211984dfae6d91526daa422fe188025f28e7d  fano_incidence.rs
641ec329f40139018a17313728e8d0f883f9ea42cc33174b53bc31fc0ad1c906  FiberInterval.lean
dd23db15972207f069cff1aa6756c2a04a92352a57067ed8a7cd107f6a32c065  IntervalPairs.lean
a3390cbb79cfbffe84e67f8371ee3dce44dd064881253df4770d9397e1c4f6eb  IntervalTwelve.lean

'ChebyshevLocal.Effective.point_iff' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.line_iff' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.point_eq_of_le' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.line_eq_of_le' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.abelian_line_mem' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.abelian_line_comm' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.pair_line_mem' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.pair_ne_abelian' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.line_relative_index' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.line_meet_point' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.unique_meet_point' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.fiber_not_flat' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.cyclic_point_iff' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.mixed_line' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.common_line' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.point_join_line' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.unique_join_line' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.abelian_points' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.direction_mem' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.direction_cyclic' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.unique_cyclic_on_pair' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.direction_ne_fiber' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.pair_points' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.line_degree' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.lineFrom' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.line_from_eq' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.line_from_count' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.point_degree' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.shared_direction' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.unique_complement' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.FanoIncidence' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.no_three_affine' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.fano_incidence' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.fano_three' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.fano_two' depends on axioms: [propext, Classical.choice, Quot.sound]
replaying FanoPlane
replaying FanoDirections
replaying FanoPencils
replaying FanoLines
replaying FanoJoins
replaying FanoMeets
replaying FanoLayers
```

</details>
