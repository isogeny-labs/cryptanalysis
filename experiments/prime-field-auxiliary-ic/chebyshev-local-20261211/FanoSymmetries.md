# Symmetries preserving the abelian line

Work in the [subgroup Fano plane](FanoIncidence.md) over any field
$K$ of characteristic different from two, with $H\le S_4$.
Fix a nonabelian group $S$ of order six containing an order-three
lift $x$ of a vertex three-cycle. Write $R=\langle x\rangle$,
$J$ for the [full join](NormalizerJoins.md) and $N=N_G(S)$.

The type-preserving incidence group acts as the full symmetric group
on the four nonabelian points. Its action on the three cyclic points
is onto their symmetric group, with Klein four-group kernel.
Conjugation by any ambient element stabilizing $J$
fixes every subgroup in $[R,J]$ setwise. Such conjugation can still
move individual group elements.

| Action | Image | Kernel |
| --- | --- | --- |
| Incidence symmetries on the nonabelian points | $S_4$ | Trivial |
| Incidence symmetries on the cyclic points | $S_3$ | $V_4$ |
| Ambient normalizer of $J$ on the interval | Trivial | $N$ |

## Incidence automorphisms

The Lean subgroup `planeAut` consists of triples of permutations of
the nonabelian points, the cyclic points and all lines. It requires
the abelian line to be fixed and the two point-line inclusion
relations to be preserved in both directions. The first point sort
is `ThroughSix`, the actual nonabelian subgroups containing $x$.
The second is the set of points on the abelian line. These are
disjoint and exhaust the points by the [interval classification](FiberInterval.md).
Preserving the abelian line therefore forces this partition.

For a pair $P$ of nonabelian points let $L_P$ be its join. The
correspondence $P\mapsto L_P$ identifies unordered pairs with all
lines except the abelian line. Write $d(P)$ for the intersection
of $L_P$ with that line. Every cyclic point occurs as a direction.
For distinct pairs the directions coincide exactly when the pairs
are disjoint.

Given a permutation $\sigma$ of the four nonabelian points, send
$L_P$ to $L_{\sigma P}$, fix the abelian line and send $d(P)$ to
$d(\sigma P)$. Disjointness is invariant, so the direction action
is well defined. The inverse comes from $\sigma^{-1}$. A nonabelian
point lies on $L_P$ just when it belongs to $P$. A cyclic point
lies on $L_P$ just when it equals $d(P)$. These tests verify the
inclusion equivalences and force both actions uniquely. Restriction
is a homomorphism with a unique lift for each permutation, giving
the group isomorphism `affineIso`.

## The Klein kernel

Fix a nonabelian point $A$. Two elements of the direction kernel
agreeing at $A$ agree everywhere. Indeed the two images of each
pair containing $A$ have the same direction and a common point,
so are equal. The other endpoint is then determined. Evaluation
at $A$ thus bounds the kernel order by four.

[pcc:unverified] The group has order $24$ and the cyclic action
has image of order at most $6$. The kernel and image orders multiply
to $24$, forcing orders $4$ and $6$. Thus every permutation of the cyclic points
lifts. For a kernel element $g$ moving $A$, the pair
$\{A,gA\}$ and its image meet at $gA$ and share their direction.
They coincide, forcing $g^2 A=A$. This holds for fixed points as
well. The kernel has exponent two and satisfies Mathlib's
`IsKleinFour` predicate.

## Ambient conjugation

The ambient proof works in every characteristic. From
$S\le J\le N$ and $[N,N]=R$ we have $[J,J]\le R$. A reflection
$z\in S$ has $[z,x]=x$, giving equality. Hence every normalizer
of $J$ preserves $R$ and belongs to $N_G(R)=N$. For each subgroup
$R\le T\le J$, the containment $[N,T]\le [N,N]=R\le T$ gives
$N\le N_G(T)$. In particular $N_G(J)=N$, and its action on every
interval member is trivial.

