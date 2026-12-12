# Green matrix and effective resistance

Let $K$ have order $Q\ge5$, and let a three-cycle $h$ be conjugate
to its inverse in $H\le S_4$. Take $D\le K^\times$ of order $d$.
For either block family $A_D$ or $B_D$, let $N$ count the blocks,
$n=Q-1$, $k=3(n-1)$ and $W$ be the
[weighted quotient](WeightedQuotient.md). Put $L=kI-W$ and $P=J/N$,
where $J$ is the all-ones matrix.

**For distinct blocks $a,b$, the effective resistance is**
$$
R_{ab}=\frac{2n+3d-W_{ab}}{3n^2}.
$$

Thus a single matrix entry determines the drop under a unit current.
The [external weights](BlockHistograms.md) are $0,d,3d$. Every drop
is positive since $2n>0$ and $3d-W_{ab}\ge0$.

## Centered inverse

The [spectral projectors](QuotientSpectrum.md) for $k,n-3,-3$
are $P,P_+,P_-$ respectively. The constant projector is $J/N$ since
the number of blocks times their common size is $n^2$. On these
three spaces $L$ acts by $0,2n,3n$. Consequently

$$
G=\frac{P_+}{2n}+\frac{P_-}{3n},\qquad
LG=GL=I-P,\qquad GP=PG=0.
$$

The projectors are symmetric, hence so is $G$. If $B$ satisfies
the same centered inverse identities, then
$B=B(I-P)=B(LG)=(BL)G=(I-P)G=G$.

Since $LP=0$ and $GP=0$, right multiplication of $L$ and $G$ by
$I-P$ leaves them unchanged. Associativity gives $LGL=L$ and
$GLG=G$. Both $LG$ and $GL$ are symmetric, giving the other two
Moore–Penrose equations. With one block $P=I$, so $G=0$ and there
are no distinct pairs.

## Unit current and voltage

[pcc:unverified] Let $u=e_a-e_b$. Since $Pu=0$, the vector $v=Gu$ solves $Lv=u$.
For any other solution $w$, the [kernel theorem](LaplacianCofactors.md)
says $w-v$ is constant. Therefore $w_a-w_b=v_a-v_b$.

Substitute $P_+=(W+3I)/n-3P$ and $P_-=I-P-P_+$ to obtain

$$
G=\frac{W+(2n+3)I-5nP}{6n^2}.
$$

The voltage difference $G_{aa}-G_{ab}-G_{ba}+G_{bb}$ cancels the
constant term. Symmetry and $W_{aa}=W_{bb}=3(d-1)$ yield the formula
above.

| Lean source | Main results |
| --- | --- |
| [GreenAction](GreenAction.lean) | Symmetry and left and right actions |
| [GreenUniqueness](GreenUniqueness.lean) | Normalization, uniqueness, the four Penrose identities and the singleton case |
| [UnitCurrent](UnitCurrent.lean) | Explicit solution and equality of drops for any two solutions |
| [PairResistance](PairResistance.lean) | Entry formula, voltage difference and positivity |
| [GreenFamilies](GreenFamilies.lean) | `small_green_law` and `large_green_law` |

## Exact grounded solves

The [Python verifier](green_matrix.py) takes the matrices exported
by [the graph calculation](characteristic_polynomial.py). The solve
uses only matrix entries. It forms $L$ from the observed row sums,
grounds the last vertex and calls the remaining principal matrix $A$.

The inverse routine eliminates successive flattened powers of $A$
over the integers. Each residual is represented as $AX-cI$.
A zero residual with $c\ne0$ supplies a candidate inverse $X/c$.
A separate multiplication checks $AX=cI$. The empty grounded system
has the empty inverse.

Extend that inverse by a zero final row and column to a matrix $B$.
Center its rows and columns to form $(I-P)B(I-P)$. For any zero-sum
input the grounded equations imply the last equation by the zero
column sums of $L$. Centering the output shifts every potential
by a common constant, preserving the equation. This explains the
construction. The verifier also checks symmetry, zero sums and the
full centered inverse product by integer multiplication. Only then
does it compare every entry and every ordered voltage drop with the
parameter formulas using exact cross multiplication.

