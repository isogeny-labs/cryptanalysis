# Normalizers, centralizers and conjugacy across the interval

Work in the [effective group](EffectiveGroup.md) $G$ over any field
$K$ with $H\le S_4$. Fix a nonabelian subgroup $S$ of order six
containing an order-three lift $x$ of a vertex three-cycle $h$.
Let $R=\langle x\rangle$, $J$ be the [whole fiber join](NormalizerJoins.md),
$N=N_G(S)$ and $C=Z(N)=C_G(S)$. Consider the [closed interval](FiberInterval.md)
of actual subgroups $R\le T\le J$, including its endpoints.

For every such $T$ we have

$$
\{t^2:t\in T\}=R,\qquad N_G(T)=N_G(J)=N.
$$

| Type of $T$ | Ambient centralizer | Order over a field of size $Q$ |
| --- | --- | ---: |
| Abelian | $R\times C$ internally | $3(Q-1)^2$ |
| Nonabelian | $C$ | $(Q-1)^2$ |

No two distinct members of the interval are conjugate in $G$.

## Recovering the rotations

All squares of elements of $J$ lie in $R$ by the elementary
abelian quotient calculation. Conversely every $y\in R$ has
$y^3=1$, so its inverse lies in $T$ and squares to $y$.
The set of squares itself therefore recovers $R$.

Conjugation transports squares. If $aTa^{-1}=U$ with both $T,U$
in the interval, then $a$ normalizes $R$. By the
[normalizer tower](NormalizerTower.md) this puts $a$ in $N$.
Every element of $N$ preserves every interval member setwise by
[the ambient action](FanoSymmetries.md), since $[N,T]\le R\le T$.
Hence $T=U$. Taking $U=T$ gives the normalizer equality.

## Centralizers and multiplication

Because $T\le N$, the center $C$ lies in $C_G(T)$. An element
of $C_G(T)$ belongs to $N$ and has a unique factorization $sc$
with $s\in S$ and $c\in C$ by the [direct product](NormalizerSplitting.md).
Removing $c$ leaves $s$ centralizing $T$, hence commuting with $x$.
Within $S$ only rotations do that. Thus $C_G(T)\le R\vee C$.

If $T$ is abelian, all of $R$ centralizes it. Multiplication
$(r,c)\mapsto rc$ is a homomorphism with image $C_G(T)$ and
trivial kernel because $R\cap C\le S\cap C=1$. The Lean statement
`interval_central_apply` checks the formula for the equivalence.

If $T$ is nonabelian, the interval decomposition gives a nonabelian
fiber member $V\le T$. Its centralizer is the same fixed-diagonal
subgroup $C$ as that of $S$, so $C_G(T)\le C_G(V)=C$.

## Counting the union of conjugates

Let $\mathcal U$ consist of the conjugates in $G$ of all interval
members. Each subgroup in $\mathcal U$ has a unique representative
in the original interval up to conjugation. The map taking a
representative and one subgroup from its orbit to that subgroup
is bijective. In particular the class count over arbitrary fields
is sixteen outside characteristic two and two in characteristic two.

For a finite field of order $Q$, put $t=Q-1$ and
$a=|\mathrm{Cl}_H(h)|$. Since every member has normalizer $N$,
all orbits have the previously computed size $at^2/2$.
The table counts subgroups in $\mathcal U$ for the fixed family.

| Characteristic | Classes | Orbit size | Distinct subgroups |
| --- | ---: | ---: | ---: |
| Two | $2$ | $at^2/2$ | $at^2$ |
| Odd, including three | $16$ | $at^2/2$ | $8at^2$ |

## Lean entry points

| File | Statements |
| --- | --- |
| [IntervalSquares](IntervalSquares.lean) | `interval_squares`, `interval_transporter`, `interval_normalizer`, `interval_no_fusion` |
| [IntervalCentralizers](IntervalCentralizers.lean) | `interval_central_bound`, `interval_central_formula` |
| [IntervalCentralProduct](IntervalCentralProduct.lean) | `intervalCentralEquiv`, `interval_central_apply`, `interval_central_order` |
| [IntervalOrbits](IntervalOrbits.lean) | `interval_class_count`, `interval_representative`, `interval_orbit_bijective` |
| [IntervalTotals](IntervalTotals.lean) | `interval_normalizer_order`, `union_orbit_size`, `interval_union_size`, `interval_union_three` |

## Independent enumeration

[pcc:unverified] The [Rust verifier](interval_conjugacy.rs) uses
basis-image sets for all 30 vertex subgroups over fields of sizes
2, 3, 4, 5, 7 and 9. It extracts all squares for every subgroup
in 1,040 closed intervals. For the first interval of each nonempty
field and vertex-subgroup case, it computes the rotation normalizer
and its center directly. It tests every ambient map on each interval
member, comparing stabilization and commutation to membership in
the predicted sets. It builds each orbit from the conjugated sets
and checks for duplicates between orbits. The total size of the
unions must match the independent interval enumeration.

[pcc:unverified] The `classes`, `conjugates` and `checks` columns
sum to 340 conjugacy classes, 15,520 distinct subgroups and
4,357,824 map and subgroup comparisons, respectively. Totals are
summed over field and vertex-subgroup cases. Rust 1.78.0 and
1.100.1 agreed.

