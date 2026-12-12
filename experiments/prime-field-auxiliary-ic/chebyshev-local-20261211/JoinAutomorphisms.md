# Automorphisms of the graph of joins

Fix a finite field $K$ of order $Q\ge5$, a subgroup $H\le S_4$
and a three-cycle $h$ conjugate to its inverse in $H$. Take the
[graph of whole joins](JoinAdjacency.md) above $\langle h\rangle$.
The vertices are oriented lifts, and distinct vertices are adjacent
when they have a common inverting involution.

**Classification.** Every graph automorphism $e$ has a unique description

$$
w_{\sigma(i)}(e x)=a_i\,\psi(w_i(x)).
$$

Here $\sigma$ permutes the three directions, the units $a_i$ have
product one and $\psi$ is any automorphism of the multiplicative
group $K^\times$. Every such choice works. The indexing of $a_i$
uses the input direction. No additivity condition is imposed on $\psi$.

## Why the three maps agree after normalization

The weights identify the vertices with
$T=\{(r,s,t)\in(K^\times)^3:rst=1\}$. Any two specified weights
determine a vertex and the product condition forces the last weight.
By [intrinsic recognition](IntrinsicLines.md) an automorphism gives
a unique direction permutation and three permutations $v_i$ of the
unit group. In these coordinates the output at $\sigma(i)$ is
$v_i(w_i(x))$. Consequently

$$
v_0(r)v_1(s)v_2(t)=1\quad\text{whenever }rst=1.
$$

Set $a_i=v_i(1)$. Evaluating on the all-ones vertex gives $a\in T$.
The normalized maps $u_i(b)=a_i^{-1}v_i(b)$ fix one and satisfy
the same identity. The following substitutions determine them.

* Compare $(b,1,b^{-1})$ and $(1,b,b^{-1})$. Cancelling
  $u_2(b^{-1})$ gives $u_0(b)=u_1(b)$.
* Compare $(r,s,(rs)^{-1})$ and $(rs,1,(rs)^{-1})$. Cancelling the
  last factor gives $u_0(rs)=u_0(r)u_0(s)$. Since $u_0$ is a
  permutation it is a multiplicative automorphism $\psi$.
* Substitute $(b^{-1},1,b)$. Then $\psi(b)^{-1}u_2(b)=1$,
  so $u_2=\psi$ as well.

Thus $v_i(b)=a_i\psi(b)$. The values at one recover $a$, after
which cancellation recovers $\psi$ uniquely.

## Converse and count

Given the parameters, form the output triple by evaluating the
formula at $i=\sigma^{-1}(j)$ for each output position $j$.
Reindexing its product gives $(\prod_i a_i)\psi(\prod_i w_i(x))=1$.
Pull back along the weight chart. Equality of two outputs implies
equality of each input weight by cancellation and injectivity of
$\psi$. The resulting injection of the finite vertex set is bijective.
It preserves and reflects equality in corresponding coordinates,
hence preserves and reflects adjacency.

The two constructions give a bijection. There are six direction
permutations and $(Q-1)^2$ choices of $a$. The cyclic group
$K^\times$ has $\varphi(Q-1)$ automorphisms, one per possible
image of a generator. Therefore

$$
|\operatorname{Aut}(\Gamma_h)|=6(Q-1)^2\varphi(Q-1).
$$

This counts graph automorphisms above a fixed projected group.
It does not assume that they extend to the ambient group.

| Lean module | Main results |
| --- | --- |
| [ProductTriples](ProductTriples.lean) | `vertex_weights_bijective`, `product_triples_card` |
| [CompatibleLines](CompatibleLines.lean) | `line_compatibility`, `common_mul_aut`, `compatible_form` |
| [JoinParameters](JoinParameters.lean) | `unique_join_parameters`, `parameter_vertex_weight`, `parameter_vertex_injective` |
| [JoinAutomorphisms](JoinAutomorphisms.lean) | `parameter_bijective`, `joinAutEquiv`, `join_automorphism_order` |

## Independent enumeration

[pcc:unverified] The [Rust verifier](join_automorphisms.rs) extends
the [line recognition tests](intrinsic_lines.rs). The incidence
search uses only the vertices and parallel classes recovered from
the basis-image graph. It tries all six permutations of the classes.
For each unassigned line it branches over unused images in the
required class. Every pair of assigned lines in different classes
forces the image of the third line through their intersection.
The search propagates these requirements until stable, rejecting
conflicts. Every graph automorphism must satisfy each forced
assignment, so these rejections preserve completeness.