[pcc:unverified] Python 3.12.14 with Rust 1.78.0 and 1.100.1 gave
identical output. The 116 matrices include 26 singletons. Orders
8 and 19 use direct weight graphs and the other orders use basis-image
incidence. Each tested partition counts separately.

| Field order | Matrices | Green entries | Distinct ordered pairs |
| ---: | ---: | ---: | ---: |
| 5 | 24 | 2184 | 2016 |
| 7 | 48 | 12376 | 11856 |
| 8 | 2 | 2402 | 2352 |
| 9 | 32 | 34952 | 34272 |
| 19 | 10 | 125477 | 124872 |
| **Total** | **116** | **177391** | **175368** |

<details>
<summary>Entry and pair counts by partition</summary>

```text
Q=19 d=1 g=1 N=324 entries=104976 pairs=104652
Q=19 d=1 g=3 N=108 entries=11664 pairs=11556
Q=19 d=2 g=1 N=81 entries=6561 pairs=6480
Q=19 d=2 g=3 N=27 entries=729 pairs=702
Q=19 d=3 g=1 N=36 entries=1296 pairs=1260
Q=19 d=3 g=3 N=12 entries=144 pairs=132
Q=19 d=6 g=1 N=9 entries=81 pairs=72
Q=19 d=6 g=3 N=3 entries=9 pairs=6
Q=19 d=9 g=1 N=4 entries=16 pairs=12
Q=19 d=18 g=1 N=1 entries=1 pairs=0
Q=8 d=1 g=1 N=49 entries=2401 pairs=2352
Q=8 d=7 g=1 N=1 entries=1 pairs=0
Q=5 d=1 g=1 N=16 entries=256 pairs=240
Q=5 d=2 g=1 N=4 entries=16 pairs=12
Q=5 d=4 g=1 N=1 entries=1 pairs=0
Q=5 d=1 g=1 N=16 entries=256 pairs=240
Q=5 d=2 g=1 N=4 entries=16 pairs=12
Q=5 d=4 g=1 N=1 entries=1 pairs=0
Q=5 d=1 g=1 N=16 entries=256 pairs=240
Q=5 d=2 g=1 N=4 entries=16 pairs=12
Q=5 d=4 g=1 N=1 entries=1 pairs=0
Q=5 d=1 g=1 N=16 entries=256 pairs=240
Q=5 d=2 g=1 N=4 entries=16 pairs=12
Q=5 d=4 g=1 N=1 entries=1 pairs=0
Q=5 d=1 g=1 N=16 entries=256 pairs=240
Q=5 d=2 g=1 N=4 entries=16 pairs=12
Q=5 d=4 g=1 N=1 entries=1 pairs=0
Q=5 d=1 g=1 N=16 entries=256 pairs=240
Q=5 d=2 g=1 N=4 entries=16 pairs=12
Q=5 d=4 g=1 N=1 entries=1 pairs=0
Q=5 d=1 g=1 N=16 entries=256 pairs=240
Q=5 d=2 g=1 N=4 entries=16 pairs=12
Q=5 d=4 g=1 N=1 entries=1 pairs=0
Q=5 d=1 g=1 N=16 entries=256 pairs=240
Q=5 d=2 g=1 N=4 entries=16 pairs=12
Q=5 d=4 g=1 N=1 entries=1 pairs=0
Q=7 d=1 g=1 N=36 entries=1296 pairs=1260
Q=7 d=1 g=3 N=12 entries=144 pairs=132
Q=7 d=2 g=1 N=9 entries=81 pairs=72
Q=7 d=2 g=3 N=3 entries=9 pairs=6
Q=7 d=3 g=1 N=4 entries=16 pairs=12
Q=7 d=6 g=1 N=1 entries=1 pairs=0
Q=7 d=1 g=1 N=36 entries=1296 pairs=1260
Q=7 d=1 g=3 N=12 entries=144 pairs=132
Q=7 d=2 g=1 N=9 entries=81 pairs=72
Q=7 d=2 g=3 N=3 entries=9 pairs=6
Q=7 d=3 g=1 N=4 entries=16 pairs=12
Q=7 d=6 g=1 N=1 entries=1 pairs=0
Q=7 d=1 g=1 N=36 entries=1296 pairs=1260
Q=7 d=1 g=3 N=12 entries=144 pairs=132
Q=7 d=2 g=1 N=9 entries=81 pairs=72
Q=7 d=2 g=3 N=3 entries=9 pairs=6
Q=7 d=3 g=1 N=4 entries=16 pairs=12
Q=7 d=6 g=1 N=1 entries=1 pairs=0
Q=7 d=1 g=1 N=36 entries=1296 pairs=1260
Q=7 d=1 g=3 N=12 entries=144 pairs=132
Q=7 d=2 g=1 N=9 entries=81 pairs=72
Q=7 d=2 g=3 N=3 entries=9 pairs=6
Q=7 d=3 g=1 N=4 entries=16 pairs=12
Q=7 d=6 g=1 N=1 entries=1 pairs=0
Q=7 d=1 g=1 N=36 entries=1296 pairs=1260
Q=7 d=1 g=3 N=12 entries=144 pairs=132
Q=7 d=2 g=1 N=9 entries=81 pairs=72
Q=7 d=2 g=3 N=3 entries=9 pairs=6
Q=7 d=3 g=1 N=4 entries=16 pairs=12
Q=7 d=6 g=1 N=1 entries=1 pairs=0
Q=7 d=1 g=1 N=36 entries=1296 pairs=1260
Q=7 d=1 g=3 N=12 entries=144 pairs=132
Q=7 d=2 g=1 N=9 entries=81 pairs=72
Q=7 d=2 g=3 N=3 entries=9 pairs=6
Q=7 d=3 g=1 N=4 entries=16 pairs=12
Q=7 d=6 g=1 N=1 entries=1 pairs=0
Q=7 d=1 g=1 N=36 entries=1296 pairs=1260
Q=7 d=1 g=3 N=12 entries=144 pairs=132
Q=7 d=2 g=1 N=9 entries=81 pairs=72
Q=7 d=2 g=3 N=3 entries=9 pairs=6
Q=7 d=3 g=1 N=4 entries=16 pairs=12
Q=7 d=6 g=1 N=1 entries=1 pairs=0
Q=7 d=1 g=1 N=36 entries=1296 pairs=1260
Q=7 d=1 g=3 N=12 entries=144 pairs=132
Q=7 d=2 g=1 N=9 entries=81 pairs=72
Q=7 d=2 g=3 N=3 entries=9 pairs=6
Q=7 d=3 g=1 N=4 entries=16 pairs=12
Q=7 d=6 g=1 N=1 entries=1 pairs=0
Q=9 d=1 g=1 N=64 entries=4096 pairs=4032
Q=9 d=2 g=1 N=16 entries=256 pairs=240
Q=9 d=4 g=1 N=4 entries=16 pairs=12
Q=9 d=8 g=1 N=1 entries=1 pairs=0
Q=9 d=1 g=1 N=64 entries=4096 pairs=4032
Q=9 d=2 g=1 N=16 entries=256 pairs=240
Q=9 d=4 g=1 N=4 entries=16 pairs=12
Q=9 d=8 g=1 N=1 entries=1 pairs=0
Q=9 d=1 g=1 N=64 entries=4096 pairs=4032
Q=9 d=2 g=1 N=16 entries=256 pairs=240
Q=9 d=4 g=1 N=4 entries=16 pairs=12
Q=9 d=8 g=1 N=1 entries=1 pairs=0
Q=9 d=1 g=1 N=64 entries=4096 pairs=4032
Q=9 d=2 g=1 N=16 entries=256 pairs=240
Q=9 d=4 g=1 N=4 entries=16 pairs=12
Q=9 d=8 g=1 N=1 entries=1 pairs=0
Q=9 d=1 g=1 N=64 entries=4096 pairs=4032
Q=9 d=2 g=1 N=16 entries=256 pairs=240
Q=9 d=4 g=1 N=4 entries=16 pairs=12
Q=9 d=8 g=1 N=1 entries=1 pairs=0
Q=9 d=1 g=1 N=64 entries=4096 pairs=4032
Q=9 d=2 g=1 N=16 entries=256 pairs=240
Q=9 d=4 g=1 N=4 entries=16 pairs=12
Q=9 d=8 g=1 N=1 entries=1 pairs=0
Q=9 d=1 g=1 N=64 entries=4096 pairs=4032
Q=9 d=2 g=1 N=16 entries=256 pairs=240
Q=9 d=4 g=1 N=4 entries=16 pairs=12
Q=9 d=8 g=1 N=1 entries=1 pairs=0
Q=9 d=1 g=1 N=64 entries=4096 pairs=4032
Q=9 d=2 g=1 N=16 entries=256 pairs=240
Q=9 d=4 g=1 N=4 entries=16 pairs=12
Q=9 d=8 g=1 N=1 entries=1 pairs=0
matrices=116 entries=177391 pairs=175368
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
sha256sum GreenAction.lean GreenUniqueness.lean UnitCurrent.lean PairResistance.lean GreenFamilies.lean green_matrix.py characteristic_polynomial.py weighted_quotient.rs CofactorFamilies.lean
python3 -B green_matrix.py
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
    GreenAction GreenUniqueness UnitCurrent PairResistance GreenFamilies
do
  lake env lean -R "$study" -o "$build/$module.olean" "$study/$module.lean"
done
lake env leanchecker -v GreenAction GreenUniqueness UnitCurrent PairResistance GreenFamilies
```

