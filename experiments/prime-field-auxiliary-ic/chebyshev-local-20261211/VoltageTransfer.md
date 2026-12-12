# Two-row determinants and voltage transfer

Let $K$ have order $Q\ge5$, let a three-cycle $h$ be conjugate to
its inverse in $H\le S_4$ and choose $D\le K^\times$ of order $d_0$.
Use either block family $A_D$ or $B_D$. Write $n=Q-1$,
$L=3(n-1)I-W$ for the quotient Laplacian, $G$ for its
[Green matrix](GreenMatrix.md) and $\tau>0$ for its
[common signed cofactor](LaplacianCofactors.md).

Fix distinct blocks $a,b$. Write $T_{ab}(z)$ for the determinant
after replacing row $b$ of $L$ by $e_b$ and row $a$ by an arbitrary
rational row $z$. The coordinate row $e_b$ has a one at $b$ and
zeros elsewhere. Then

$$
T_{ab}(z)=\tau\sum_c z_c(G_{ca}-G_{cb}-G_{ba}+G_{bb}).
$$

For a current entering at $a$ and leaving at $b$, any solution $v$
of $Lv=e_a-e_b$ gives the same transfer

$$
T_{ab}(e_c-e_d)=\tau(v_c-v_d)
=\tau(G_{ca}-G_{cb}-G_{da}+G_{db}).
$$

The measuring endpoints need no distinctness assumption. They may
overlap the current endpoints. If $c=d$, both sides are zero.

**Deleting rows and columns $a,b$ gives a positive determinant.**
Writing $L_{\overline{ab}}$ for the remaining principal matrix,

$$
\det L_{\overline{ab}}=T_{ab}(e_a)=\tau R_{ab}
=\tau\frac{2n+3d_0-W_{ab}}{3n^2}>0.
$$

A one-block partition has no distinct pair to test.

## Derivation

Let $A$ be $L$ with only row $b$ replaced by $e_b$. Then
$\det A=\tau$. Put $u=G(e_a-e_b)$ and $x_i=u_i-u_b$. Subtracting
a constant leaves $Lx=Lu=e_a-e_b$. The new row at $b$ gives
$x_b=0$, so $Ax=e_a$.

Multiplication by the adjugate gives
$\operatorname{adj}(A)e_a=(\det A)x$. Expansion along the
replacement row $a$ of $A$ pairs $z$ with column $a$ of this
adjugate, yielding $\tau\sum_c z_c x_c$. This gives the test-row
formula. Taking a difference of coordinate rows cancels the reference
potential. Any other solution differs by a constant because of the
[kernel theorem](LaplacianCofactors.md). Taking $z=e_a$ instead gives
$\tau(u_a-u_b)$, which is positive by the resistance law.

To relate pinning to deletion, simultaneously reorder rows and
columns so the pinned indices come first. The determinant is
unchanged, and the reordered matrix has block form

$$
\begin{pmatrix}I&0\\ C&B\end{pmatrix},
$$

where $B$ is the complementary principal submatrix. Its determinant
is $\det B$. The Lean lemma `det_pinned_rows` permits an arbitrary
set of pinned indices and also covers an empty complement.

| Lean source | Main results |
| --- | --- |
| [GroundedVoltage](GroundedVoltage.lean) | Row expansion from a solution, pinned solution and arbitrary test row |
| [PrincipalDeletion](PrincipalDeletion.lean) | Determinant after pinning a set of rows, including two pins |
| [TransferMinors](TransferMinors.lean) | Voltage transfer, coincident endpoints and positive principal deletion |
| [TransferFamilies](TransferFamilies.lean) | `small_transfer_law` and `large_transfer_law` |

## Exact matrix checks

The [verifier](voltage_transfer.py) forms the Laplacian from observed
row sums. For each matrix it computes a principal cofactor by
[fraction-free elimination](laplacian_cofactors.py) and obtains
the Green matrix by an [exact grounded solve](green_matrix.py).
For every ordered distinct pair, the cofactor times the computed
voltage drop must be a positive integer. Cross multiplication
compares this value with the expression using $n,d_0,W_{ab}$.

