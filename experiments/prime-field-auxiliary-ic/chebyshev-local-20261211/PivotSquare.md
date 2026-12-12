# Log-submodularity of deletion determinants

Let $K$ be a finite field, $D\le K^\times$ a subgroup and $h$ a
three-cycle conjugate to its inverse in $H\le S_4$. Take either
quotient family $A_D$ or $B_D$, with weighted Laplacian $L$ on $V$.
For nonempty $S\subseteq V$ let $d(S)=\det L[S^c,S^c]$ and let
$\Lambda_S$ be the [boundary response matrix](BoundaryFlux.md).
The determinants are [positive](DirichletEnergy.md), with $d(V)=1$.

**For boundaries $A,B$ with nonempty intersection,**

$$
d(A)d(B)\ \ge\ d(A\cap B)d(A\cup B).
$$

Equivalently, $\log d$ is submodular on intersecting pairs. Lean
works directly with the rational products. For boundaries differing
by one vertex on each side, the difference of the products is a
square determined by the response between those vertices.

## Pivot comparison

Write $S+i=S\cup\{i\}$ and $c(S,i)=(\Lambda_{S+i})_{ii}$.
For $S\subseteq T$ we have $S+i\subseteq T+i$. Applying the
[nested energy inequality](NestedFlux.md) to the coordinate
vector $e_i$ gives $c(S,i)\le c(T,i)$.

For distinct vertices $i,j$ outside $S$, set $R=S+i+j$.
The [rank-one response update](SinglePivot.md) for adding $j$
to $S+i$, evaluated on the diagonal at $i$, gives

$$
c(S+i,j)\,[c(S+j,i)-c(S,i)]=(\Lambda_R)_{ij}^2.
$$

The [determinant ratio](PivotDeterminant.md) expresses $d(S+i)$
as $c(S+i,j)d(R)$ and $d(S+j)$ as $c(S+j,i)d(R)$. Substituting
these two identities and $d(S)=c(S,i)d(S+i)$ yields

$$
d(S+i)d(S+j)-d(S)d(R)=\big(d(R)(\Lambda_R)_{ij}\big)^2.
$$

Since $d(R)>0$, equality holds exactly when $(\Lambda_R)_{ij}=0$.

## From nested sets to arbitrary intersections

Fix $\varnothing\ne S\subseteq T$ and $U$ disjoint from $T$.
Add the elements of $U$ to both boundaries in the same order.
At each step the smaller boundary remains inside the larger one,
so its pivot is at most the other pivot. All pivots are positive.
The products along these two chains therefore satisfy

$$
\frac{d(S)}{d(S\cup U)}\le\frac{d(T)}{d(T\cup U)}.
$$

The Lean induction maintains the equivalent inequality
$d(S)d(T\cup U)\le d(S\cup U)d(T)$ without dividing. In the
step adding $i$ it uses the two determinant identities and
cancels the positive pivot $c(T\cup U,i)$.

Choose $S=A\cap B$, $T=B$ and $U=A\setminus B$.
Then $S\cup U=A$ and $T\cup U=A\cup B$, giving the claimed
inequality. Nested pairs give equality immediately.

## A path with both outcomes

[pcc:unverified] On the path $0,1,2$ with successive weights $2,3$,
start with $S=\{1\}$. Adding both endpoints gives $R=V$ and
$(\Lambda_R)_{02}=L_{02}=0$. The products agree at $3\cdot2=6$.
Starting instead with $S=\{0\}$ and adding $1,2$ gives products
$3\cdot5=15$ and $6\cdot1=6$. Their difference is $9=L_{12}^2$.

| Lean source | Results |
| --- | --- |
| [PivotMonotone](PivotMonotone.lean) | Positive determinants, insertion identity and monotone pivots |
| [PivotSquare](PivotSquare.lean) | Pivot increment, determinant square and equality criterion |
| [DeletionInequality](DeletionInequality.lean) | Common additions and arbitrary overlapping boundaries |
| [InequalityFamilies](InequalityFamilies.lean) | `small_deletion_inequality` and `large_deletion_inequality` |

