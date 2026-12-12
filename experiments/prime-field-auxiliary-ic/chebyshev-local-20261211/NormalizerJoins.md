# Central twists, intersections and joins in one normalizer fiber

Fix a nonabelian subgroup $S$ of order six in the
[effective group](EffectiveGroup.md) over any field $K$, with
vertex subgroup $H\le S_4$. As in the [tower result](NormalizerTower.md),
assume $x\in S$ has order three and projects to a three-cycle.
Write $R=\langle x\rangle$, $N=N_G(S)$, $C=Z(N)=C_G(S)$ and
$C[2]=\{c\in C:c^2=1\}$. Choose any reflection $z\in S$.

The fiber consists of members of the order-six family with normalizer
$N$. Its members have the following unique parametrization.

$$
C[2]\longrightarrow\mathcal F_N,\qquad c\longmapsto
S_c=\langle x,zc\rangle.
$$

| Construction | Result |
| --- | --- |
| Intersection of distinct members | $R$ |
| Join of $S$ and $S_c$ for $c\ne1$ | $S\times\langle c\rangle$ by multiplication |
| Join of all members | $S\times C[2]$ by multiplication |

The pair formula applies with any member as the starting subgroup.
The pair join has order twelve. The full join equals $S$ in
characteristic two and has order twenty-four in every other
characteristic, including three. In characteristic two there are
no distinct pairs.

## Parametrization over arbitrary fields

By the [direct product result](NormalizerSplitting.md), $C$ consists
of the fixed diagonals for the vertex projection of $x$. Its elements
squaring to one form a subgroup corresponding to two independent
units whose squares are one. Each such unit is $1$ or $-1$ and the
two values coincide exactly in characteristic two. Thus $C[2]$ has
order one or four, even for infinite fields.

Since $c$ centralizes $S$, $zc$ still squares to one and inverts
$x$. It cannot be the identity because $x\ne x^{-1}$. Hence $S_c$
is a nonabelian subgroup of order six through $x$. If $S_c=S_d=T$,
then $(zc)^{-1}(zd)=c^{-1}d$ lies in $T$ and centralizes it because
all subgroups through $x$ have the same centralizer. The center of
$T$ is trivial, so $c=d$.

For surjectivity the [sign classification](SixSubgroups.md) gives a
bijection from the same pair of signs to all subgroups through $x$.
The injection just constructed is therefore surjective. Only the
finite sign sets enter this argument. Finally, inclusion of these
subgroups into the actual fiber is bijective. Both sets have one
representative of every subgroup conjugacy class, and inclusion
preserves that class. The formal statement `twist_fiber_unique`
quantifies over the fiber defined by equality of normalizers.

## Intersections and products

Every member contains $R$. Any further element of an intersection
is a reflection, and together with $x$ would generate each member.
Thus distinct members intersect exactly in $R$.

For any subgroup $D\le C$, multiplication $S\times D\to G$ is a
homomorphism with image $S\vee D$. Its kernel is trivial because
$S\cap C=1$. In the join $S\vee S_c$ we recover $c=z^{-1}(zc)$.
Conversely $S$ and $c$ generate both $x$ and $zc$. Thus the join
is $S\vee\langle c\rangle$, and for a distinct member $c$ has order
two. Applying the same argument to all $c$ identifies the supremum
over the actual normalizer fiber with $S\vee C[2]$.

## Lean entry points

| Source | Main statements |
| --- | --- |
| [CentralTwos](CentralTwos.lean) | `centralSigns`, `sign_card_all`, `central_twos_card` |
| [CentralTwists](CentralTwists.lean) | `twistInverter`, `twistSix`, `twist_bijective` |
| [TwistFiber](TwistFiber.lean) | `through_fiber_bijective`, `twist_fiber_unique`, `fiber_intersection` |
| [CentralJoin](CentralJoin.lean) | `centralJoinEquiv`, `twist_join` |
| [PairJoin](PairJoin.lean) | `fiber_pair_product`, `fiber_pair_order` |
| [WholeFiberJoin](WholeFiberJoin.lean) | `fiber_join_eq`, `fiberJoinEquiv`, `fiber_join_order`, `fiber_join_two`, `fiber_join_three` |

## Independent verification

[pcc:unverified] The [Rust verifier](normalizer_joins.rs) groups actual
basis-image subgroups by equality of their normalizer sets over all
30 vertex subgroups for field orders 2, 3, 4, 5, 7 and 9. It computes
$C[2]$ by squaring elements and testing commutation with the entire
normalizer. For each starting subgroup, each of the two generators
of $R$ and each of the three reflections it closes the twisted
generators under multiplication. All 92,640 constructions reproduce
their respective fibers bijectively.

