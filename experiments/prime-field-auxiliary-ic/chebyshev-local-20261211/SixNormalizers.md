# Global classes and normalizers above vertex three-cycles

Let $G=D\rtimes H$ be the [effective group](EffectiveGroup.md) over
$K$, with $H\le S_4$. Fix an order-three element $x$ over a vertex
three-cycle $h$. We count nonabelian subgroups of order six that
contain **some conjugate of $x$**. If the scalar label is different
from one or $h$ is not conjugate to its inverse in $H$, this family
is empty. Otherwise call $x$ eligible.

For a finite field of order $Q$ write $t=Q-1$, $g=\gcd(2,t)$ and
$a=|\mathrm{Cl}_H(h)|$. The answers for an eligible lift are

| Quantity | General $H$ | Full vertex group |
| --- | ---: | ---: |
| Subgroup conjugacy classes | $g^2$ | $g^2$ |
| Distinct subgroups per class | $at^2/2$ | $4t^2$ |
| Distinct subgroups in the family | $g^2at^2/2$ | $4g^2t^2$ |
| Normalizer order | $6t^2$ | $6t^2$ |

The full group has one class with $4t^2$ subgroups in characteristic
two and four classes with $16t^2$ subgroups in total in odd
characteristic. In characteristic three every three-cycle lift has
scalar label one. For the full vertex group a single eligible lift
covers all nonabelian order-six subgroups containing an order-three
element with nonidentity projection. The result excludes subgroups
whose order-three elements lie in the diagonal kernel.

## From one lift to the whole family

The [classification through a fixed lift](SixSubgroups.md) parametrizes
the subgroups through $x$ by two signs. It also shows that no two
distinct subgroups through $x$ can be conjugate in $G$.

Suppose $S$ contains $bxb^{-1}$. Conjugating $S$ by $b^{-1}$ gives
a subgroup through $x$. Thus every class in the family has a unique
representative through $x$, and the ordered signs label global
classes over any field. For the full vertex group all three-cycles
are conjugate. An order-three lift belonging to a nonabelian
order-six subgroup must be eligible, so the [lift conjugacy criterion](ProjectedThrees.md)
puts it in the class of $x$ whenever its projection is nonidentity.

For $y$ in $S\cap\mathrm{Cl}_G(x)$, the only elements of order three
in $S$ are $y,y^{-1}$. A reflection in $S$ conjugates them to each
other. Hence

$$
S\cap\mathrm{Cl}_G(x)=\{y,y^{-1}\}.
$$

This explains why summing the counts through individual lifts counts
each subgroup twice.

## The normalizer

Take the representative $S$ through $x$. An element $b$ normalizes
$S$ exactly when $bxb^{-1}\in S$. Indeed in that case $b^{-1}Sb$
and $S$ are conjugate subgroups through $x$, hence equal. The map

$$
N_G(S)\longrightarrow S\cap\mathrm{Cl}_G(x),\qquad
b\longmapsto bxb^{-1}
$$

therefore has two fibers, each of size $|C_G(x)|$. The vertex
centralizer has order three. Consequently $|H|=3a$, and the
[three-cycle class size](ProjectedThrees.md) gives

$$
|C_G(x)|=\frac{|H|t^4}{at^2}=3t^2,\qquad |N_G(S)|=6t^2.
$$

Orbit–stabilizer yields the subgroup class size $at^2/2$. The proof
establishes the doubled equality before using natural-number
division. There are $g$ signs in the field, so the number of classes
is $g^2$. For the full vertex group $a=8$.

## Lean proof map

- [SubgroupConjugation](SubgroupConjugation.lean) gives the orbit
  product formula for actual subgroups and their normalizers.
- [SixFamily](SixFamily.lean) defines the family and the set of its
  conjugacy classes. The theorem `unique_through` gives the unique
  representative.
- [SixIntersections](SixIntersections.lean) gives `six_meeting_pair`,
  `normalizes_through` and `normalizer_fiber`.
- [SixNormalizers](SixNormalizers.lean) gives `family_normalizer`,
  `six_class_double` and `six_class_size`.
- [SixGlobalCounts](SixGlobalCounts.lean) gives the class bijection,
  totals and characteristic specializations.
  [SixFullGroup](SixFullGroup.lean) gives `full_meeting_iff` and the
  full group counts.

## Independent enumeration

[pcc:unverified] The [Rust checker](six_normalizers.rs) generates all
30 vertex subgroups and enumerates basis-image maps. It checks closure,
sorts each six-member set and deduplicates sets across lifts inside
each case. It constructs the vertex and element conjugacy classes
directly. It conjugates all six members of each subgroup representative
by every ambient map, counts the stabilizing maps, checks that exactly
one subgroup in the orbit contains the chosen lift and removes the
entire orbit from the family.

[pcc:unverified] Rust 1.78.0 and 1.100.1 agreed across 180 cases with
821,678 maps. The 7,840 incidences gave 3,920 distinct subgroups in
90 conjugacy classes, with overlapping vertex groups counted as
separate cases. The field models of orders four and nine use
$i^2=i+1$ and $i^2=-1$ respectively.