[pcc:unverified] For every matrix of order at most 12, the verifier
also computes actual determinants for every ordered distinct pair
by principal deletion, by pinning both coordinate rows and by using
a dense alternating test row. Then it computes a determinant for
each ordered pair of measuring endpoints, including equal ones.
The last two columns below count directly tested current pairs and
transfer quadruples. The other matrices use the grounded certificate
for each pair.

[pcc:unverified] Python 3.12.14 with Rust 1.78.0 and 1.100.1 produced
identical output. The matrix set includes 78 of order at most 12.
Orders 8 and 19 use direct weight graphs. The other field orders
use basis-image incidence. Each partition counts separately.

| Field order | Matrices | Certified pairs | Direct pairs | Transfers |
| ---: | ---: | ---: | ---: | ---: |
| 5 | 24 | 2016 | 96 | 1536 |
| 7 | 48 | 11856 | 1776 | 200688 |
| 8 | 2 | 2352 | 0 | 0 |
| 9 | 32 | 34272 | 96 | 1536 |
| 19 | 10 | 124872 | 222 | 25086 |
| **Total** | **116** | **175368** | **2190** | **228846** |

<details>
<summary>Pair and transfer counts by partition</summary>

```text
Q=19 d=1 g=1 N=324 pairs=104652 direct=0 transfers=0
Q=19 d=1 g=3 N=108 pairs=11556 direct=0 transfers=0
Q=19 d=2 g=1 N=81 pairs=6480 direct=0 transfers=0
Q=19 d=2 g=3 N=27 pairs=702 direct=0 transfers=0
Q=19 d=3 g=1 N=36 pairs=1260 direct=0 transfers=0
Q=19 d=3 g=3 N=12 pairs=132 direct=132 transfers=19008
Q=19 d=6 g=1 N=9 pairs=72 direct=72 transfers=5832
Q=19 d=6 g=3 N=3 pairs=6 direct=6 transfers=54
Q=19 d=9 g=1 N=4 pairs=12 direct=12 transfers=192
Q=19 d=18 g=1 N=1 pairs=0 direct=0 transfers=0
Q=8 d=1 g=1 N=49 pairs=2352 direct=0 transfers=0
Q=8 d=7 g=1 N=1 pairs=0 direct=0 transfers=0
Q=5 d=1 g=1 N=16 pairs=240 direct=0 transfers=0
Q=5 d=2 g=1 N=4 pairs=12 direct=12 transfers=192
Q=5 d=4 g=1 N=1 pairs=0 direct=0 transfers=0
Q=5 d=1 g=1 N=16 pairs=240 direct=0 transfers=0
Q=5 d=2 g=1 N=4 pairs=12 direct=12 transfers=192
Q=5 d=4 g=1 N=1 pairs=0 direct=0 transfers=0
Q=5 d=1 g=1 N=16 pairs=240 direct=0 transfers=0
Q=5 d=2 g=1 N=4 pairs=12 direct=12 transfers=192
Q=5 d=4 g=1 N=1 pairs=0 direct=0 transfers=0
Q=5 d=1 g=1 N=16 pairs=240 direct=0 transfers=0
Q=5 d=2 g=1 N=4 pairs=12 direct=12 transfers=192
Q=5 d=4 g=1 N=1 pairs=0 direct=0 transfers=0
Q=5 d=1 g=1 N=16 pairs=240 direct=0 transfers=0
Q=5 d=2 g=1 N=4 pairs=12 direct=12 transfers=192
Q=5 d=4 g=1 N=1 pairs=0 direct=0 transfers=0
Q=5 d=1 g=1 N=16 pairs=240 direct=0 transfers=0
Q=5 d=2 g=1 N=4 pairs=12 direct=12 transfers=192
Q=5 d=4 g=1 N=1 pairs=0 direct=0 transfers=0
Q=5 d=1 g=1 N=16 pairs=240 direct=0 transfers=0
Q=5 d=2 g=1 N=4 pairs=12 direct=12 transfers=192
Q=5 d=4 g=1 N=1 pairs=0 direct=0 transfers=0
Q=5 d=1 g=1 N=16 pairs=240 direct=0 transfers=0
Q=5 d=2 g=1 N=4 pairs=12 direct=12 transfers=192
Q=5 d=4 g=1 N=1 pairs=0 direct=0 transfers=0
Q=7 d=1 g=1 N=36 pairs=1260 direct=0 transfers=0
Q=7 d=1 g=3 N=12 pairs=132 direct=132 transfers=19008
Q=7 d=2 g=1 N=9 pairs=72 direct=72 transfers=5832
Q=7 d=2 g=3 N=3 pairs=6 direct=6 transfers=54
Q=7 d=3 g=1 N=4 pairs=12 direct=12 transfers=192
Q=7 d=6 g=1 N=1 pairs=0 direct=0 transfers=0
Q=7 d=1 g=1 N=36 pairs=1260 direct=0 transfers=0
Q=7 d=1 g=3 N=12 pairs=132 direct=132 transfers=19008
Q=7 d=2 g=1 N=9 pairs=72 direct=72 transfers=5832
Q=7 d=2 g=3 N=3 pairs=6 direct=6 transfers=54
Q=7 d=3 g=1 N=4 pairs=12 direct=12 transfers=192
Q=7 d=6 g=1 N=1 pairs=0 direct=0 transfers=0
Q=7 d=1 g=1 N=36 pairs=1260 direct=0 transfers=0
Q=7 d=1 g=3 N=12 pairs=132 direct=132 transfers=19008
Q=7 d=2 g=1 N=9 pairs=72 direct=72 transfers=5832
Q=7 d=2 g=3 N=3 pairs=6 direct=6 transfers=54
Q=7 d=3 g=1 N=4 pairs=12 direct=12 transfers=192
Q=7 d=6 g=1 N=1 pairs=0 direct=0 transfers=0
Q=7 d=1 g=1 N=36 pairs=1260 direct=0 transfers=0
Q=7 d=1 g=3 N=12 pairs=132 direct=132 transfers=19008
Q=7 d=2 g=1 N=9 pairs=72 direct=72 transfers=5832
Q=7 d=2 g=3 N=3 pairs=6 direct=6 transfers=54
Q=7 d=3 g=1 N=4 pairs=12 direct=12 transfers=192
Q=7 d=6 g=1 N=1 pairs=0 direct=0 transfers=0
Q=7 d=1 g=1 N=36 pairs=1260 direct=0 transfers=0
Q=7 d=1 g=3 N=12 pairs=132 direct=132 transfers=19008
Q=7 d=2 g=1 N=9 pairs=72 direct=72 transfers=5832
Q=7 d=2 g=3 N=3 pairs=6 direct=6 transfers=54
Q=7 d=3 g=1 N=4 pairs=12 direct=12 transfers=192
Q=7 d=6 g=1 N=1 pairs=0 direct=0 transfers=0
Q=7 d=1 g=1 N=36 pairs=1260 direct=0 transfers=0
Q=7 d=1 g=3 N=12 pairs=132 direct=132 transfers=19008
Q=7 d=2 g=1 N=9 pairs=72 direct=72 transfers=5832
Q=7 d=2 g=3 N=3 pairs=6 direct=6 transfers=54
Q=7 d=3 g=1 N=4 pairs=12 direct=12 transfers=192
Q=7 d=6 g=1 N=1 pairs=0 direct=0 transfers=0
Q=7 d=1 g=1 N=36 pairs=1260 direct=0 transfers=0
Q=7 d=1 g=3 N=12 pairs=132 direct=132 transfers=19008
Q=7 d=2 g=1 N=9 pairs=72 direct=72 transfers=5832
Q=7 d=2 g=3 N=3 pairs=6 direct=6 transfers=54
Q=7 d=3 g=1 N=4 pairs=12 direct=12 transfers=192
Q=7 d=6 g=1 N=1 pairs=0 direct=0 transfers=0
Q=7 d=1 g=1 N=36 pairs=1260 direct=0 transfers=0
Q=7 d=1 g=3 N=12 pairs=132 direct=132 transfers=19008
Q=7 d=2 g=1 N=9 pairs=72 direct=72 transfers=5832
Q=7 d=2 g=3 N=3 pairs=6 direct=6 transfers=54
Q=7 d=3 g=1 N=4 pairs=12 direct=12 transfers=192
Q=7 d=6 g=1 N=1 pairs=0 direct=0 transfers=0
Q=9 d=1 g=1 N=64 pairs=4032 direct=0 transfers=0
Q=9 d=2 g=1 N=16 pairs=240 direct=0 transfers=0
Q=9 d=4 g=1 N=4 pairs=12 direct=12 transfers=192
Q=9 d=8 g=1 N=1 pairs=0 direct=0 transfers=0
Q=9 d=1 g=1 N=64 pairs=4032 direct=0 transfers=0
Q=9 d=2 g=1 N=16 pairs=240 direct=0 transfers=0
Q=9 d=4 g=1 N=4 pairs=12 direct=12 transfers=192
Q=9 d=8 g=1 N=1 pairs=0 direct=0 transfers=0
Q=9 d=1 g=1 N=64 pairs=4032 direct=0 transfers=0
Q=9 d=2 g=1 N=16 pairs=240 direct=0 transfers=0
Q=9 d=4 g=1 N=4 pairs=12 direct=12 transfers=192
Q=9 d=8 g=1 N=1 pairs=0 direct=0 transfers=0
Q=9 d=1 g=1 N=64 pairs=4032 direct=0 transfers=0
Q=9 d=2 g=1 N=16 pairs=240 direct=0 transfers=0
Q=9 d=4 g=1 N=4 pairs=12 direct=12 transfers=192
Q=9 d=8 g=1 N=1 pairs=0 direct=0 transfers=0
Q=9 d=1 g=1 N=64 pairs=4032 direct=0 transfers=0
Q=9 d=2 g=1 N=16 pairs=240 direct=0 transfers=0
Q=9 d=4 g=1 N=4 pairs=12 direct=12 transfers=192
Q=9 d=8 g=1 N=1 pairs=0 direct=0 transfers=0
Q=9 d=1 g=1 N=64 pairs=4032 direct=0 transfers=0
Q=9 d=2 g=1 N=16 pairs=240 direct=0 transfers=0
Q=9 d=4 g=1 N=4 pairs=12 direct=12 transfers=192
Q=9 d=8 g=1 N=1 pairs=0 direct=0 transfers=0
Q=9 d=1 g=1 N=64 pairs=4032 direct=0 transfers=0
Q=9 d=2 g=1 N=16 pairs=240 direct=0 transfers=0
Q=9 d=4 g=1 N=4 pairs=12 direct=12 transfers=192
Q=9 d=8 g=1 N=1 pairs=0 direct=0 transfers=0
Q=9 d=1 g=1 N=64 pairs=4032 direct=0 transfers=0
Q=9 d=2 g=1 N=16 pairs=240 direct=0 transfers=0
Q=9 d=4 g=1 N=4 pairs=12 direct=12 transfers=192
Q=9 d=8 g=1 N=1 pairs=0 direct=0 transfers=0
matrices=116 pairs=175368 direct=2190 transfers=228846
```

