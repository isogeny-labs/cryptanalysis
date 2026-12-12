# Direct product structure of the order-six normalizers

Work in the [effective group](EffectiveGroup.md) $G=D\rtimes H$ over
any field $K$, with $H\le S_4$. Suppose $S$ is a nonabelian subgroup
of order six containing an element $x$ of order three projecting
to a three-cycle $h$. This is the family in the
[normalizer count](SixNormalizers.md). Write $N=N_G(S)$ and $C=C_G(S)$.

$$
Z(N)=C=D^h\cong K^\times\times K^\times,\qquad
S\times C\xrightarrow{\ \sim\ }N,\quad (s,c)\longmapsto sc.
$$

Here $Z(N)$ is viewed inside $G$. The second map is canonical. An
identification of $S$ with the dihedral group of order six gives
$N\cong\operatorname{Dih}(3)\times(K^\times\times K^\times)$.
No finiteness hypothesis on the field enters the splitting.

## Why the centralizer is diagonal

By [the order-six classification](SixSubgroups.md), $S$ is generated
by $x$ and a reflection $z$ inverting $x$. The projection of any
element of $C$ commutes with $h$. On four vertices the only choices
are $1,h,h^{-1}$. The projection of $z$ interchanges the last two
by conjugation, leaving only the identity. Hence $C\le D$.

A diagonal commutes with $x$ precisely when $h$ fixes it. Every
vertex permutation inverting $h$ fixes those same diagonals
pointwise, so these elements also commute with $z$. In coordinates
with the stationary vertex first, the fixed parameters are
$(u,b,b,b)$, with $u,b$ independent units. The edges incident to
the stationary vertex have coefficient $ub$ and the opposite
triangle has coefficient $ub^2$. Conversely, for coefficients $r,s$
choose $b=s/r$ and $u=r^2/s$. Relabeling back preserves products.
The relabeling need not belong to $H$.

## Why multiplication gives a unique factorization

Let $a$ normalize $S$. Its conjugation sends $x$ to $x$ or $x^{-1}$
and sends $z$ to one of $z,zx,zx^{-1}$. Conjugation by $1,x,x^{-1}$
fixes $x$ and realizes the three reflection images, respectively.
Choose the matching element $b$. If $a$ reverses $x$, replace $b$
by $bz$. This keeps the image of $z$ and reverses $x$. Now $b^{-1}a$
centralizes both generators.