## Exact checks

The [verifier](deletion_inequality.py) computes principal minors by
[integer elimination](principal_complements.py). Independently,
it obtains each response from [harmonic measure](harmonic_measure.py)
and multiplication by $L$. For $F=s\Lambda_R$ with $s>0$, the code
multiplies the determinant difference by $s^2$ and compares it to
$(d(R)F_{ij})^2$. It checks the zero criterion separately and tests
both pivot comparisons by cross multiplication.

[pcc:unverified] For each matrix of order $3\le n\le12$, each unordered
pair leaves $2^{n-2}-1$ possible nonempty starting sets. Matrices of
order one have no eligible pair. There are 649,287 exhaustive tests.
Each of the 38 larger matrices contributes three more. With indices
starting at zero, these add the last two vertices to the preceding
prefix, vertices 1 and 3 to the even indices, and both endpoints to
the set of indices from 1 through $n-4$ inclusive.

[pcc:unverified] On every matrix of order at least 3 the general
comparison uses even indices and the odd indices augmented by 0.
For orders at least 6 a second comparison omits vertices $1,2,n-1$
from one set and $3,4,n-1$ from the other, leaving $n-1$ out of
the union. These tests sample the general inequality. The Lean
proof covers every nonempty intersection.

[pcc:unverified] Python 3.12.14 with Rust 1.78.0 and 1.100.1 gave
identical output. Field orders 8 and 19 use direct weight graphs and
the remaining orders use basis-image incidence. Counts distinguish
quotient partitions. The equality column counts two-vertex tests
with zero determinant difference.

| Field order | Matrices | Two-vertex tests | Equalities | Overlap tests |
| ---: | ---: | ---: | ---: | ---: |
| 5 | 24 | 168 | 0 | 24 |
| 7 | 48 | 576912 | 152 | 64 |
| 8 | 2 | 3 | 1 | 2 |
| 9 | 32 | 192 | 0 | 40 |
| 19 | 10 | 72126 | 21 | 16 |
| **Total** | **116** | **649401** | **174** | **146** |

<details>
<summary>Determinant inequality checks by partition</summary>

