# Intersections of whole normalizer-fiber joins

Work in the [effective group](EffectiveGroup.md) $G$ over a field $K$
with $H\le S_4$. Let $x,y$ be order-three lifts of vertex three-cycles
$h,k$ in $H$. Choose nonabelian subgroups $S,T$ of order six containing
$x,y$ respectively. Write $R_x=\langle x\rangle$, $P_x=\langle h\rangle$
and similarly for $y$. Assume $R_x\ne R_y$. The projected subgroups
$P_x,P_y$ may coincide.

Let $J_x,J_y$ be the [whole joins](NormalizerJoins.md) of the respective
normalizer fibers. Write $E_h$ for the diagonals fixed by $h$ whose
square is the identity. This is the central two-torsion of the
normalizer of $S$. Define $E_k$ using $T$ in the same way. Set

$$
M=J_x\cap J_y,\qquad D=E_h\cap E_k,\qquad
I=\{z\in G:z^2=1,\ zxz^{-1}=x^{-1},\ zyz^{-1}=y^{-1}\}.
$$

The group $M$ is elementary abelian of exponent dividing two. Its
diagonal subgroup is $D$. If $I$ is empty then $M=D$. Otherwise
$M=D\sqcup zD$ for any $z\in I$, with $I=zD$.

| Characteristic | Projections | $\lvert D\rvert$ | $\lvert M\rvert$ if $I$ empty | $\lvert M\rvert$ if $I$ nonempty |
| --- | --- | ---: | ---: | ---: |
| Two | Either | 1 | 1 | 2 |
| Any other | Equal | 4 | 4 | 8 |
| Any other | Distinct | 2 | 2 | 4 |

[pcc:unverified] In particular, characteristic three gives orders
$4,8$ for equal projections and $2,4$ for distinct ones, with the
larger value exactly when the two lifts have a common inverting
involution. These are conditional orders. A given field and vertex
group need not realize every case.

## Why there is at most one additional coset

By the [square calculation](IntervalConjugacy.md), each $a\in M$
satisfies $a^2\in R_x\cap R_y$. Distinct groups of prime order
three intersect trivially, so $a=a^{-1}$. Applying this to products
as well gives $ab=(ab)^{-1}=ba$.

In the internal product $J_x=S\times E_h$, write $a=sc$.
Its conjugation on $x$ either fixes or inverts $x$. In the first
case $s$ commutes with $x$ inside $S$, so $s$ is a rotation.
Now $s^2=1$ forces $s=1$, giving $a\in E_h$. In the second case
the projection of $a$ cannot be trivial since $h\ne h^{-1}$.
Applying the same reasoning to $y$ shows that the projection kernel
in $M$ is exactly $D$ and every other element belongs to $I$.
Conversely each $z\in I$ generates with $x$ a nonabelian subgroup
of order six through $x$, hence lies in $J_x$. Likewise $z\in J_y$.

Fix $z\in I$. For any $b\in I$, the product $z^{-1}b\in M$ commutes
with both $x$ and $y$, hence belongs to $D$. Conversely $zD$ stays in
$M$ and projects to the same nonidentity element as $z$. Thus
$I=zD$.

## Counting the shared diagonals

If $P_x=P_y$, the generators are equal or inverse and have identical
fixed diagonals. The usual fixed coordinates are $(r,a,a,a)$ with
$r,a\in K^\times$. Both parameters may independently take any value
whose square is one.

For distinct projections, relabel the vertices so $h$ fixes vertex
zero and cyclically permutes the other three. This transports both
fixed spaces by the same isomorphism. The relabeled $k$ moves zero
because the only three-cycles fixing zero generate the same subgroup.
In the coordinates above the normalized vertex weights are
$(1,a,a,a)$. After applying $k$ we divide every permuted weight by
the weight arriving at zero, which is $a$. At least one of vertices
one and two also receives $a$, so its normalized weight becomes one.
Fixedness forces $a=1$. Conversely every scalar tuple $(r,1,1,1)$
is fixed by all relabelings. Only the sign of $r$ remains. In
characteristic two the two signs coincide.

## Lean results

| Module | Main results |
| --- | --- |
| [JoinMeetSquares](JoinMeetSquares.lean) | `join_meet_square`, `join_meet_elementary` |
| [JoinMeetInverters](JoinMeetInverters.lean) | `join_meet_diagonal`, `joint_inverter_iff` |
| [JoinMeetCoset](JoinMeetCoset.lean) | `join_meet_union`, `joint_coset`, `join_meet_factor` |
| [SharedDiagonals](SharedDiagonals.lean) | `fixed_same_projection`, `shared_fixed_scalar` |
| [JoinMeetSigns](JoinMeetSigns.lean) | `common_scalar_bijective`, `diag_meet_order` |
| [JoinMeetOrders](JoinMeetOrders.lean) | `join_meet_two`, `join_meet_odd`, `join_meet_three`, `join_meet_diagonal_only` |