## Lean entry points

| Source | Statements |
| --- | --- |
| [FanoPairAction](FanoPairAction.lean) | `direction_onto`, `direction_transport` |
| [FanoExtensions](FanoExtensions.lean) | `movingLineEquiv`, `extendLines`, `extendDirections` |
| [FanoAutomorphisms](FanoAutomorphisms.lean) | `planeAut`, `extendAffine` |
| [FanoRestriction](FanoRestriction.lean) | `aut_on_pair`, `aut_on_direction`, `affineIso`, `plane_aut_count` |
| [FanoKernel](FanoKernel.lean) | `kernel_eval_injective`, `kernel_square` |
| [FanoKlein](FanoKlein.lean) | `cyclic_orders`, `cyclic_surjective`, `direction_klein` |
| [FanoAmbient](FanoAmbient.lean) | `join_derived`, `full_join_normalizer`, `ambient_fixes_interval` |

## Independent enumeration

[pcc:unverified] The [Rust verifier](fano_symmetries.rs) enumerates
basis-image sets over all 30 vertex subgroups for field sizes
2, 3, 4, 5, 7 and 9. For each of 960 nondegenerate planes it tries
all $24\cdot6$ type-preserving point permutations and retains those
carrying every line to a line. The seven incidence sets are distinct,
so each accepted point permutation determines a unique line action.
The program checks uniqueness on restriction, image size, kernel
closure, squares and absence of fixed points for nonidentity kernel
elements. The `autos`, `images` and `kernels` totals count occurrences
across planes. In characteristic two these columns are zero because
there is no Fano plane.

[pcc:unverified] Separately, for the first interval in each nonempty
field and vertex-subgroup case, including characteristic two, the
program tests every ambient map for setwise stabilization of the
full join. It compares that test with stabilization of one fiber
member and checks every intermediate subgroup under each stabilizer.
The `ambient` column totals 275,808 maps tested and `stable` totals
3,900 stabilizing maps. Rust 1.78.0 and 1.100.1 agreed.

```text
Q=2 distinct=8 orbits=5 maps=143 lifts=32 separate=16 eligible=16 inverters=48 incidences=16 central=5 products=30 normalizers=8 commutators=180 twists=48 pairs=0 intermediate=16 flags=0 point_pairs=0 line_pairs=0 complements=0 autos=0 images=0 kernels=0 ambient=48 stable=30
Q=3 distinct=128 orbits=20 maps=2288 lifts=128 separate=64 eligible=64 inverters=768 incidences=256 central=80 products=480 normalizers=32 commutators=11520 twists=3072 pairs=192 intermediate=512 flags=672 point_pairs=672 line_pairs=672 complements=96 autos=768 images=192 kernels=128 ambient=768 stable=120
Q=4 distinct=72 orbits=5 maps=11583 lifts=864 separate=432 eligible=144 inverters=432 incidences=144 central=45 products=270 normalizers=72 commutators=14580 twists=432 pairs=0 intermediate=144 flags=0 point_pairs=0 line_pairs=0 complements=0 autos=0 images=0 kernels=0 ambient=3888 stable=270
Q=5 distinct=512 orbits=20 maps=36608 lifts=512 separate=256 eligible=256 inverters=3072 incidences=1024 central=320 products=1920 normalizers=128 commutators=184320 twists=12288 pairs=768 intermediate=2048 flags=2688 point_pairs=2688 line_pairs=2688 complements=384 autos=3072 images=768 kernels=512 ambient=12288 stable=480
Q=7 distinct=1152 orbits=20 maps=185328 lifts=3456 separate=1728 eligible=576 inverters=6912 incidences=2304 central=720 products=4320 normalizers=288 commutators=933120 twists=27648 pairs=1728 intermediate=4608 flags=6048 point_pairs=6048 line_pairs=6048 complements=864 autos=6912 images=1728 kernels=1152 ambient=62208 stable=1080
Q=9 distinct=2048 orbits=20 maps=585728 lifts=2048 separate=1024 eligible=1024 inverters=12288 incidences=4096 central=1280 products=7680 normalizers=512 commutators=2949120 twists=49152 pairs=3072 intermediate=8192 flags=10752 point_pairs=10752 line_pairs=10752 complements=1536 autos=12288 images=3072 kernels=2048 ambient=196608 stable=1920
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
sha256sum FanoPairAction.lean FanoExtensions.lean FanoAutomorphisms.lean FanoRestriction.lean FanoKernel.lean FanoKlein.lean FanoAmbient.lean fano_symmetries.rs FanoDirections.lean FanoLines.lean NormalizerTower.lean
rustc -O --edition 2021 -D warnings fano_symmetries.rs -o "$build/fano_symmetries"
"$build/fano_symmetries"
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
    FanoPairAction FanoExtensions FanoAutomorphisms FanoRestriction FanoKernel FanoKlein FanoAmbient
do
  lake env lean -R "$study" -o "$build/$module.olean" "$study/$module.lean"
done
lake env leanchecker -v FanoPairAction FanoExtensions FanoAutomorphisms FanoRestriction FanoKernel FanoKlein FanoAmbient
```