<details>
<summary>Source digests, axiom reports and kernel replay</summary>

```text
95d933f6771c8c60ae766a2f6738573a7d2c8bd13720a5decfcecb1b88d0e1e1  GreenAction.lean
170d8bb5e2ae8bc6c41aa0d24cf4ccf44db384e2e932b95f714f31e0b5b46e6a  GreenUniqueness.lean
87a39df45c6dd121a86f0c8949c7a8bfde368c482fcd7d0629a7218bc2cea8ed  UnitCurrent.lean
d7430c187f6112cec07573bd593723ba1ef040f1117a44b422aaa17ad17e49ff  PairResistance.lean
0ba18b215d8c38ce49e8c24f7c3be60b301671ed193e0fc01d44315d132fe310  GreenFamilies.lean
e6734ec13b3dad4e0afaaa29ba1372876b4bd488cb65c9a6eddf3cbe974de66f  green_matrix.py
2326ad9041e70531c42d681d784ac7e884a8184a9c71bf0dbec42dc9d3f4e754  characteristic_polynomial.py
dfd3b7df3a3dfd5563da4176b95f504d08b5fbfac1452d765b0ff6324da68967  weighted_quotient.rs
37243692a799c29f3b3c35a480dfffad2dfc868636a85000143aefad090b478f  CofactorFamilies.lean

'ChebyshevLocal.Effective.green_symmetric' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.lap_mode' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.lap_green' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.green_lap' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.mean_normalization' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.green_centered' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.green_unique' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.green_penrose' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.green_singleton' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.current_action' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.mean_current' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.green_solves' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.potential_difference' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.green_entry' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.green_drop' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.resistance_positive' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.resistance_law' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.quotient_green_law' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.small_green_law' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.large_green_law' depends on axioms: [propext, Classical.choice, Quot.sound]
replaying GreenFamilies
replaying PairResistance
replaying UnitCurrent
replaying GreenUniqueness
replaying GreenAction
```

</details>