## Independent enumeration

[pcc:unverified] The [Rust verifier](join_intersections.rs) extends
[the interval verifier](interval_conjugacy.rs). For each of the 30
vertex subgroups and each field of order 2, 3, 4, 5, 7 or 9, it
builds the joins by closure on basis images. It intersects every
unordered pair of distinct joins in that ambient group and checks
the squares, diagonal sets, scalar restriction and orders. Separately
it keeps the full sets of inverting involutions from the ambient
map scan. Their intersection must equal the nondiagonal part of the
meet. Each member of that part must reproduce the whole part by
multiplication by the common diagonals.

[pcc:unverified] Rust 1.78.0 and 1.100.1 agreed on 1,040 joins and
56,940 pairs summed over the field and vertex-group cases. The last
four output columns split the pairs by projection equality and
whether the extra coset occurs.

| Projected subgroups | Diagonals alone | Extra coset |
| --- | ---: | ---: |
| Equal | 14,088 | 8,376 |
| Distinct | 24,708 | 9,768 |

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
sha256sum JoinMeetSquares.lean JoinMeetInverters.lean JoinMeetCoset.lean SharedDiagonals.lean JoinMeetSigns.lean JoinMeetOrders.lean join_intersections.rs IntervalSquares.lean CentralTwos.lean ReverserSigns.lean
rustc -O --edition 2021 -D warnings join_intersections.rs -o "$build/join_intersections"
"$build/join_intersections"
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
    JoinMeetSquares JoinMeetInverters JoinMeetCoset SharedDiagonals JoinMeetSigns JoinMeetOrders
do
  lake env lean -R "$study" -o "$build/$module.olean" "$study/$module.lean"
done
lake env leanchecker -v JoinMeetSquares JoinMeetInverters JoinMeetCoset SharedDiagonals JoinMeetSigns JoinMeetOrders
```

<details>
<summary>Source digests, axiom reports and kernel replay</summary>

```text
989eafc04db1bfce466b45b4e4af4db01acf11d0bed0d487f74bd7e73a0efc0a  JoinMeetSquares.lean
f2346011891149f61b7ffa82e78eed02a9e489371da51b06761e0dc6878ceeb5  JoinMeetInverters.lean
6b6fe304536395f2090e10d3fd2b020edfb42201948f99d0d35d7c786540f83c  JoinMeetCoset.lean
d3a55bea474c66b5fa17cdef3e425ee9833d2238abc689c76d82725da180b28d  SharedDiagonals.lean
446e9fff51b4b4c64cc8c1d1452c44d050f6e68f151681e406d15d37723c1280  JoinMeetSigns.lean
b82e84c7659180df5d1bff5c081c73c65ae0af4745c38d19c94decbc6ce2412b  JoinMeetOrders.lean
b8f9feab4a002fd3b3973c748fdc42841e583cafc1e239b600cbd7134ee51976  join_intersections.rs
bf79856bee05bd9e302dd7cd258f3136bc089ba88ace061ea854213e2fc01d10  IntervalSquares.lean
639ccb81e940c124eabce96081336ecba4a9cde1e7d9ecb9ba08b03f77a67b52  CentralTwos.lean
bb2adf8890fa29135e9e02433e9c7c2ac83e1f7eb72ec3b51819c6bbc6c13706  ReverserSigns.lean

'ChebyshevLocal.Effective.three_distinct_trivial' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.order_three_two' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.join_meet_square' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.join_meet_elementary' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.diag_meet_le' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.commuting_join_two' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.join_two_cases' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.inverter_projection_ne' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.join_meet_diagonal' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.joint_inverter_iff' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.equal_conj_cancel' depends on axioms: [propext]
'ChebyshevLocal.Effective.join_meet_union' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.joint_coset' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.diag_meet_finite' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.join_meet_factor' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.third_order_vertex' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.fixed_same_projection' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.scalar_if_moved' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.different_moves_zero' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.shared_fixed_scalar' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.commonScalar' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.same_projected_twos' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.scalar_sign_mem' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.common_scalar_bijective' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.diag_meet_order' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.join_meet_two' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.join_meet_odd' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.join_meet_three' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.join_meet_diagonal_only' depends on axioms: [propext, Classical.choice, Quot.sound]
replaying JoinMeetOrders
replaying JoinMeetSigns
replaying SharedDiagonals
replaying JoinMeetCoset
replaying JoinMeetInverters
replaying JoinMeetSquares
```

</details>
