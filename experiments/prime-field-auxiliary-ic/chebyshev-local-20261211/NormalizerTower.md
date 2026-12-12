# Recovering the rotations from a normalizer

Work over any field $K$ in the [effective group](EffectiveGroup.md)
$G=D\rtimes H$ for $H\le S_4$. Let $S$ be a nonabelian group of
order six in $G$. Assume $S$ contains an element $x$ of order three
whose vertex permutation $h$ is a three-cycle. Put $R=\langle x\rangle$
and $N=N_G(S)$.

$$
N=N_G(R),\qquad [N,N]=R,\qquad N_G(N)=N.
$$

Thus two such subgroups have the same normalizer exactly when their
rotation subgroups agree. Equivalently, their chosen rotations agree
up to inversion. This compares actual subgroups in the same ambient
group, including ones with different vertex projections.

## Proof of the tower formula

By [the conjugacy classification](SixNormalizers.md), conjugating
$x$ back into $S$ suffices for a map to normalize $S$. The only
possible images of order three in $S$ are $x$ and $x^{-1}$. These
are precisely the generators of $R$, so $N=N_G(R)$.

[pcc:unverified] For $a,b\in N$, use [the direct product](NormalizerSplitting.md) to
write $b=sc$ with $s\in S$ and $c\in Z(N)$. Then
$[a,b]=aba^{-1}b^{-1}=[a,s]\in S$. On $R$, conjugation by each
of $a,b$ acts by identity or inversion. These actions commute, so
$[a,b]$ centralizes $x$. Only rotations in $S$ do so. In the other
direction any reflection $z\in S$ satisfies
$[z,x]=x^{-2}=x$. This proves equality of the derived subgroup
with $R$, both intrinsically under the inclusion $N\hookrightarrow G$
and via the subgroup commutator in $G$.

Conjugation preserving $N$ also preserves $[N,N]=R$, so its
conjugator lies in $N_G(R)=N$. The reverse inclusion holds for
every subgroup. Equality of normalizers now forces equality of their
derived subgroups, while equal rotation groups give equal normalizers
by the first formula.

## How many subgroups share each normalizer?

Fix $x$. The family consists of nonabelian subgroups of order six
containing some conjugate of $x$. It is empty unless $h$ is conjugate
to $h^{-1}$ in $H$ and the [scalar label](ProjectedThrees.md) of $x$
is one. Assume both conditions hold.

All the normalizers in the family form one conjugacy class. Indeed,
every subgroup can be conjugated to one containing $x$ and all those
through $x$ have normalizer $N_G(R)$. Conversely conjugating any
member stays in the family and transports its normalizer.

**Each normalizer occurs once in each subgroup conjugacy class.**
Existence follows by transporting the normalizer. For uniqueness,
suppose $S,T$ have the same normalizer $M$ and $aSa^{-1}=T$.
Then $aMa^{-1}=M$, so $a\in M$ by the tower formula. Hence $S=T$.
This gives a bijection over arbitrary fields between subgroups with
a prescribed normalizer and the subgroup conjugacy classes.

For a finite field of order $Q$ put $t=Q-1$ and $a=|\mathrm{Cl}_H(h)|$.
The stabilizers of $S$ and $N$ under conjugation are both $N$. Thus
the number of distinct normalizers equals the previously computed
size of one subgroup class. The bijection gives the multiplicities.

| Quantity | Formula |
| --- | ---: |
| Distinct normalizers | $at^2/2$ |
| Subgroups per normalizer | $\gcd(2,t)^2$ |
| Subgroups per normalizer in characteristic two | $1$ |
| Subgroups per normalizer in odd characteristic | $4$ |

In characteristic three the scalar condition is automatic. The
vertex condition still applies. At $Q=2$ the tower already starts
at a self-normalizing $S$.

## Lean entry points

| File | Main statements |
| --- | --- |
| [RotationNormalizer](RotationNormalizer.lean) | `normal_rotation`, `move_normalizer` |
| [RotationCommutators](RotationCommutators.lean) | `signs_fix_commutator`, `reflection_commutator`, `normal_commutator_mem` |
| [NormalizerTower](NormalizerTower.lean) | `normal_derived`, `normal_derived_image`, `normal_tower`, `normal_coincidence`, `normal_pair` |
| [NormalizerClasses](NormalizerClasses.lean) | `family_normal_range`, `family_normal_tower`, `fiber_class_bijective` |
| [NormalizerMultiplicities](NormalizerMultiplicities.lean) | `distinct_normalizers`, `normal_multiplicity`, `normal_char_two`, `normal_odd`, `normal_char_three` |

## Independent enumeration

[pcc:unverified] The [Rust verifier](normalizer_tower.rs) uses basis
images for all 30 vertex subgroups over fields of sizes 2, 3, 4, 5,
7 and 9. For each of 90 subgroup class representatives it compares
the setwise stabilizer to the maps preserving the rotation pair.
It checks all 4,092,840 ordered pairs of normalizer elements across
these representatives. In each case even the set of individual
commutators equals the rotation subgroup. It tests every ambient
map for preservation of the normalizer by conjugation.