The intersection $S\cap C$ is trivial. A reflection reverses $x$,
and a nonidentity rotation fails to commute with $z$. Consequently
$sc=s'c'$ forces $(s')^{-1}s=c'c^{-1}=1$. Since the factors commute,
multiplication is a group isomorphism. This part works in any
ambient group. Finally a central element of $N$ must commute with
$S$, and every element of $C$ commutes with $S$ and the abelian
group $C$. Thus $Z(N)=C$ inside $G$.

## Finite fields and Lean entry points

[pcc:unverified] For $Q=|K|$, the center has order $(Q-1)^2$ and the
normalizer has order $6(Q-1)^2$. At $Q=2$ we have $C=1$ and $N=S$.
In characteristic three substitute $Q=3^n$ for $n>0$. In particular
$Q=3$ gives orders $4$ and $24$. All statements assume $S$ exists.

| Source | Statements |
| --- | --- |
| [SixCentralizer](SixCentralizer.lean) | `six_intersection`, `six_central_map` |
| [InnerSixAction](InnerSixAction.lean) | `internal_reflection`, `inner_six` |
| [SixDirectProduct](SixDirectProduct.lean) | `normalProduct`, `normalSplit`, `normal_factor_unique` |
| [SixCenterStructure](SixCenterStructure.lean) | `sixCentralUnits`, `normalStructure`, `normal_center_map` |
| [SixCenterCounts](SixCenterCounts.lean) | `six_center_size`, `six_binary_split`, `six_char_three_split` |

## Independent verification

[pcc:unverified] The [Rust check](normalizer_splitting.rs) enumerates
basis images for all 30 vertex subgroups over fields of orders
2, 3, 4, 5, 7 and 9. Across these cases it finds 3,920 subgroups
in 90 conjugacy classes. For one representative per class it
computes the setwise stabilizer by conjugating all six elements.
Every pointwise stabilizer lies in the setwise stabilizer. Within
that set the program separately tests commutation with the subgroup
and with the entire normalizer. Both sets must equal the predicted
two-parameter diagonal set obtained from the stationary vertex.

[pcc:unverified] The `central` column sums centralizer sizes over
representatives and `products` counts the products tested. Each
product must be new within its representative and the resulting
set must equal the computed normalizer. All 14,700 products passed.
Rust 1.78.0 and 1.100.1 produced identical output.

```text
Q=2 distinct=8 orbits=5 maps=143 lifts=32 separate=16 eligible=16 inverters=48 incidences=16 central=5 products=30
Q=3 distinct=128 orbits=20 maps=2288 lifts=128 separate=64 eligible=64 inverters=768 incidences=256 central=80 products=480
Q=4 distinct=72 orbits=5 maps=11583 lifts=864 separate=432 eligible=144 inverters=432 incidences=144 central=45 products=270
Q=5 distinct=512 orbits=20 maps=36608 lifts=512 separate=256 eligible=256 inverters=3072 incidences=1024 central=320 products=1920
Q=7 distinct=1152 orbits=20 maps=185328 lifts=3456 separate=1728 eligible=576 inverters=6912 incidences=2304 central=720 products=4320
Q=9 distinct=2048 orbits=20 maps=585728 lifts=2048 separate=1024 eligible=1024 inverters=12288 incidences=4096 central=1280 products=7680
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
sha256sum SixCentralizer.lean InnerSixAction.lean SixDirectProduct.lean SixCenterStructure.lean SixCenterCounts.lean normalizer_splitting.rs SixExhaustion.lean ReverserSigns.lean SixNormalizers.lean
rustc -O --edition 2021 -D warnings normalizer_splitting.rs -o "$build/normalizer_splitting"
"$build/normalizer_splitting"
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
    SixCentralizer InnerSixAction SixDirectProduct SixCenterStructure SixCenterCounts
do
  lake env lean -R "$study" -o "$build/$module.olean" "$study/$module.lean"
done
lake env leanchecker -v SixCentralizer InnerSixAction SixDirectProduct SixCenterStructure SixCenterCounts
```

<details>
<summary>Source digests, axiom reports and kernel replay</summary>

```text
b062bbaa88b2bff849a357f3651b709d02d69ff5b463fa24fb37ead6fef41e3f  SixCentralizer.lean
19805e311bbf2e6f126c87e086fab20049d45948415872acea4f1dda87465b90  InnerSixAction.lean
230f5f8b690dcbfcf2e0bb65291116c20882afc4f592676e009056900887d143  SixDirectProduct.lean
44670779f028a7aec8fe78595f2fa4005a5e9062ac2146e1616fcd3df01fc7ad  SixCenterStructure.lean
4a1885aa813487e3eaefbd24d66c4e3102498e6b76a89d8eacc5f37ed6392482  SixCenterCounts.lean
f7ad6757e3c18deb25c2cfdeec65befdba9a3f478fdcdd1060c125364a07534e  normalizer_splitting.rs
82483eae67d23e4109d77fd1612ab3f978b8cefbf535c7e38709c9de6f4bdf27  SixExhaustion.lean
bb2adf8890fa29135e9e02433e9c7c2ac83e1f7eb72ec3b51819c6bbc6c13706  ReverserSigns.lean
52680a05cbf542b9c200077c1c11020f727484878c8002ed16609b1d425e75b5  SixNormalizers.lean

'ChebyshevLocal.Effective.six_central_iff' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.commuting_power_trivial' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.six_intersection' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.project_inverter' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.six_central_kernel' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.fixed_central_iff' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.six_central_map' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.internal_reflection' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.match_central' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.inner_six' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.normalProduct' depends on axioms: [propext, Quot.sound]
'ChebyshevLocal.Effective.normalSplit' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.sixDihedral' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.normal_product_bijective' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.normal_factor_unique' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.fixedCycleUnits' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.sixCentralUnits' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.normalStructure' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.normal_center_iff' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.normal_center_map' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.six_central_size' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.six_center_size' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.six_binary_split' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.six_char_three_split' depends on axioms: [propext, Classical.choice, Quot.sound]
replaying SixCenterCounts
replaying SixCenterStructure
replaying SixDirectProduct
replaying InnerSixAction
replaying SixCentralizer
```

</details>
