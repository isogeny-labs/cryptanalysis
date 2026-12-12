# Dirichlet energy and strict positivity

Let $K$ have order $Q\ge5$ and let a three-cycle $h$ be conjugate
to its inverse in $H\le S_4$. Choose $D\le K^\times$. For either
block family $A_D$ or $B_D$, write $V$ for the blocks, $W$ for
the [weighted quotient](WeightedQuotient.md), $k=3(Q-2)$ and
$L=kI-W$.

**Every nonempty deletion leaves a positive definite principal
matrix.** Its determinant and the corresponding grounded response
determinant are strictly positive. The result includes the empty
matrix left by deleting all vertices.

## Energy on the full set

For $v\in\mathbb Q^V$ define $\mathcal E(v)=v^\top Lv$. The
row sums of $W$ are $k$, so

$$
(Lv)_i=\sum_j W_{ij}(v_i-v_j).
$$

Multiply by $v_i$, sum over $i$, then add the same expression with
$i,j$ exchanged. By symmetry $W_{ij}=W_{ji}$, giving

$$
\mathcal E(v)=\frac12\sum_{i,j}W_{ij}(v_i-v_j)^2\ge0.
$$

This sum counts both orders of each pair. The diagonal contributes
zero even when a diagonal weight is positive. If the energy vanishes,
each summand vanishes. For every $i,j$, either $W_{ij}=0$ or
$v_i=v_j$. Thus each term of the row difference formula vanishes,
giving $Lv=0$. The [kernel theorem](LaplacianCofactors.md) identifies
these vectors as exactly the constants.

## Zero boundary values

Let $S$ be a nonempty subset of $V$, put $C=V\setminus S$ and
write $A=L[C,C]$. Extend $x\in\mathbb Q^C$ to $v$ by zero on $S$.
The two factors of the quadratic form remove all contributions with
either index in $S$. Hence

$$
x^\top A x=\mathcal E(v).
$$

If $x\ne0$, then $v$ is nonzero somewhere in $C$ and zero at every
point of $S$. It cannot be constant. The equality case therefore
gives $x^\top A x>0$. Symmetry passes to the principal matrix, so
$A$ is positive definite. Mathlib's `Matrix.PosDef.det_pos` gives
$\det A>0$. For $S=V$ there is no nonzero $x$ to test, and the
empty determinant is one.

For any ground $b\in S$, put $T=S\setminus\{b\}$. By the
[complementary determinant identity](PrincipalComplements.md),

$$
\det A=\tau\det H^{(b)}[T,T].
$$

The common signed cofactor $\tau$ is positive. Dividing by it gives
strict positivity of the response determinant for every ground.

| Lean source | Main results |
| --- | --- |
| [LaplacianEnergy](LaplacianEnergy.lean) | Row differences, energy identity and nonnegativity |
| [EnergyKernel](EnergyKernel.lean) | Symmetry, positive semidefiniteness and equality case |
| [ZeroBoundary](ZeroBoundary.lean) | Zero extension and equality of quadratic forms |
| [DirichletPositivity](DirichletPositivity.lean) | Positive definiteness and both determinant inequalities |
| [EnergyFamilies](EnergyFamilies.lean) | `small_dirichlet` and `large_dirichlet` |

## Exact checks

The [Python verifier](dirichlet_energy.py) builds $L$ using the
specified valency and checks the row sums, symmetry and nonnegativity
of $W$. It compares the two expressions for energy on zero, a
nonzero constant, a ramp, an alternating vector, a quadratic polynomial
reduced modulo seventeen and scaled coordinate vectors at distinct first, middle and
last indices. Each vector has a common denominator. Clearing twice
its square permits exact integer comparison. Each test also compares
vanishing energy with constancy of the input.

For each boundary from the [subset enumeration](principal_complements.py)
the verifier forms $A$ directly. It checks the successive pivots
without row exchanges. For pivot $u>0$ and entry $v$ below it, let
$g=\gcd(u,v)$. Replacing the target row by $u/g$ times itself minus
$v/g$ times the pivot row is ordinary elimination followed by positive
scaling. Removing the positive gcd of the remaining row preserves
this property. The algorithm therefore tracks the signs of the
ordinary pivots exactly. Positive pivots give positive leading
principal minors, certifying positive definiteness by Sylvester's
criterion. An empty matrix requires no pivots.

[pcc:unverified] Python 3.12.14 with Rust 1.78.0 and 1.100.1 gave
identical results. The checks covered all nonempty deletions through
order 12 and the four deterministic sets per larger matrix from the
complementary determinant tests. Orders 8 and 19 use direct weight
graphs. The other field orders use basis-image incidence. Partitions
are counted separately.