```text
Q=19 d=1 g=1 N=324 pairs=3 equal=0 overlap=2
Q=19 d=1 g=3 N=108 pairs=3 equal=1 overlap=2
Q=19 d=2 g=1 N=81 pairs=3 equal=1 overlap=2
Q=19 d=2 g=3 N=27 pairs=3 equal=0 overlap=2
Q=19 d=3 g=1 N=36 pairs=3 equal=1 overlap=2
Q=19 d=3 g=3 N=12 pairs=67518 equal=0 overlap=2
Q=19 d=6 g=1 N=9 pairs=4572 equal=18 overlap=2
Q=19 d=6 g=3 N=3 pairs=3 equal=0 overlap=1
Q=19 d=9 g=1 N=4 pairs=18 equal=0 overlap=1
Q=19 d=18 g=1 N=1 pairs=0 equal=0 overlap=0
Q=8 d=1 g=1 N=49 pairs=3 equal=1 overlap=2
Q=8 d=7 g=1 N=1 pairs=0 equal=0 overlap=0
Q=5 d=1 g=1 N=16 pairs=3 equal=0 overlap=2
Q=5 d=2 g=1 N=4 pairs=18 equal=0 overlap=1
Q=5 d=4 g=1 N=1 pairs=0 equal=0 overlap=0
Q=5 d=1 g=1 N=16 pairs=3 equal=0 overlap=2
Q=5 d=2 g=1 N=4 pairs=18 equal=0 overlap=1
Q=5 d=4 g=1 N=1 pairs=0 equal=0 overlap=0
Q=5 d=1 g=1 N=16 pairs=3 equal=0 overlap=2
Q=5 d=2 g=1 N=4 pairs=18 equal=0 overlap=1
Q=5 d=4 g=1 N=1 pairs=0 equal=0 overlap=0
Q=5 d=1 g=1 N=16 pairs=3 equal=0 overlap=2
Q=5 d=2 g=1 N=4 pairs=18 equal=0 overlap=1
Q=5 d=4 g=1 N=1 pairs=0 equal=0 overlap=0
Q=5 d=1 g=1 N=16 pairs=3 equal=0 overlap=2
Q=5 d=2 g=1 N=4 pairs=18 equal=0 overlap=1
Q=5 d=4 g=1 N=1 pairs=0 equal=0 overlap=0
Q=5 d=1 g=1 N=16 pairs=3 equal=0 overlap=2
Q=5 d=2 g=1 N=4 pairs=18 equal=0 overlap=1
Q=5 d=4 g=1 N=1 pairs=0 equal=0 overlap=0
Q=5 d=1 g=1 N=16 pairs=3 equal=0 overlap=2
Q=5 d=2 g=1 N=4 pairs=18 equal=0 overlap=1
Q=5 d=4 g=1 N=1 pairs=0 equal=0 overlap=0
Q=5 d=1 g=1 N=16 pairs=3 equal=0 overlap=2
Q=5 d=2 g=1 N=4 pairs=18 equal=0 overlap=1
Q=5 d=4 g=1 N=1 pairs=0 equal=0 overlap=0
Q=7 d=1 g=1 N=36 pairs=3 equal=1 overlap=2
Q=7 d=1 g=3 N=12 pairs=67518 equal=0 overlap=2
Q=7 d=2 g=1 N=9 pairs=4572 equal=18 overlap=2
Q=7 d=2 g=3 N=3 pairs=3 equal=0 overlap=1
Q=7 d=3 g=1 N=4 pairs=18 equal=0 overlap=1
Q=7 d=6 g=1 N=1 pairs=0 equal=0 overlap=0
Q=7 d=1 g=1 N=36 pairs=3 equal=1 overlap=2
Q=7 d=1 g=3 N=12 pairs=67518 equal=0 overlap=2
Q=7 d=2 g=1 N=9 pairs=4572 equal=18 overlap=2
Q=7 d=2 g=3 N=3 pairs=3 equal=0 overlap=1
Q=7 d=3 g=1 N=4 pairs=18 equal=0 overlap=1
Q=7 d=6 g=1 N=1 pairs=0 equal=0 overlap=0
Q=7 d=1 g=1 N=36 pairs=3 equal=1 overlap=2
Q=7 d=1 g=3 N=12 pairs=67518 equal=0 overlap=2
Q=7 d=2 g=1 N=9 pairs=4572 equal=18 overlap=2
Q=7 d=2 g=3 N=3 pairs=3 equal=0 overlap=1
Q=7 d=3 g=1 N=4 pairs=18 equal=0 overlap=1
Q=7 d=6 g=1 N=1 pairs=0 equal=0 overlap=0
Q=7 d=1 g=1 N=36 pairs=3 equal=1 overlap=2
Q=7 d=1 g=3 N=12 pairs=67518 equal=0 overlap=2
Q=7 d=2 g=1 N=9 pairs=4572 equal=18 overlap=2
Q=7 d=2 g=3 N=3 pairs=3 equal=0 overlap=1
Q=7 d=3 g=1 N=4 pairs=18 equal=0 overlap=1
Q=7 d=6 g=1 N=1 pairs=0 equal=0 overlap=0
Q=7 d=1 g=1 N=36 pairs=3 equal=1 overlap=2
Q=7 d=1 g=3 N=12 pairs=67518 equal=0 overlap=2
Q=7 d=2 g=1 N=9 pairs=4572 equal=18 overlap=2
Q=7 d=2 g=3 N=3 pairs=3 equal=0 overlap=1
Q=7 d=3 g=1 N=4 pairs=18 equal=0 overlap=1
Q=7 d=6 g=1 N=1 pairs=0 equal=0 overlap=0
Q=7 d=1 g=1 N=36 pairs=3 equal=1 overlap=2
Q=7 d=1 g=3 N=12 pairs=67518 equal=0 overlap=2
Q=7 d=2 g=1 N=9 pairs=4572 equal=18 overlap=2
Q=7 d=2 g=3 N=3 pairs=3 equal=0 overlap=1
Q=7 d=3 g=1 N=4 pairs=18 equal=0 overlap=1
Q=7 d=6 g=1 N=1 pairs=0 equal=0 overlap=0
Q=7 d=1 g=1 N=36 pairs=3 equal=1 overlap=2
Q=7 d=1 g=3 N=12 pairs=67518 equal=0 overlap=2
Q=7 d=2 g=1 N=9 pairs=4572 equal=18 overlap=2
Q=7 d=2 g=3 N=3 pairs=3 equal=0 overlap=1
Q=7 d=3 g=1 N=4 pairs=18 equal=0 overlap=1
Q=7 d=6 g=1 N=1 pairs=0 equal=0 overlap=0
Q=7 d=1 g=1 N=36 pairs=3 equal=1 overlap=2
Q=7 d=1 g=3 N=12 pairs=67518 equal=0 overlap=2
Q=7 d=2 g=1 N=9 pairs=4572 equal=18 overlap=2
Q=7 d=2 g=3 N=3 pairs=3 equal=0 overlap=1
Q=7 d=3 g=1 N=4 pairs=18 equal=0 overlap=1
Q=7 d=6 g=1 N=1 pairs=0 equal=0 overlap=0
Q=9 d=1 g=1 N=64 pairs=3 equal=0 overlap=2
Q=9 d=2 g=1 N=16 pairs=3 equal=0 overlap=2
Q=9 d=4 g=1 N=4 pairs=18 equal=0 overlap=1
Q=9 d=8 g=1 N=1 pairs=0 equal=0 overlap=0
Q=9 d=1 g=1 N=64 pairs=3 equal=0 overlap=2
Q=9 d=2 g=1 N=16 pairs=3 equal=0 overlap=2
Q=9 d=4 g=1 N=4 pairs=18 equal=0 overlap=1
Q=9 d=8 g=1 N=1 pairs=0 equal=0 overlap=0
Q=9 d=1 g=1 N=64 pairs=3 equal=0 overlap=2
Q=9 d=2 g=1 N=16 pairs=3 equal=0 overlap=2
Q=9 d=4 g=1 N=4 pairs=18 equal=0 overlap=1
Q=9 d=8 g=1 N=1 pairs=0 equal=0 overlap=0
Q=9 d=1 g=1 N=64 pairs=3 equal=0 overlap=2
Q=9 d=2 g=1 N=16 pairs=3 equal=0 overlap=2
Q=9 d=4 g=1 N=4 pairs=18 equal=0 overlap=1
Q=9 d=8 g=1 N=1 pairs=0 equal=0 overlap=0
Q=9 d=1 g=1 N=64 pairs=3 equal=0 overlap=2
Q=9 d=2 g=1 N=16 pairs=3 equal=0 overlap=2
Q=9 d=4 g=1 N=4 pairs=18 equal=0 overlap=1
Q=9 d=8 g=1 N=1 pairs=0 equal=0 overlap=0
Q=9 d=1 g=1 N=64 pairs=3 equal=0 overlap=2
Q=9 d=2 g=1 N=16 pairs=3 equal=0 overlap=2
Q=9 d=4 g=1 N=4 pairs=18 equal=0 overlap=1
Q=9 d=8 g=1 N=1 pairs=0 equal=0 overlap=0
Q=9 d=1 g=1 N=64 pairs=3 equal=0 overlap=2
Q=9 d=2 g=1 N=16 pairs=3 equal=0 overlap=2
Q=9 d=4 g=1 N=4 pairs=18 equal=0 overlap=1
Q=9 d=8 g=1 N=1 pairs=0 equal=0 overlap=0
Q=9 d=1 g=1 N=64 pairs=3 equal=0 overlap=2
Q=9 d=2 g=1 N=16 pairs=3 equal=0 overlap=2
Q=9 d=4 g=1 N=4 pairs=18 equal=0 overlap=1
Q=9 d=8 g=1 N=1 pairs=0 equal=0 overlap=0
matrices=116 pairs=649401 equal=174 overlap=146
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
sha256sum PivotMonotone.lean PivotSquare.lean DeletionInequality.lean InequalityFamilies.lean deletion_inequality.py boundary_flux.py harmonic_measure.py principal_complements.py green_matrix.py laplacian_cofactors.py characteristic_polynomial.py weighted_quotient.rs PivotFamilies.lean
python3 -B deletion_inequality.py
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
    LaplacianEnergy EnergyKernel ZeroBoundary DirichletPositivity EnergyFamilies \
    HarmonicExtension DirichletMinimum HarmonicBounds HarmonicFamilies \
    HarmonicMeasure NestedMeasures MeasureDimensions MeasureFamilies \
    BoundaryFlux FluxEnergy FluxSigns FluxFamilies \
    NestedFlux NestedEnergy StrictFlux NestedFluxFamilies \
    SinglePivot SingleUpdate SingleRank SingleEnergy SingleFamilies \
    PivotDeterminant PivotInverse PivotChains PivotFamilies \
    PivotMonotone PivotSquare DeletionInequality InequalityFamilies
do
  lake env lean -R "$study" -o "$build/$module.olean" "$study/$module.lean"
done
lake env leanchecker -v PivotMonotone PivotSquare DeletionInequality InequalityFamilies
```