[pcc:unverified] For all 5,760 unordered distinct pairs, the verifier
intersects the sets and generates their join by closure of the
union. It compares the join with the set of unique products using
the two central signs in the join. For each of 1,040 fibers it
generates the full join from the union of all members and compares
it with the product using every possible starting member. Rust
1.78.0 and 1.100.1 gave identical output. The `twists` column counts
generator choices with central parameter and `pairs` counts unordered
pairs within fibers.

```text
Q=2 distinct=8 orbits=5 maps=143 lifts=32 separate=16 eligible=16 inverters=48 incidences=16 central=5 products=30 normalizers=8 commutators=180 twists=48 pairs=0
Q=3 distinct=128 orbits=20 maps=2288 lifts=128 separate=64 eligible=64 inverters=768 incidences=256 central=80 products=480 normalizers=32 commutators=11520 twists=3072 pairs=192
Q=4 distinct=72 orbits=5 maps=11583 lifts=864 separate=432 eligible=144 inverters=432 incidences=144 central=45 products=270 normalizers=72 commutators=14580 twists=432 pairs=0
Q=5 distinct=512 orbits=20 maps=36608 lifts=512 separate=256 eligible=256 inverters=3072 incidences=1024 central=320 products=1920 normalizers=128 commutators=184320 twists=12288 pairs=768
Q=7 distinct=1152 orbits=20 maps=185328 lifts=3456 separate=1728 eligible=576 inverters=6912 incidences=2304 central=720 products=4320 normalizers=288 commutators=933120 twists=27648 pairs=1728
Q=9 distinct=2048 orbits=20 maps=585728 lifts=2048 separate=1024 eligible=1024 inverters=12288 incidences=4096 central=1280 products=7680 normalizers=512 commutators=2949120 twists=49152 pairs=3072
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
sha256sum CentralTwos.lean CentralTwists.lean TwistFiber.lean CentralJoin.lean PairJoin.lean WholeFiberJoin.lean normalizer_joins.rs NormalizerClasses.lean ReverserSigns.lean SixCentralizer.lean
rustc -O --edition 2021 -D warnings normalizer_joins.rs -o "$build/normalizer_joins"
"$build/normalizer_joins"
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
    CentralTwos CentralTwists TwistFiber CentralJoin PairJoin WholeFiberJoin
do
  lake env lean -R "$study" -o "$build/$module.olean" "$study/$module.lean"
done
lake env leanchecker -v CentralTwos CentralTwists TwistFiber CentralJoin PairJoin WholeFiberJoin
```

<details>
<summary>Source digests, axiom reports and kernel replay</summary>

```text
639ccb81e940c124eabce96081336ecba4a9cde1e7d9ecb9ba08b03f77a67b52  CentralTwos.lean
8bc7e023d19e606edbeb3bac9e0f64f0cbd22f7c684b69738e57a451d711b7e3  CentralTwists.lean
0caaed98a12e37e7d16a22abb66376097fb93f91f711363733306ee9744f2404  TwistFiber.lean
abdf5374aa0045da4524365b8e1cd8a9a5d253b57b75f25314d8d7c397cebe13  CentralJoin.lean
5e8508a0edf5bf238545c6cea7de17194112910e1b657da8232930b12f915ffb  PairJoin.lean
cbee798096e812290ec34c143a796b2fe1864e5f735d1d431409ce479fefe65f  WholeFiberJoin.lean
001f5a38d533259385464389795791bcf02a0bb2ecc8b19616906fc7929fe37e  normalizer_joins.rs
415e3043106941c55c5895f156a518703c3184cf90906084b7c3265b0bf4dda4  NormalizerClasses.lean
bb2adf8890fa29135e9e02433e9c7c2ac83e1f7eb72ec3b51819c6bbc6c13706  ReverserSigns.lean
b062bbaa88b2bff849a357f3651b709d02d69ff5b463fa24fb37ead6fef41e3f  SixCentralizer.lean

'ChebyshevLocal.Effective.centralTwos' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.centralSigns' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.central_twos_le' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.central_sign_bijective' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.sign_card_all' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.central_twos_card' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.twistInverter' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.twistSix' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.twist_generator' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.twist_injective' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.twist_bijective' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.throughFiber' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.inverter_generates' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.through_intersection' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.through_fiber_bijective' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.twist_fiber_bijective' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.twist_fiber_unique' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.fiber_intersection' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.centralMultiply' depends on axioms: [propext, Quot.sound]
'ChebyshevLocal.Effective.centralJoinEquiv' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.central_multiply_range' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.central_multiply_injective' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.central_join_card' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.twist_join' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.through_pair_join' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.through_pair_product' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.fiber_pair_product' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.fiber_pair_order' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.fiberJoin' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.fiberJoinEquiv' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.fiber_join_contains' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.fiber_join_eq' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.fiber_join_order' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.fiber_join_two' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.fiber_join_three' depends on axioms: [propext, Classical.choice, Quot.sound]
replaying WholeFiberJoin
replaying PairJoin
replaying CentralJoin
replaying TwistFiber
replaying CentralTwists
replaying CentralTwos
```

</details>