Each completed assignment gives vertex images via the incident
lines. The verifier checks bijectivity and every adjacency and
nonadjacency directly. A separate enumeration on weight triples
uses all coordinate permutations, product-one multipliers and
bijective powers on the units. It rejects duplicate permutations
on either side and compares the full sets of vertex permutations.

[pcc:unverified] Rust 1.78.0 and 1.100.1 agreed on all 17,280
permutations across 24 graphs. The field of order five includes
the tie with sign cliques in the [maximum clique test](MaximalCliques.md).
The order-nine field checks a nonprime field. For $Q<5$ the
`graph_autos` column is zero because the search is skipped.

| Field order | Graphs | Automorphisms per graph | Total |
| ---: | ---: | ---: | ---: |
| 5 | 8 | 192 | 1,536 |
| 7 | 8 | 432 | 3,456 |
| 9 | 8 | 1,536 | 12,288 |

```text
Q=2 distinct=8 orbits=5 maps=143 lifts=32 separate=16 eligible=16 inverters=48 incidences=16 central=5 products=30 normalizers=8 commutators=180 twists=48 pairs=0 intermediate=16 flags=0 point_pairs=0 line_pairs=0 complements=0 autos=0 images=0 kernels=0 ambient=48 stable=30 classes=10 conjugates=16 checks=96 same_only=0 same_extra=0 different_only=0 different_extra=6 triple_checks=0 joint=0 pairwise_only=0 line_extensions=0 exceptional=0 projections=8 singletons=8 lines=0 sign_cliques=0 max_triangles=0 largest=8 candidates=0 false_hits=0 directions=0 line_tests=0 block_line=0 graph_autos=0
Q=3 distinct=128 orbits=20 maps=2288 lifts=128 separate=64 eligible=64 inverters=768 incidences=256 central=80 products=480 normalizers=32 commutators=11520 twists=3072 pairs=192 intermediate=512 flags=672 point_pairs=672 line_pairs=672 complements=96 autos=768 images=192 kernels=128 ambient=768 stable=120 classes=80 conjugates=512 checks=12288 same_only=0 same_extra=48 different_only=0 different_extra=96 triple_checks=32 joint=0 pairwise_only=32 line_extensions=0 exceptional=32 projections=8 singletons=0 lines=0 sign_cliques=8 max_triangles=0 largest=8 candidates=0 false_hits=0 directions=0 line_tests=0 block_line=0 graph_autos=0
Q=4 distinct=72 orbits=5 maps=11583 lifts=864 separate=432 eligible=144 inverters=432 incidences=144 central=45 products=270 normalizers=72 commutators=14580 twists=432 pairs=0 intermediate=144 flags=0 point_pairs=0 line_pairs=0 complements=0 autos=0 images=0 kernels=0 ambient=3888 stable=270 classes=10 conjugates=144 checks=7776 same_only=72 same_extra=216 different_only=324 different_extra=162 triple_checks=672 joint=72 pairwise_only=144 line_extensions=0 exceptional=0 projections=8 singletons=0 lines=72 sign_cliques=0 max_triangles=144 largest=216 candidates=216 false_hits=144 directions=0 line_tests=0 block_line=0 graph_autos=0
Q=5 distinct=512 orbits=20 maps=36608 lifts=512 separate=256 eligible=256 inverters=3072 incidences=1024 central=320 products=1920 normalizers=128 commutators=184320 twists=12288 pairs=768 intermediate=2048 flags=2688 point_pairs=2688 line_pairs=2688 complements=384 autos=3072 images=768 kernels=512 ambient=12288 stable=480 classes=80 conjugates=2048 checks=196608 same_only=384 same_extra=576 different_only=768 different_extra=768 triple_checks=4480 joint=384 pairwise_only=384 line_extensions=384 exceptional=128 projections=8 singletons=0 lines=96 sign_cliques=32 max_triangles=256 largest=128 candidates=96 false_hits=0 directions=24 line_tests=1152 block_line=384 graph_autos=1536
Q=7 distinct=1152 orbits=20 maps=185328 lifts=3456 separate=1728 eligible=576 inverters=6912 incidences=2304 central=720 products=4320 normalizers=288 commutators=933120 twists=27648 pairs=1728 intermediate=4608 flags=6048 point_pairs=6048 line_pairs=6048 complements=864 autos=6912 images=1728 kernels=1152 ambient=62208 stable=1080 classes=80 conjugates=4608 checks=995328 same_only=2880 same_extra=2160 different_only=5184 different_extra=2592 triple_checks=57120 joint=2880 pairwise_only=1440 line_extensions=8640 exceptional=288 projections=8 singletons=0 lines=144 sign_cliques=72 max_triangles=1152 largest=144 candidates=144 false_hits=0 directions=24 line_tests=2592 block_line=1296 graph_autos=3456
Q=9 distinct=2048 orbits=20 maps=585728 lifts=2048 separate=1024 eligible=1024 inverters=12288 incidences=4096 central=1280 products=7680 normalizers=512 commutators=2949120 twists=49152 pairs=3072 intermediate=8192 flags=10752 point_pairs=10752 line_pairs=10752 complements=1536 autos=12288 images=3072 kernels=2048 ambient=196608 stable=1920 classes=80 conjugates=8192 checks=3145728 same_only=10752 same_extra=5376 different_only=18432 different_extra=6144 triple_checks=333312 joint=10752 pairwise_only=3584 line_extensions=53760 exceptional=512 projections=8 singletons=0 lines=192 sign_cliques=128 max_triangles=3072 largest=192 candidates=192 false_hits=0 directions=24 line_tests=4608 block_line=3072 graph_autos=12288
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
sha256sum ProductTriples.lean CompatibleLines.lean JoinParameters.lean JoinAutomorphisms.lean join_automorphisms.rs WeightActions.lean DirectionMaps.lean IntrinsicLines.lean
rustc -O --edition 2021 -D warnings join_automorphisms.rs -o "$build/join_automorphisms"
"$build/join_automorphisms"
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
    ProductTriples CompatibleLines JoinParameters JoinAutomorphisms
do
  lake env lean -R "$study" -o "$build/$module.olean" "$study/$module.lean"
done
lake env leanchecker -v ProductTriples CompatibleLines JoinParameters JoinAutomorphisms
```