[pcc:unverified] The program transports the full sets to all 3,920
subgroups, using one conjugator per orbit member. It groups by
normalizer set within each field and vertex subgroup and verifies
the rotation set is constant, with distinct rotation sets for
distinct normalizers. Each of the 1,040 normalizer sets receives
every class index exactly once. The `normalizers` and `commutators`
columns sum these counts separately for each field. Rust 1.78.0
and 1.100.1 returned identical output.

```text
Q=2 distinct=8 orbits=5 maps=143 lifts=32 separate=16 eligible=16 inverters=48 incidences=16 central=5 products=30 normalizers=8 commutators=180
Q=3 distinct=128 orbits=20 maps=2288 lifts=128 separate=64 eligible=64 inverters=768 incidences=256 central=80 products=480 normalizers=32 commutators=11520
Q=4 distinct=72 orbits=5 maps=11583 lifts=864 separate=432 eligible=144 inverters=432 incidences=144 central=45 products=270 normalizers=72 commutators=14580
Q=5 distinct=512 orbits=20 maps=36608 lifts=512 separate=256 eligible=256 inverters=3072 incidences=1024 central=320 products=1920 normalizers=128 commutators=184320
Q=7 distinct=1152 orbits=20 maps=185328 lifts=3456 separate=1728 eligible=576 inverters=6912 incidences=2304 central=720 products=4320 normalizers=288 commutators=933120
Q=9 distinct=2048 orbits=20 maps=585728 lifts=2048 separate=1024 eligible=1024 inverters=12288 incidences=4096 central=1280 products=7680 normalizers=512 commutators=2949120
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
sha256sum RotationNormalizer.lean RotationCommutators.lean NormalizerTower.lean NormalizerClasses.lean NormalizerMultiplicities.lean normalizer_tower.rs SixIntersections.lean SixDirectProduct.lean SixCenterStructure.lean
rustc -O --edition 2021 -D warnings normalizer_tower.rs -o "$build/normalizer_tower"
"$build/normalizer_tower"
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
    RotationNormalizer RotationCommutators NormalizerTower NormalizerClasses NormalizerMultiplicities
do
  lake env lean -R "$study" -o "$build/$module.olean" "$study/$module.lean"
done
lake env leanchecker -v RotationNormalizer RotationCommutators NormalizerTower NormalizerClasses NormalizerMultiplicities
```

<details>
<summary>Source digests, axiom reports and kernel replay</summary>

```text
d71c5a5c9f94a5e6eb788e2456ec758c4a4b3883be367d8fd12e0ffd7c120936  RotationNormalizer.lean
66630178d8be7fdada5e3f400b7a0003223cb65640a391e518195db25306f49f  RotationCommutators.lean
62b139e129c24f28bea4f32a77a30bc197baf4314668075385e466cf1837dd11  NormalizerTower.lean
415e3043106941c55c5895f156a518703c3184cf90906084b7c3265b0bf4dda4  NormalizerClasses.lean
9a88d3b3f417188accb67cfb106c7f24f1cd95d27a7543d81ec267b3ee6b2a3c  NormalizerMultiplicities.lean
e096defc4d01fd93bb8438f11d88a39e5c5ea40a136a46825474fa2c1f5a94b3  normalizer_tower.rs
2b8e0da2e9784c9ce25622210d8c72ef87caaef5fb8dee77861c233d9740159c  SixIntersections.lean
230f5f8b690dcbfcf2e0bb65291116c20882afc4f592676e009056900887d143  SixDirectProduct.lean
44670779f028a7aec8fe78595f2fa4005a5e9062ac2146e1616fcd3df01fc7ad  SixCenterStructure.lean

'ChebyshevLocal.Effective.normal_rotation_iff' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.move_normalizer' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.normal_rotation' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.normal_rotation_action' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.signs_fix_commutator' depends on axioms: [propext, Quot.sound]
'ChebyshevLocal.Effective.rotation_of_commuting' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.reflection_commutator' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.normal_commutator_mem' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.normal_derived' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.normal_derived_image' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.normal_tower' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.normal_coincidence' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.normal_pair' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.familyNormal' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.fiberClass' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.family_normal_class' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.family_normal_tower' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.family_normal_range' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.fiber_class_bijective' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.normal_fiber_equicardinal' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.empty_normal_family' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.distinct_normalizers' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.normal_multiplicity' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.normal_char_two' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.normal_odd' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.normal_char_three' depends on axioms: [propext, Classical.choice, Quot.sound]
replaying NormalizerMultiplicities
replaying NormalizerClasses
replaying NormalizerTower
replaying RotationCommutators
replaying RotationNormalizer
```

</details>