```text
Q=2 distinct=8 orbits=5 maps=143 lifts=32 separate=16 eligible=16 inverters=48 incidences=16 central=5 products=30 normalizers=8 commutators=180 twists=48 pairs=0 intermediate=16 flags=0 point_pairs=0 line_pairs=0 complements=0 autos=0 images=0 kernels=0 ambient=48 stable=30 classes=10 conjugates=16 checks=96
Q=3 distinct=128 orbits=20 maps=2288 lifts=128 separate=64 eligible=64 inverters=768 incidences=256 central=80 products=480 normalizers=32 commutators=11520 twists=3072 pairs=192 intermediate=512 flags=672 point_pairs=672 line_pairs=672 complements=96 autos=768 images=192 kernels=128 ambient=768 stable=120 classes=80 conjugates=512 checks=12288
Q=4 distinct=72 orbits=5 maps=11583 lifts=864 separate=432 eligible=144 inverters=432 incidences=144 central=45 products=270 normalizers=72 commutators=14580 twists=432 pairs=0 intermediate=144 flags=0 point_pairs=0 line_pairs=0 complements=0 autos=0 images=0 kernels=0 ambient=3888 stable=270 classes=10 conjugates=144 checks=7776
Q=5 distinct=512 orbits=20 maps=36608 lifts=512 separate=256 eligible=256 inverters=3072 incidences=1024 central=320 products=1920 normalizers=128 commutators=184320 twists=12288 pairs=768 intermediate=2048 flags=2688 point_pairs=2688 line_pairs=2688 complements=384 autos=3072 images=768 kernels=512 ambient=12288 stable=480 classes=80 conjugates=2048 checks=196608
Q=7 distinct=1152 orbits=20 maps=185328 lifts=3456 separate=1728 eligible=576 inverters=6912 incidences=2304 central=720 products=4320 normalizers=288 commutators=933120 twists=27648 pairs=1728 intermediate=4608 flags=6048 point_pairs=6048 line_pairs=6048 complements=864 autos=6912 images=1728 kernels=1152 ambient=62208 stable=1080 classes=80 conjugates=4608 checks=995328
Q=9 distinct=2048 orbits=20 maps=585728 lifts=2048 separate=1024 eligible=1024 inverters=12288 incidences=4096 central=1280 products=7680 normalizers=512 commutators=2949120 twists=49152 pairs=3072 intermediate=8192 flags=10752 point_pairs=10752 line_pairs=10752 complements=1536 autos=12288 images=3072 kernels=2048 ambient=196608 stable=1920 classes=80 conjugates=8192 checks=3145728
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
sha256sum IntervalSquares.lean IntervalCentralizers.lean IntervalCentralProduct.lean IntervalOrbits.lean IntervalTotals.lean interval_conjugacy.rs FanoAmbient.lean IntervalFactors.lean SixNormalizers.lean
rustc -O --edition 2021 -D warnings interval_conjugacy.rs -o "$build/interval_conjugacy"
"$build/interval_conjugacy"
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
    IntervalSquares IntervalCentralizers IntervalCentralProduct IntervalOrbits IntervalTotals
do
  lake env lean -R "$study" -o "$build/$module.olean" "$study/$module.lean"
done
lake env leanchecker -v IntervalSquares IntervalCentralizers IntervalCentralProduct IntervalOrbits IntervalTotals
```

<details>
<summary>Source digests, axiom reports and kernel replay</summary>

```text
bf79856bee05bd9e302dd7cd258f3136bc089ba88ace061ea854213e2fc01d10  IntervalSquares.lean
f6d734294f3e7099b9c5853dfad095af563c747f40565dac0877d0977c3159f5  IntervalCentralizers.lean
664b997c7324f1bb80e669f370b819b66666ec489f88f3d6a1901612eed4ddb5  IntervalCentralProduct.lean
9914038bb4b1b9f69995d0359a9e81d2f4cb0e5b028baf6dde1320c2e410abf3  IntervalOrbits.lean
fac8200dbaa2c45345762fd6b82906d7c3bf6b5836e483b5ac897bc7b8a5be29  IntervalTotals.lean
ddda6ace4149760dbe9d0182a3d6e6f24232500f17e5389400d008c136db3738  interval_conjugacy.rs
f675654e28083b0106f9ba749fb7bf10e743ccb898c831bd169a34aba901176c  FanoAmbient.lean
454e3e249ed101d5fddaea634f2b58ba90dcf966aa4eae985cd0b227f40e7577  IntervalFactors.lean
52680a05cbf542b9c200077c1c11020f727484878c8002ed16609b1d425e75b5  SixNormalizers.lean

'ChebyshevLocal.Effective.squares_conj' depends on axioms: [propext, Quot.sound]
'ChebyshevLocal.Effective.rotation_square_root' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.interval_squares' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.interval_transporter' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.interval_normalizer' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.same_join_normalizer' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.interval_no_fusion' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.interval_contains_center' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.interval_central_bound' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.abelian_interval_central' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.nonabelian_interval_central' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.interval_central_formula' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.intervalCentralEquiv' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.rotation_central_le' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.rotation_product_injective' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.rotation_product_range' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.interval_central_apply' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.interval_central_order' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.intervalClassMap' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.intervalOrbitMap' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.interval_class_bijective' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.interval_class_count' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.interval_representative' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.interval_orbit_bijective' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.interval_normalizer_order' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.interval_orbit_size' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.union_orbit_size' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.interval_union_size' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.interval_union_three' depends on axioms: [propext, Classical.choice, Quot.sound]
replaying IntervalTotals
replaying IntervalOrbits
replaying IntervalCentralProduct
replaying IntervalCentralizers
replaying IntervalSquares
```

</details>
