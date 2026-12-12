# Nonabelian subgroups of order six through a fixed lift

Let $G=D\rtimes H$ be the [effective six-vector group](EffectiveGroup.md)
over $K$, and let $x$ have order three with nonidentity vertex projection
$h$. We classify **all nonabelian subgroups of order six containing
this particular $x$**. Distinct subgroups on this list remain distinct
under conjugation by the entire group $G$.

The list is empty unless $h$ is conjugate to $h^{-1}$ in $H$ and the
[scalar label](ProjectedThrees.md) of $x$ is one. Otherwise the
subgroups are in bijection with $\mu_2(K)^2$. For a finite field of
order $Q$ their number is $\gcd(2,Q-1)^2$.

| Eligible lift | Inverting involutions | Subgroups through the lift |
| --- | ---: | ---: |
| Characteristic two | 3 | 1 |
| Odd characteristic | 12 | 4 |

In characteristic three the scalar condition is automatic. The
condition on vertex conjugacy still applies.

## The generated subgroup in an arbitrary group

Suppose $x$ has order three, $z$ has order two and $zxz^{-1}=x^{-1}$.
The subgroup $S_z=\langle x,z\rangle$ consists of six distinct elements

$$
1,\quad x,\quad x^{-1},\quad z,\quad zx,\quad zx^{-1}.
$$

The map from the dihedral group of the triangle sends rotations $r^i$
to $x^i$ and reflections $sr^i$ to $zx^i$. The inversion identity
gives the multiplication rule. No nonidentity rotation maps to one
because $x$ has order three. If a reflection mapped to one, $z$ would
be a power of $x$ and would commute with it, which is impossible.
The image is exactly the subgroup closure of the two generators.

The elements of order three are $x,x^{-1}$. The three reflections
are exactly the involutions, and each inverts $x$. Conjugating $z$
by $x$ and $x^{-1}$ produces $zx$ and $zx^{-1}$ respectively.

## Exhaustion

Let $S$ be any nonabelian group of order six containing $x$. The
subgroup $\langle x\rangle$ has index two and is normal. By Cauchy's
theorem there is an involution $z$ in $S$. It conjugates $x$ to
$x$ or $x^{-1}$. In the first case $zx$ has order six by coprimality,
making $S$ cyclic. Thus $z$ inverts $x$ and the six-element subgroup
it generates with $x$ equals $S$. This argument needs no assumption
on the ambient group.

## Equality and full conjugacy through the lift

Return to the effective group. For an eligible $x$ we already know
that its [inverting involutions](CycleReversers.md) form centralizer
orbits of size three indexed by ordered pairs of signs. The three
reflections of $S_z$ belong to the orbit of $z$ under $C_G(x)$,
since powers of $x$ suffice to conjugate them. They exhaust that
orbit by its size. Hence $S_z=S_w$ precisely when the sign pairs of
$z$ and $w$ agree. Choosing any one vertex reverser gives a
representative for each pair.

Now suppose $aS_za^{-1}=S_w$. Necessarily $axa^{-1}$ equals $x$
or $x^{-1}$, since these are the only elements of order three in
$S_w$. In the latter case replace $a$ by $az$. This keeps the image
of $z$ and ensures that the new conjugator centralizes $x$. It takes
$z$ to a reflection of $S_w$, which is itself conjugate to $w$ by
a power of $x$. The equality criterion gives $S_z=S_w$.

## Proof map

- [DihedralLift](DihedralLift.lean) constructs the homomorphism
  and identifies its range with `Subgroup.closure`.
  [SixStructure](SixStructure.lean) gives `sixIso`, `six_card`,
  `six_nonabelian` and `six_elements`.
- [SixReflections](SixReflections.lean) gives the element orders,
  reflection conjugators and the three-element reflection set.
- [SixExhaustion](SixExhaustion.lean) defines `ThroughSix` as a
  subtype of actual subgroups. The theorem `generated_six_surjective`
  gives exhaustion.
- [SixFusion](SixFusion.lean) gives `six_signs` and `six_no_fusion`.
  [SixCounts](SixCounts.lean) gives the bijection, existence criterion
  and counts.

## Independent enumeration

[pcc:unverified] The [Rust checker](six_subgroups.rs) uses basis-image
composition over six fields and all 30 vertex subgroups. For each lift
it enumerates the maps normalizing its order-three subgroup and tests
the square of each orientation-reversing candidate for membership in
that subgroup. It forms sorted six-element sets, checks all products
and inverses, tests noncommutativity, recovers the two signs from all
three reflections and conjugates the sets by every normalizer element.
Every possible conjugator between two such subgroups through the same
lift is in that normalizer.