<details>
<summary>Source digests, axiom reports and kernel replay</summary>

```text
2a044c5830fa382d8e14f2dbf0bf87ebb612b4b491e94f0c46c2d53122cedda0  ProductTriples.lean
b8d5ae844fbef15975e219ccbd7f537caeee0c61a68990951bd9b095cac0ad20  CompatibleLines.lean
f6dd89baca0b2c4e8a1d70424b11b63c5d34630282c4eacedc368d437c54b800  JoinParameters.lean
dc84888bc638cec50028fca002becd4df22576a465f3ae7a8053463bf4d1bad9  JoinAutomorphisms.lean
4c36d60cd8de4ba90fa025d6579a97e525c0d56781f8562c9e601a485b1abdd2  join_automorphisms.rs
fb99ecc46e09da7a36f9a0fc403f9311ff2c89fe69e63a299a944b388be8db7f  WeightActions.lean
dffc7b4f83b0c3710788ed6285d1bd424c59f2a44cf1a0a6cc1f39629365fc26  DirectionMaps.lean
94a7866cd01848b25184a61365f404e393a411699f602ff90e72503a972a37fd  IntrinsicLines.lean

'ChebyshevLocal.Effective.product_triple_iff' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.weights_product' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.vertex_weights_bijective' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.weight_chart_inverse' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.product_triples_card' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.line_compatibility' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.normalized_one' depends on axioms: [propext, Quot.sound]
'ChebyshevLocal.Effective.normalized_compatible' depends on axioms: [propext, Quot.sound]
'ChebyshevLocal.Effective.common_mul_aut' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.compatible_form' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.parameter_lines_apply' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.parameter_lines_injective' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.unique_join_parameters' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.parameter_vertex_weight' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.parameter_vertex_injective' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.parameter_maps_weights' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.parameter_bijective' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.join_automorphism_order' depends on axioms: [propext, Classical.choice, Quot.sound]
replaying JoinAutomorphisms
replaying JoinParameters
replaying CompatibleLines
replaying ProductTriples
```

</details>