<details>
<summary>Source digests, axiom reports and kernel replay</summary>

```text
b5539fc24de11ec51f7872ea4ad43ddc36539fc939302f016d48f1969acf2ebb  FanoPairAction.lean
90bb762106252349cbec78c16f31628c6b89eea47d09d07ea203609a9f356f9e  FanoExtensions.lean
7a0bc105cef23340d72520ecbdb779406fc2819525aeffe6b97d3d7aee0a00c1  FanoAutomorphisms.lean
7de5a5d5db40fc2f95c030b8fd23f927223c26c79dbf3af2c7c94ef8f50d92af  FanoRestriction.lean
054cb103661835af6fcf34165f0505de95ad584cef16daaeb6bf76d7c3eaf28a  FanoKernel.lean
fe1601b94212ffb4d7bea097ba650c2501b717e0a38ad4d68ec82593ebed654a  FanoKlein.lean
f675654e28083b0106f9ba749fb7bf10e743ccb898c831bd169a34aba901176c  FanoAmbient.lean
0ba501b93f666dd0cd30f7b31e489a44f0efd395e6501f06cfa2100ac20c2872  fano_symmetries.rs
e2cdab3b66b88d00d6292a1def6658780d5f3e75d512e15778da7c63413d18d5  FanoDirections.lean
67d2d5461a817f00c5b1b6d36600b31cd4e5b234780047a8bed0db404ca4a483  FanoLines.lean
62b139e129c24f28bea4f32a77a30bc197baf4314668075385e466cf1837dd11  NormalizerTower.lean

'ChebyshevLocal.Effective.pairPerm' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.pairDirection' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.move_pair_mem' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.move_pair_one' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.move_pair_mul' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.move_disjoint' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.direction_incidence' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.direction_onto' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.direction_transport' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.extendLines' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.extendDirections' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.line_cases' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.extend_fixed' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.extend_moving' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.push_direction_apply' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.planeAut' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.extendAffine' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.affineIso' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.cyclicRestriction' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.aut_on_pair' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.aut_on_direction' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.affine_bijective' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.plane_aut_count' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.cyclic_perm_count' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.kernel_direction' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.kernel_overlap' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.kernel_eval_injective' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.kernel_square' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.cyclic_orders' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.cyclic_surjective' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.direction_klein' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.join_le_original_normalizer' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.original_normalizes_interval' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.join_derived' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.full_join_normalizer' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.ambient_fixes_interval' depends on axioms: [propext, Classical.choice, Quot.sound]
replaying FanoAmbient
replaying FanoKlein
replaying FanoKernel
replaying FanoRestriction
replaying FanoAutomorphisms
replaying FanoExtensions
replaying FanoPairAction
```

</details>
