# The semidirect product for whole joins

Fix a subgroup $H\le S_4$, a three-cycle $h$ conjugate in $H$ to
its inverse, and a finite field $K$ of order $Q\ge5$. Write $\Gamma_h$
for the [graph of joins](JoinAdjacency.md) above $\langle h\rangle$.
Let $T$ be the group of product-one triples of units under coordinatewise
multiplication, and put $L=S_3\times\operatorname{Aut}(K^\times)$.
The [classification](JoinAutomorphisms.md) gives a bijection with
parameters. The group structure is

$$
\operatorname{Aut}(\Gamma_h)\cong T\rtimes_\rho L,\qquad
(\rho(\sigma,\psi)u)_j=\psi(u_{\sigma^{-1}(j)}).
$$

In this action $\psi$ is a multiplicative automorphism. The field
addition plays no role in the definition of $\rho$.

## Composition and the indexing convention

Use $w$ for the bijection from oriented lifts to $T$. For each
$g=(\sigma,\psi)\in L$, reindexing and applying $\psi$ preserve
the product-one condition. Each $\rho(g)$ preserves multiplication,
has inverse $\rho(g^{-1})$, and satisfies
$\rho(gf)=\rho(g)\rho(f)$ by evaluating at each output position.

The earlier formula $w_{\sigma(i)}(e x)=a_i\psi(w_i(x))$ labels
the multiplier by the input position. Put $t_j=a_{\sigma^{-1}(j)}$
to label it by the output position instead. The inverse change is
$a_i=t_{\sigma(i)}$. The automorphism $E(t,g)$ now acts by

$$
w(E(t,g)x)=t\,\rho(g)w(x).
$$

Applying $E(u,f)$ first and $E(t,g)$ second gives
$t\,\rho(g)u\,\rho(gf)w(x)$. Thus the bijection respects the
semidirect product law

$$
(t,g)(u,f)=(t\,\rho(g)u,gf).
$$

## Translations and the vertex stabilizer

Let $S_t=E(t,1)$ and $F_g=E(1,g)$. Every automorphism has a unique
factorization $S_t F_g$, with the rightmost factor acting first.
The translations are the kernel of the projection onto $L$ and
therefore form a normal subgroup. Conjugation is given by
$F_g S_t F_g^{-1}=S_{\rho(g)t}$.

For vertices $x,y$, the unique translation taking $x$ to $y$ has
$t=w(y)w(x)^{-1}$. In particular the translations act sharply
transitively. Write $o=w^{-1}(1)$ for the all-ones vertex.
Since $w(E(t,g)o)=t$, an automorphism fixes $o$ if and only if
it lies in the image of $g\mapsto F_g$. Both embeddings are
injective. The subgroup orders are therefore

$$
|\{S_t:t\in T\}|=(Q-1)^2,\qquad
|\operatorname{Stab}(o)|=6\varphi(Q-1).
$$

The first count uses the two freely chosen weights. The second uses
cyclicity of the units and the number of generators of a cyclic group.

| Lean module | Main results |
| --- | --- |
| [TripleAction](TripleAction.lean) | `tripleAction`, `triple_action_apply`, `splitParameters` |
| [SplitAction](SplitAction.lean) | `joinSplitEquiv`, `join_split_weights`, `join_shift_normal`, `join_conjugation` |
| [JoinComplements](JoinComplements.lean) | `join_complement`, `join_shift_order`, `join_fix_order` |
| [JoinStabilizer](JoinStabilizer.lean) | `shift_sharply_transitive`, `origin_image`, `join_fix_iff` |

## Independent graph checks

The [Rust verifier](join_semidirect.rs) extends the
[incidence enumeration](join_automorphisms.rs). For each component,
the search enumerates graph permutations from the recovered lines.
It filters these permutations by their value at $o$, compares the
resulting stabilizer with the coordinate permutations and common
unit powers, and checks closure under composition.

The verifier constructs translations directly from the weight chart.
It checks membership among the observed permutations and the full
translation multiplication table. For each source vertex the images
under all translations must exhaust the vertex set exactly once.
For each observed stabilizer element $g$ and translation indexed
by the vertex $a$, the verifier checks $g S_a=S_{g(a)}g$ as an
equality of permutations. It also requires every product $S_a g$
to be distinct and compares the product set to the complete
incidence enumeration.