| Field order | Matrices | Energy checks | Deletions | Positive pivots |
| ---: | ---: | ---: | ---: | ---: |
| 5 | 24 | 176 | 160 | 520 |
| 7 | 48 | 368 | 37064 | 215864 |
| 8 | 2 | 14 | 5 | 119 |
| 9 | 32 | 240 | 192 | 1776 |
| 19 | 10 | 78 | 4649 | 28320 |
| **Total** | **116** | **876** | **42070** | **246599** |

<details>
<summary>Energy, boundary and pivot counts by partition</summary>

```text
Q=19 d=1 g=1 N=324 energies=8 sets=4 pivots=807
Q=19 d=1 g=3 N=108 energies=8 sets=4 pivots=267
Q=19 d=2 g=1 N=81 energies=8 sets=4 pivots=199
Q=19 d=2 g=3 N=27 energies=8 sets=4 pivots=64
Q=19 d=3 g=1 N=36 energies=8 sets=4 pivots=87
Q=19 d=3 g=3 N=12 energies=8 sets=4095 pivots=24564
Q=19 d=6 g=1 N=9 energies=8 sets=511 pivots=2295
Q=19 d=6 g=3 N=3 energies=8 sets=7 pivots=9
Q=19 d=9 g=1 N=4 energies=8 sets=15 pivots=28
Q=19 d=18 g=1 N=1 energies=6 sets=1 pivots=0
Q=8 d=1 g=1 N=49 energies=8 sets=4 pivots=119
Q=8 d=7 g=1 N=1 energies=6 sets=1 pivots=0
Q=5 d=1 g=1 N=16 energies=8 sets=4 pivots=37
Q=5 d=2 g=1 N=4 energies=8 sets=15 pivots=28
Q=5 d=4 g=1 N=1 energies=6 sets=1 pivots=0
Q=5 d=1 g=1 N=16 energies=8 sets=4 pivots=37
Q=5 d=2 g=1 N=4 energies=8 sets=15 pivots=28
Q=5 d=4 g=1 N=1 energies=6 sets=1 pivots=0
Q=5 d=1 g=1 N=16 energies=8 sets=4 pivots=37
Q=5 d=2 g=1 N=4 energies=8 sets=15 pivots=28
Q=5 d=4 g=1 N=1 energies=6 sets=1 pivots=0
Q=5 d=1 g=1 N=16 energies=8 sets=4 pivots=37
Q=5 d=2 g=1 N=4 energies=8 sets=15 pivots=28
Q=5 d=4 g=1 N=1 energies=6 sets=1 pivots=0
Q=5 d=1 g=1 N=16 energies=8 sets=4 pivots=37
Q=5 d=2 g=1 N=4 energies=8 sets=15 pivots=28
Q=5 d=4 g=1 N=1 energies=6 sets=1 pivots=0
Q=5 d=1 g=1 N=16 energies=8 sets=4 pivots=37
Q=5 d=2 g=1 N=4 energies=8 sets=15 pivots=28
Q=5 d=4 g=1 N=1 energies=6 sets=1 pivots=0
Q=5 d=1 g=1 N=16 energies=8 sets=4 pivots=37
Q=5 d=2 g=1 N=4 energies=8 sets=15 pivots=28
Q=5 d=4 g=1 N=1 energies=6 sets=1 pivots=0
Q=5 d=1 g=1 N=16 energies=8 sets=4 pivots=37
Q=5 d=2 g=1 N=4 energies=8 sets=15 pivots=28
Q=5 d=4 g=1 N=1 energies=6 sets=1 pivots=0
Q=7 d=1 g=1 N=36 energies=8 sets=4 pivots=87
Q=7 d=1 g=3 N=12 energies=8 sets=4095 pivots=24564
Q=7 d=2 g=1 N=9 energies=8 sets=511 pivots=2295
Q=7 d=2 g=3 N=3 energies=8 sets=7 pivots=9
Q=7 d=3 g=1 N=4 energies=8 sets=15 pivots=28
Q=7 d=6 g=1 N=1 energies=6 sets=1 pivots=0
Q=7 d=1 g=1 N=36 energies=8 sets=4 pivots=87
Q=7 d=1 g=3 N=12 energies=8 sets=4095 pivots=24564
Q=7 d=2 g=1 N=9 energies=8 sets=511 pivots=2295
Q=7 d=2 g=3 N=3 energies=8 sets=7 pivots=9
Q=7 d=3 g=1 N=4 energies=8 sets=15 pivots=28
Q=7 d=6 g=1 N=1 energies=6 sets=1 pivots=0
Q=7 d=1 g=1 N=36 energies=8 sets=4 pivots=87
Q=7 d=1 g=3 N=12 energies=8 sets=4095 pivots=24564
Q=7 d=2 g=1 N=9 energies=8 sets=511 pivots=2295
Q=7 d=2 g=3 N=3 energies=8 sets=7 pivots=9
Q=7 d=3 g=1 N=4 energies=8 sets=15 pivots=28
Q=7 d=6 g=1 N=1 energies=6 sets=1 pivots=0
Q=7 d=1 g=1 N=36 energies=8 sets=4 pivots=87
Q=7 d=1 g=3 N=12 energies=8 sets=4095 pivots=24564
Q=7 d=2 g=1 N=9 energies=8 sets=511 pivots=2295
Q=7 d=2 g=3 N=3 energies=8 sets=7 pivots=9
Q=7 d=3 g=1 N=4 energies=8 sets=15 pivots=28
Q=7 d=6 g=1 N=1 energies=6 sets=1 pivots=0
Q=7 d=1 g=1 N=36 energies=8 sets=4 pivots=87
Q=7 d=1 g=3 N=12 energies=8 sets=4095 pivots=24564
Q=7 d=2 g=1 N=9 energies=8 sets=511 pivots=2295
Q=7 d=2 g=3 N=3 energies=8 sets=7 pivots=9
Q=7 d=3 g=1 N=4 energies=8 sets=15 pivots=28
Q=7 d=6 g=1 N=1 energies=6 sets=1 pivots=0
Q=7 d=1 g=1 N=36 energies=8 sets=4 pivots=87
Q=7 d=1 g=3 N=12 energies=8 sets=4095 pivots=24564
Q=7 d=2 g=1 N=9 energies=8 sets=511 pivots=2295
Q=7 d=2 g=3 N=3 energies=8 sets=7 pivots=9
Q=7 d=3 g=1 N=4 energies=8 sets=15 pivots=28
Q=7 d=6 g=1 N=1 energies=6 sets=1 pivots=0
Q=7 d=1 g=1 N=36 energies=8 sets=4 pivots=87
Q=7 d=1 g=3 N=12 energies=8 sets=4095 pivots=24564
Q=7 d=2 g=1 N=9 energies=8 sets=511 pivots=2295
Q=7 d=2 g=3 N=3 energies=8 sets=7 pivots=9
Q=7 d=3 g=1 N=4 energies=8 sets=15 pivots=28
Q=7 d=6 g=1 N=1 energies=6 sets=1 pivots=0
Q=7 d=1 g=1 N=36 energies=8 sets=4 pivots=87
Q=7 d=1 g=3 N=12 energies=8 sets=4095 pivots=24564
Q=7 d=2 g=1 N=9 energies=8 sets=511 pivots=2295
Q=7 d=2 g=3 N=3 energies=8 sets=7 pivots=9
Q=7 d=3 g=1 N=4 energies=8 sets=15 pivots=28
Q=7 d=6 g=1 N=1 energies=6 sets=1 pivots=0
Q=9 d=1 g=1 N=64 energies=8 sets=4 pivots=157
Q=9 d=2 g=1 N=16 energies=8 sets=4 pivots=37
Q=9 d=4 g=1 N=4 energies=8 sets=15 pivots=28
Q=9 d=8 g=1 N=1 energies=6 sets=1 pivots=0
Q=9 d=1 g=1 N=64 energies=8 sets=4 pivots=157
Q=9 d=2 g=1 N=16 energies=8 sets=4 pivots=37
Q=9 d=4 g=1 N=4 energies=8 sets=15 pivots=28
Q=9 d=8 g=1 N=1 energies=6 sets=1 pivots=0
Q=9 d=1 g=1 N=64 energies=8 sets=4 pivots=157
Q=9 d=2 g=1 N=16 energies=8 sets=4 pivots=37
Q=9 d=4 g=1 N=4 energies=8 sets=15 pivots=28
Q=9 d=8 g=1 N=1 energies=6 sets=1 pivots=0
Q=9 d=1 g=1 N=64 energies=8 sets=4 pivots=157
Q=9 d=2 g=1 N=16 energies=8 sets=4 pivots=37
Q=9 d=4 g=1 N=4 energies=8 sets=15 pivots=28
Q=9 d=8 g=1 N=1 energies=6 sets=1 pivots=0
Q=9 d=1 g=1 N=64 energies=8 sets=4 pivots=157
Q=9 d=2 g=1 N=16 energies=8 sets=4 pivots=37
Q=9 d=4 g=1 N=4 energies=8 sets=15 pivots=28
Q=9 d=8 g=1 N=1 energies=6 sets=1 pivots=0
Q=9 d=1 g=1 N=64 energies=8 sets=4 pivots=157
Q=9 d=2 g=1 N=16 energies=8 sets=4 pivots=37
Q=9 d=4 g=1 N=4 energies=8 sets=15 pivots=28
Q=9 d=8 g=1 N=1 energies=6 sets=1 pivots=0
Q=9 d=1 g=1 N=64 energies=8 sets=4 pivots=157
Q=9 d=2 g=1 N=16 energies=8 sets=4 pivots=37
Q=9 d=4 g=1 N=4 energies=8 sets=15 pivots=28
Q=9 d=8 g=1 N=1 energies=6 sets=1 pivots=0
Q=9 d=1 g=1 N=64 energies=8 sets=4 pivots=157
Q=9 d=2 g=1 N=16 energies=8 sets=4 pivots=37
Q=9 d=4 g=1 N=4 energies=8 sets=15 pivots=28
Q=9 d=8 g=1 N=1 energies=6 sets=1 pivots=0
matrices=116 energies=876 sets=42070 pivots=246599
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
sha256sum LaplacianEnergy.lean EnergyKernel.lean ZeroBoundary.lean DirichletPositivity.lean EnergyFamilies.lean dirichlet_energy.py principal_complements.py green_matrix.py laplacian_cofactors.py characteristic_polynomial.py weighted_quotient.rs ComplementFamilies.lean
python3 -B dirichlet_energy.py
cd "$MATHLIB_PROJECT"
lake build Mathlib.GroupTheory.SemidirectProduct Mathlib.GroupTheory.SpecificGroups.Dihedral Mathlib.GroupTheory.IndexNormal Mathlib.LinearAlgebra.Trace Mathlib.LinearAlgebra.Charpoly.ToMatrix Mathlib.LinearAlgebra.Matrix.PosDef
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
    GroundedVoltage PrincipalDeletion TransferMinors TransferFamilies \
    TwoResponseDet TripleResistance TriplePositivity TripleFamilies \
    ComplementaryPins GroundedResponse GroundIndependence ComplementFamilies \
    LaplacianEnergy EnergyKernel ZeroBoundary DirichletPositivity EnergyFamilies
do
  lake env lean -R "$study" -o "$build/$module.olean" "$study/$module.lean"
done
lake env leanchecker -v LaplacianEnergy EnergyKernel ZeroBoundary DirichletPositivity EnergyFamilies
```