</details>

## Reproduction

Use Python 3.10 or later with `rustc` on the search path. The Python
script uses only the standard library.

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
sha256sum GroundedVoltage.lean PrincipalDeletion.lean TransferMinors.lean TransferFamilies.lean voltage_transfer.py green_matrix.py laplacian_cofactors.py characteristic_polynomial.py weighted_quotient.rs GreenFamilies.lean
python3 -B voltage_transfer.py
cd "$MATHLIB_PROJECT"
lake build Mathlib.GroupTheory.SemidirectProduct Mathlib.GroupTheory.SpecificGroups.Dihedral Mathlib.GroupTheory.IndexNormal Mathlib.LinearAlgebra.Trace Mathlib.LinearAlgebra.Charpoly.ToMatrix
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
    TripleAction SplitAction JoinComplements JoinStabilizer \
    TripleBlocks BlockBounds BlockResidue VertexBlocks InvariantPartitions \
    BlockOrders BlockDivisibility PartitionSizes SizeSpectrum PrimitiveJoins \
    JoinRelations SizeArithmetic SizeClosure LatticeSizes \
    FiniteRefinements ClassCompatibility ClassIntersections \
    QuotientTuples TupleFibers TupleImageCount TupleSurjection \
    PrimeAllocations CoprimeSquares BinaryProjection ComplementPairs \
    CoordinatePowers AllocationCriteria CartesianFamilies CartesianCounts \
    LabelKernels RelabelFamilies FamilyStabilizers UnlabeledFamilies \
    LabelAction LabelFixedPoints LabelBurnside \
    BlockSlices BlockNeighbors BlockDegrees ExternalCounts EquitableBlocks \
    BlockRowSums CoarseTargets RowIndicators BlockHistograms \
    ResidueTriples QuotientCopies ResidueMatching QuotientSupport \
    QuotientWalks TwoStepPaths QuotientSquare WalkRecurrence \
    ScalarWalkFormula WalkEntries TraceSizes WalkTraces \
    RationalQuotient SpectralProjectors ProjectorProducts QuotientEigenspaces QuotientDecomposition \
    WalkSpaceDimension ProjectorTraces WalkMultiplicities QuotientDimensions \
    QuotientInverse ExternalWeights InverseSigns QuotientSignLaw \
    DiagonalArithmetic InverseDiagonal PositiveTargets InverseRowCounts \
    QuotientAnnihilator ActiveWalkModes QuotientMinpoly MinpolyFamilies \
    WalkEquivalence QuotientCharpoly DeterminantParity CharpolyFamilies \
    AdjugateSpecialization LaplacianKernel LaplacianAdjugate CofactorFamilies \
    GreenAction GreenUniqueness UnitCurrent PairResistance GreenFamilies \
    GroundedVoltage PrincipalDeletion TransferMinors TransferFamilies