[pcc:unverified] Rust 1.78.0 and 1.100.1 agreed across 821,678 maps
and 7,040 lifts, counting overlapping groups separately. The 2,080
eligible lifts gave 23,520 inverting involutions and 7,840 incidences
of lifts with subgroups. Each subgroup contains two lifts, so the
output column `subgroups` counts incidences. The extension models of
orders four and nine use $i^2=i+1$ and $i^2=-1$, respectively.

```text
Q=2 maps=143 lifts=32 separate=16 eligible=16 inverters=48 subgroups=16
Q=3 maps=2288 lifts=128 separate=64 eligible=64 inverters=768 subgroups=256
Q=4 maps=11583 lifts=864 separate=432 eligible=144 inverters=432 subgroups=144
Q=5 maps=36608 lifts=512 separate=256 eligible=256 inverters=3072 subgroups=1024
Q=7 maps=185328 lifts=3456 separate=1728 eligible=576 inverters=6912 subgroups=2304
Q=9 maps=585728 lifts=2048 separate=1024 eligible=1024 inverters=12288 subgroups=4096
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
sha256sum DihedralLift.lean SixStructure.lean SixReflections.lean SixExhaustion.lean SixFusion.lean SixCounts.lean six_subgroups.rs CyclicGenerators.lean LiftInverters.lean InverterOrbits.lean
rustc -O --edition 2021 -D warnings six_subgroups.rs -o "$build/six_subgroups"
"$build/six_subgroups"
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
    DihedralLift SixStructure SixReflections SixExhaustion SixFusion SixCounts
do
  lake env lean -R "$study" -o "$build/$module.olean" "$study/$module.lean"
done
lake env leanchecker -v DihedralLift SixStructure SixReflections SixExhaustion SixFusion SixCounts
```

<details>
<summary>Source digests, axiom reports and kernel replay</summary>

```text
ad917c988549ee020a1e6fe784ebdadca60462c2c1b7f6616d55a095138d1bc1  DihedralLift.lean
855c12cbb025a34bba611f4f35a4d7acf52efc69452117d755142476993cf60f  SixStructure.lean
d6e374ee1c24238a8a23a3c984189eb528ddb8a45540c63d4df192c5680145b2  SixReflections.lean
82483eae67d23e4109d77fd1612ab3f978b8cefbf535c7e38709c9de6f4bdf27  SixExhaustion.lean
0bbae32224e4452254a9d9933fb5d1d6aefde6fa1a2d12a2560242d05d17064c  SixFusion.lean
0a6111f205146622724f8f8fc50a90e3a343677055f8308b3ab7d1b7f18f1d8f  SixCounts.lean
120546bd0a439f351b4884574f43c16cfb031d18d0776fdf7e832de1530a06f0  six_subgroups.rs
cf5eba231fbbf0904058ef5fd4737145863626e2bf35db2daded6fce31d4d23c  CyclicGenerators.lean
1e8c505a159da3ef2360e9a8a56b06d69adda6fcb71e3109c0c22375af99237d  LiftInverters.lean
55763c157d0d741a18277de916e6f1820e9d6f1ce0ea0e7b24ed764debdcdd9e  InverterOrbits.lean

'ChebyshevLocal.Effective.six_le' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.six_members' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.turn_zero' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.turn_one' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.turn_add' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.turn_neg' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.turn_flip' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.dihedral_range' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.inverter_not_commute' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.dihedral_injective' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.six_card' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.six_nonabelian' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.six_elements' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.reflect_turn' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.reflection_conjugator' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.reflection_inverts' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.six_twos' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.six_threes' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.reflection_count' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.six_has_inverter' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.generated_six_surjective' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.generated_six_eq' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.common_target' depends on axioms: [propext, Quot.sound]
'ChebyshevLocal.Effective.six_conjugate_related' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.reflections_are_orbit' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.six_eq_iff_related' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.six_signs' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.six_no_fusion' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.sign_six_bijective' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.six_exists' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.no_six' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.six_count' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.six_char_two' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.six_odd' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.six_char_three' depends on axioms: [propext, Classical.choice, Quot.sound]
replaying SixCounts
replaying SixFusion
replaying SixExhaustion
replaying SixReflections
replaying SixStructure
replaying DihedralLift
```

</details>