```text
Q=2 distinct=8 orbits=5 maps=143 lifts=32 separate=16 eligible=16 inverters=48 incidences=16
Q=3 distinct=128 orbits=20 maps=2288 lifts=128 separate=64 eligible=64 inverters=768 incidences=256
Q=4 distinct=72 orbits=5 maps=11583 lifts=864 separate=432 eligible=144 inverters=432 incidences=144
Q=5 distinct=512 orbits=20 maps=36608 lifts=512 separate=256 eligible=256 inverters=3072 incidences=1024
Q=7 distinct=1152 orbits=20 maps=185328 lifts=3456 separate=1728 eligible=576 inverters=6912 incidences=2304
Q=9 distinct=2048 orbits=20 maps=585728 lifts=2048 separate=1024 eligible=1024 inverters=12288 incidences=4096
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
sha256sum SubgroupConjugation.lean SixFamily.lean SixIntersections.lean SixNormalizers.lean SixGlobalCounts.lean SixFullGroup.lean six_normalizers.rs SixFusion.lean SixCounts.lean CubeClassSizes.lean
rustc -O --edition 2021 -D warnings six_normalizers.rs -o "$build/six_normalizers"
"$build/six_normalizers"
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
    SubgroupConjugation SixFamily SixIntersections SixNormalizers SixGlobalCounts SixFullGroup
do
  lake env lean -R "$study" -o "$build/$module.olean" "$study/$module.lean"
done
lake env leanchecker -v SubgroupConjugation SixFamily SixIntersections SixNormalizers SixGlobalCounts SixFullGroup
```

<details>
<summary>Source digests, axiom reports and kernel replay</summary>

```text
42b72804827ff8869e70b40d5b6cc67df1e0d15c0bffeacc8fe116fd2127e860  SubgroupConjugation.lean
6fac4f133a879f04c540c75182840ca36089e58f3947d82a698bf21bd29e9f63  SixFamily.lean
2b8e0da2e9784c9ce25622210d8c72ef87caaef5fb8dee77861c233d9740159c  SixIntersections.lean
52680a05cbf542b9c200077c1c11020f727484878c8002ed16609b1d425e75b5  SixNormalizers.lean
0a1e5319941fefb39142d50b20c51f8d3e8d7dd810ec581119dee00aab5e59fc  SixGlobalCounts.lean
72d80c4f70afe7b38f0a090e054fba95fe2811d72d1188f1a3ced282a8a93e59  SixFullGroup.lean
b95b5a62ab1d319995f4694a4d5865a87c3e90c8d14ba1bcc42dfc98adb1d30d  six_normalizers.rs
0bbae32224e4452254a9d9933fb5d1d6aefde6fa1a2d12a2560242d05d17064c  SixFusion.lean
0a6111f205146622724f8f8fc50a90e3a343677055f8308b3ab7d1b7f18f1d8f  SixCounts.lean
74424b04131378d0022e0025f09e477825f7da8efa908b8cb31c909d80699023  CubeClassSizes.lean

'ChebyshevLocal.Effective.sub_conj_mem' depends on axioms: [propext, Quot.sound]
'ChebyshevLocal.Effective.sub_conj_apply' depends on axioms: [propext, Quot.sound]
'ChebyshevLocal.Effective.sub_conj_one' depends on axioms: [propext, Quot.sound]
'ChebyshevLocal.Effective.sub_conj_mul' depends on axioms: [propext, Quot.sound]
'ChebyshevLocal.Effective.sub_conj_cancel' depends on axioms: [propext, Quot.sound]
'ChebyshevLocal.Effective.sub_class_move' depends on axioms: [propext, Quot.sound]
'ChebyshevLocal.Effective.sub_class_eq' depends on axioms: [propext, Quot.sound]
'ChebyshevLocal.Effective.sub_normalizes' depends on axioms: [propext, Quot.sound]
'ChebyshevLocal.Effective.sub_conjugator_count' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.sub_class_product' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.sub_conj_properties' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.six_family_move' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.family_through' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.family_fiber' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.through_bijective' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.unique_through' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.conjugate_order' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.six_meeting_pair' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.six_meeting_count' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.normalizes_through' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.normalizer_fiber' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.lift_central_order' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.through_normalizer' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.family_normalizer' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.six_class_double' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.six_class_size' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.global_sign_classes' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.empty_family' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.global_six_classes' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.global_six_product' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.global_six_total' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.global_six_char_two' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.global_six_odd' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.global_six_char_three' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.all_three_vertices_conj' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.full_meeting_iff' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.full_six_class_size' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.full_six_profile' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.full_six_char_three' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.full_six_char_two' depends on axioms: [propext, Classical.choice, Quot.sound]
replaying SixFullGroup
replaying SixGlobalCounts
replaying SixNormalizers
replaying SixIntersections
replaying SixFamily
replaying SubgroupConjugation
```

</details>