do
  lake env lean -R "$study" -o "$build/$module.olean" "$study/$module.lean"
done
lake env leanchecker -v GroundedVoltage PrincipalDeletion TransferMinors TransferFamilies
```

<details>
<summary>Source digests, axiom reports and kernel replay</summary>

```text
27d242f11ee6bd60546e909acef869a5beaa639b0500735dc99697e06363a2ff  GroundedVoltage.lean
45dbca179c3d3551f15f1ee1700972eaca909a62a214ecd1ff8b6d93135bb1e6  PrincipalDeletion.lean
817a05aa065fd665011a5210cdae52762bfdec0226ca756bb55fea6acc15b75f  TransferMinors.lean
36678aa9da745cc317271773da38a93e4ce9499688edd0a7dfbde4ae7c14ec83  TransferFamilies.lean
01fea6c1d041d70273358a126afcf0e9e82a7968733adeb52e5282f3fe2017c3  voltage_transfer.py
e6734ec13b3dad4e0afaaa29ba1372876b4bd488cb65c9a6eddf3cbe974de66f  green_matrix.py
29547fbd554f583b4adf6ccd6c5b21207425482e540367dbd301716af57a1cd4  laplacian_cofactors.py
2326ad9041e70531c42d681d784ac7e884a8184a9c71bf0dbec42dc9d3f4e754  characteristic_polynomial.py
dfd3b7df3a3dfd5563da4176b95f504d08b5fbfac1452d765b0ff6324da68967  weighted_quotient.rs
0ba18b215d8c38ce49e8c24f7c3be60b301671ed193e0fc01d44315d132fe310  GreenFamilies.lean

'ChebyshevLocal.Effective.row_det_from_solution' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.pin_solves' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.two_row_transfer' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.det_pinned_rows' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.det_two_pins' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.test_row_pairing' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.transfer_determinant' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.transfer_coincident' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.transfer_voltage' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.pinned_principal' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.deletion_resistance' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.quotient_transfer_law' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.small_transfer_law' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.large_transfer_law' depends on axioms: [propext, Classical.choice, Quot.sound]
replaying TransferFamilies
replaying TransferMinors
replaying PrincipalDeletion
replaying GroundedVoltage
```

</details>