<details>
<summary>Source digests, axiom reports and kernel replay</summary>

```text
aea9cb49428aebea222a1fd4a310dc4d02c28f9d86194d08af9d66ae6d1b41d4  LaplacianEnergy.lean
0cf5b060c389ebd36abbbee5684158a7642cc31af9a7bc1b38ea4030fd6b32fe  EnergyKernel.lean
d5b9a04e2bb55f04c51cd68858bf918cbb881bdf837c57f458dbdd6bfe0e4985  ZeroBoundary.lean
3a57a3496f1a2b3a33ba5adb6fe7afca3cd6926398ebdd3d246b6a670f99f687  DirichletPositivity.lean
1997e195046f28968378df662fd6ce2fcc816ad7ce617265a162ac3162bc543d  EnergyFamilies.lean
9fb3bf144a1b428c98a1a05b99320f284a3b017bff8458234879de5b06989f88  dirichlet_energy.py
39eb02956e4368ae014fa2ab27801f296eb46af706747545fbbd702afc3b6551  principal_complements.py
e6734ec13b3dad4e0afaaa29ba1372876b4bd488cb65c9a6eddf3cbe974de66f  green_matrix.py
29547fbd554f583b4adf6ccd6c5b21207425482e540367dbd301716af57a1cd4  laplacian_cofactors.py
2326ad9041e70531c42d681d784ac7e884a8184a9c71bf0dbec42dc9d3f4e754  characteristic_polynomial.py
dfd3b7df3a3dfd5563da4176b95f504d08b5fbfac1452d765b0ff6324da68967  weighted_quotient.rs
09f9d5de1a994316ca7f8ccb8a2ddad01d7cf47318629c868dd6685c8293a22f  ComplementFamilies.lean

'ChebyshevLocal.Effective.lap_row_difference' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.lap_energy_identity' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.lap_energy_nonneg' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.lap_hermitian' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.lap_semidefinite' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.lap_energy_zero' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.sum_off_boundary' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.principal_energy' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.extend_nonconstant' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.deletion_posdef' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.deletion_det_positive' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.response_det_positive' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.empty_complement_positive' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.quotient_dirichlet' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.small_dirichlet' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.large_dirichlet' depends on axioms: [propext, Classical.choice, Quot.sound]
replaying EnergyFamilies
replaying DirichletPositivity
replaying ZeroBoundary
replaying EnergyKernel
replaying LaplacianEnergy
```

</details>