[pcc:unverified] Rust 1.78.0 and 1.100.1 agreed across 24 graphs.
The table gives counts **per graph**. The raw output below sums
over eight graphs per field. The run checked 17,280 conjugation
identities, using 928 translations and 384 stabilizer elements
in total. Fields of order below five skip these checks.

| Field order | Translations | Stabilizer order | Distinct products |
| ---: | ---: | ---: | ---: |
| 5 | 16 | 12 | 192 |
| 7 | 36 | 12 | 432 |
| 9 | 64 | 24 | 1,536 |

```text
Q=2 distinct=8 orbits=5 maps=143 lifts=32 separate=16 eligible=16 inverters=48 incidences=16 central=5 products=30 normalizers=8 commutators=180 twists=48 pairs=0 intermediate=16 flags=0 point_pairs=0 line_pairs=0 complements=0 autos=0 images=0 kernels=0 ambient=48 stable=30 classes=10 conjugates=16 checks=96 same_only=0 same_extra=0 different_only=0 different_extra=6 triple_checks=0 joint=0 pairwise_only=0 line_extensions=0 exceptional=0 projections=8 singletons=8 lines=0 sign_cliques=0 max_triangles=0 largest=8 candidates=0 false_hits=0 directions=0 line_tests=0 block_line=0 graph_autos=0 translations=0 stabilizers=0 conjugations=0
Q=3 distinct=128 orbits=20 maps=2288 lifts=128 separate=64 eligible=64 inverters=768 incidences=256 central=80 products=480 normalizers=32 commutators=11520 twists=3072 pairs=192 intermediate=512 flags=672 point_pairs=672 line_pairs=672 complements=96 autos=768 images=192 kernels=128 ambient=768 stable=120 classes=80 conjugates=512 checks=12288 same_only=0 same_extra=48 different_only=0 different_extra=96 triple_checks=32 joint=0 pairwise_only=32 line_extensions=0 exceptional=32 projections=8 singletons=0 lines=0 sign_cliques=8 max_triangles=0 largest=8 candidates=0 false_hits=0 directions=0 line_tests=0 block_line=0 graph_autos=0 translations=0 stabilizers=0 conjugations=0
Q=4 distinct=72 orbits=5 maps=11583 lifts=864 separate=432 eligible=144 inverters=432 incidences=144 central=45 products=270 normalizers=72 commutators=14580 twists=432 pairs=0 intermediate=144 flags=0 point_pairs=0 line_pairs=0 complements=0 autos=0 images=0 kernels=0 ambient=3888 stable=270 classes=10 conjugates=144 checks=7776 same_only=72 same_extra=216 different_only=324 different_extra=162 triple_checks=672 joint=72 pairwise_only=144 line_extensions=0 exceptional=0 projections=8 singletons=0 lines=72 sign_cliques=0 max_triangles=144 largest=216 candidates=216 false_hits=144 directions=0 line_tests=0 block_line=0 graph_autos=0 translations=0 stabilizers=0 conjugations=0
Q=5 distinct=512 orbits=20 maps=36608 lifts=512 separate=256 eligible=256 inverters=3072 incidences=1024 central=320 products=1920 normalizers=128 commutators=184320 twists=12288 pairs=768 intermediate=2048 flags=2688 point_pairs=2688 line_pairs=2688 complements=384 autos=3072 images=768 kernels=512 ambient=12288 stable=480 classes=80 conjugates=2048 checks=196608 same_only=384 same_extra=576 different_only=768 different_extra=768 triple_checks=4480 joint=384 pairwise_only=384 line_extensions=384 exceptional=128 projections=8 singletons=0 lines=96 sign_cliques=32 max_triangles=256 largest=128 candidates=96 false_hits=0 directions=24 line_tests=1152 block_line=384 graph_autos=1536 translations=128 stabilizers=96 conjugations=1536
Q=7 distinct=1152 orbits=20 maps=185328 lifts=3456 separate=1728 eligible=576 inverters=6912 incidences=2304 central=720 products=4320 normalizers=288 commutators=933120 twists=27648 pairs=1728 intermediate=4608 flags=6048 point_pairs=6048 line_pairs=6048 complements=864 autos=6912 images=1728 kernels=1152 ambient=62208 stable=1080 classes=80 conjugates=4608 checks=995328 same_only=2880 same_extra=2160 different_only=5184 different_extra=2592 triple_checks=57120 joint=2880 pairwise_only=1440 line_extensions=8640 exceptional=288 projections=8 singletons=0 lines=144 sign_cliques=72 max_triangles=1152 largest=144 candidates=144 false_hits=0 directions=24 line_tests=2592 block_line=1296 graph_autos=3456 translations=288 stabilizers=96 conjugations=3456
Q=9 distinct=2048 orbits=20 maps=585728 lifts=2048 separate=1024 eligible=1024 inverters=12288 incidences=4096 central=1280 products=7680 normalizers=512 commutators=2949120 twists=49152 pairs=3072 intermediate=8192 flags=10752 point_pairs=10752 line_pairs=10752 complements=1536 autos=12288 images=3072 kernels=2048 ambient=196608 stable=1920 classes=80 conjugates=8192 checks=3145728 same_only=10752 same_extra=5376 different_only=18432 different_extra=6144 triple_checks=333312 joint=10752 pairwise_only=3584 line_extensions=53760 exceptional=512 projections=8 singletons=0 lines=192 sign_cliques=128 max_triangles=3072 largest=192 candidates=192 false_hits=0 directions=24 line_tests=4608 block_line=3072 graph_autos=12288 translations=512 stabilizers=192 conjugations=12288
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
sha256sum TripleAction.lean SplitAction.lean JoinComplements.lean JoinStabilizer.lean join_semidirect.rs JoinAutomorphisms.lean JoinParameters.lean ProductTriples.lean
rustc -O --edition 2021 -D warnings join_semidirect.rs -o "$build/join_semidirect"
"$build/join_semidirect"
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
    LiftPairs LiftRatios LiftSwaps LiftAdjacency LiftNeighbors LiftDegrees LiftJoins \
    TripleAxes TripleInverters TripleOrders NeighborCrossings NeighborLines NeighborCounts SmallJoinGraphs \
    TriangleLines TriangleFrames TriangleRatios TriangleCriterion TriangleSigns TriangleThree ExtensionCounts SmallExtensions \
    JoinCliques MaximalJoins MaximalLines SignCliques CliqueNumbers MaximumJoins \
    FrameOrdering TriangleLabels RigidCounts SignBlockCounts CoordinateLineCounts CliqueTotals CliqueTies \
    LineIntersections LineSigns IntrinsicLines JoinGraphMaps DirectionMaps WeightActions \
    ProductTriples CompatibleLines JoinParameters JoinAutomorphisms \
    TripleAction SplitAction JoinComplements JoinStabilizer
do
  lake env lean -R "$study" -o "$build/$module.olean" "$study/$module.lean"
done
lake env leanchecker -v TripleAction SplitAction JoinComplements JoinStabilizer
```