<details>
<summary>Source digests, axiom reports and kernel replay</summary>

```text
4bc8b0a9d688a3a20d8840092def29a8b6b0085e3298d3543d94a276ceea8340  PivotMonotone.lean
95b2cb07c08942d6f4ce91e5e11b3ef665b26e8ba783298c270dee62494f464d  PivotSquare.lean
a633fb84e840ee3f63c7815f4bd7c11fcf24bd3dfad4bc7080dfe6356ce5e12c  DeletionInequality.lean
3c88002e8acc33bc32d9a718e1d2fcefb658ea40661d59c9428b64e3059ea771  InequalityFamilies.lean
784aa9f780d3d3e5e6c75bea12c680578fb7197ff4094cc4e3a907dbeb8b0d9d  deletion_inequality.py
5bd97cb38138b36ad62e8dd75c9495c4240bf3217dcc2ba00fcf4554dddf2bec  boundary_flux.py
0e9e6d6a40096b85658dba60db948a605f77507558c116932f84976549fdb1f0  harmonic_measure.py
39eb02956e4368ae014fa2ab27801f296eb46af706747545fbbd702afc3b6551  principal_complements.py
e6734ec13b3dad4e0afaaa29ba1372876b4bd488cb65c9a6eddf3cbe974de66f  green_matrix.py
29547fbd554f583b4adf6ccd6c5b21207425482e540367dbd301716af57a1cd4  laplacian_cofactors.py
2326ad9041e70531c42d681d784ac7e884a8184a9c71bf0dbec42dc9d3f4e754  characteristic_polynomial.py
dfd3b7df3a3dfd5563da4176b95f504d08b5fbfac1452d765b0ff6324da68967  weighted_quotient.rs
17ff6ff7e3c1ffdf5f3592b25a86bfa741b0dc516c390ac32bf4ac908e296eb7  PivotFamilies.lean

'ChebyshevLocal.Effective.boundary_det_positive' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.boundary_det_insert' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.insert_pivot_positive' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.insert_pivot_monotone' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.pivot_increment' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.determinant_square' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.determinant_square_equality' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.determinant_common_additions' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.determinant_log_submodular' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.quotient_deletion_inequality' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.small_deletion_inequality' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.large_deletion_inequality' depends on axioms: [propext, Classical.choice, Quot.sound]
replaying InequalityFamilies
replaying DeletionInequality
replaying PivotSquare
replaying PivotMonotone
```

</details>