<details>
<summary>Source digests, axiom reports and kernel replay</summary>

```text
409fb35be26acb1d87b7c417edcdbeffc812a2cfe19f843156b1d0e00501aaa8  TripleAction.lean
f4f605de530a4e63752ffe690ba7889c79801b5ec98303fe44fa79b4908ce88c  SplitAction.lean
a076418ebda063ee1172a4333f40ed186cfaee6c86434bd96e1be3545c3805b7  JoinComplements.lean
2509570a066e61f09cdbbdae2d434d97422cf6217619dcb32696aad550c7c594  JoinStabilizer.lean
ad472bc9bfd2651da46f1511894a586810882ffe858d4e89526d4457ef96f54c  join_semidirect.rs
dc84888bc638cec50028fca002becd4df22576a465f3ae7a8053463bf4d1bad9  JoinAutomorphisms.lean
f6dd89baca0b2c4e8a1d70424b11b63c5d34630282c4eacedc368d437c54b800  JoinParameters.lean
2a044c5830fa382d8e14f2dbf0bf87ebb612b4b491e94f0c46c2d53122cedda0  ProductTriples.lean

'ChebyshevLocal.Effective.triple_map_one' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.triple_map_comp' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.triple_map_mul' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.triple_action_apply' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.split_weights' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.split_mul' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.join_split_weights' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.join_shift_injective' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.join_fix_injective' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.join_shift_normal' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.join_conjugation' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.join_factorization' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.join_complement' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.join_shift_order' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.join_fix_order' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.shift_weights' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.shift_sharply_transitive' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.origin_weights' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.origin_image' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.join_fix_iff' depends on axioms: [propext, Classical.choice, Quot.sound]
replaying JoinStabilizer
replaying JoinComplements
replaying SplitAction
replaying TripleAction
```

</details>
