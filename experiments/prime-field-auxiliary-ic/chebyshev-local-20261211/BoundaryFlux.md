# Boundary response on weighted quotients

Let $K$ be a finite field, $D\le K^\times$ a subgroup, and $h$ a
three-cycle conjugate to its inverse in $H\le S_4$. Take either
quotient family $A_D$ or $B_D$, with vertices $V$, weights $W$
and Laplacian $L$. Fix a nonempty boundary $S\subseteq V$.

**The Dirichlet-to-Neumann matrix is itself a Laplacian on the
boundary.** We keep all rows and columns indexed by $V$, filling
the rows and columns outside $S$ with zeros. This permits a
single matrix formula for every boundary, including $S=V$.

## From values to flux

Given $f:V\to\mathbb Q$, write $u=M_S f$ for its
[harmonic extension](HarmonicMeasure.md) from $S$. At vertex $i$,
the net outward flow is $\sum_k W_{ik}(u_i-u_k)=(Lu)_i$.
Thus the linear map from data to flow is

$$
\Lambda_S=L M_S.
$$

Its interior rows vanish by harmonicity, and its interior columns
vanish because those of $M_S$ do. The rows of $M_S$ on $S$ are
identity rows. Hence $M_S^\top$ fixes every vector supported on
$S$, including each column of $\Lambda_S$. This gives

$$
\Lambda_S=M_S^\top L M_S.
$$

Symmetry and positive semidefiniteness follow from those of $L$.
The extension preserves constants, so all response row sums vanish.
For $i\in S$ and $j\ne i$, the boundary value $(M_S)_{ij}$ is zero.
Consequently

$$
(\Lambda_S)_{ij}=-\sum_k W_{ik}(M_S)_{kj}\le0
$$

by nonnegativity of the weights and of harmonic measure. For a
singleton every extension is constant and the response is zero.
For the full boundary $M_V=I$, so $\Lambda_V=L$.

## Equality in the quadratic form

The factorization identifies the response energy with the
[Dirichlet energy](DirichletEnergy.md) of the extension.

$$
f^\top\Lambda_S f=(M_S f)^\top L(M_S f)=\mathcal E(M_S f).
$$

This vanishes precisely when $M_S f$ is constant. Such a vector
has constant boundary values. Conversely, if $f$ equals $c$ on
$S$, the [boundary bounds](HarmonicExtension.md) give both
$u_i\le c$ and $u_i\ge c$ at each vertex. The values of $f$
outside $S$ are unrestricted.

| Lean source | Results |
| --- | --- |
| [BoundaryFlux](BoundaryFlux.lean) | Definition, row and column support, factorization |
| [FluxEnergy](FluxEnergy.lean) | Symmetry, positive semidefiniteness, quadratic form and equality case |
| [FluxSigns](FluxSigns.lean) | Row sums, off-diagonal signs, singleton and full cases |
| [FluxFamilies](FluxFamilies.lean) | `small_flux` and `large_flux` |

## A three-vertex example

[pcc:unverified] As a separate check of the arithmetic, take a path
with successive weights $2$ and $3$ and prescribe values $a,b$ at
its endpoints. The interior equation gives $u_1=(2a+3b)/5$.
The first endpoint flux is $2(a-u_1)=6(a-b)/5$ and the last is its
negative. The response, in path order, is therefore

$
\frac15\begin{pmatrix}6&0&-6\\0&0&0\\-6&0&6\end{pmatrix}.
$

This example illustrates why the interior row and column disappear
even though the interior vertex influences the boundary response.

## Exact arithmetic checks

The [verifier](boundary_flux.py) builds the quotient Laplacian
from integer weights. It uses [interior elimination](harmonic_measure.py)
to obtain $A=dM_S$ for a positive integer $d$ and checks the
boundary equations, interior residuals and probability rows.
It computes $B=LA$ and checks $A^\top B=dB$, symmetry, row sums,
support, signs and the two extreme boundary formulas.

The sign and row checks give
$v^\top Bv=\sum_{i<j}(-B_{ij})(v_i-v_j)^2$. A traversal from one
boundary vertex must reach every other boundary vertex via pairs
with $B_{ij}<0$. This certifies positive semidefiniteness and the
equality criterion for all rational data on each tested matrix.

[pcc:unverified] The verifier also tests the quadratic identity at
two specific inputs $v/7$ per boundary. First it sets
$v_i=(-1)^i(2i+1)$ with indices starting at zero. Then it changes
the boundary numerators to $3$ and leaves all other entries alone.
After clearing denominators, the test compares
$(Av)^\top L(Av)$ with $d\,v^\top Bv$ and checks the sign and
equality condition directly.

[pcc:unverified] The [enumeration](principal_complements.py) covers
every nonempty boundary on 78 matrices of order at most 12. For
each of 38 larger matrices it takes the first singleton, both
endpoints in index order, all even indices and the full set.
Field orders 8 and 19 use direct weight graphs and the others use
basis-image incidence. Each partition counts separately. A single
vertex counts as both a singleton and a full boundary.

[pcc:unverified] Python 3.12.14 with Rust 1.78.0 and 1.100.1 gave
identical output for all 42,070 boundaries and 84,140 form checks.

| Field order | Matrices | Boundaries | Singletons | Full sets |
| ---: | ---: | ---: | ---: | ---: |
| 5 | 24 | 160 | 48 | 24 |
| 7 | 48 | 37064 | 240 | 48 |
| 8 | 2 | 5 | 2 | 2 |
| 9 | 32 | 192 | 56 | 32 |
| 19 | 10 | 4649 | 34 | 10 |
| **Total** | **116** | **42070** | **380** | **116** |

<details>
<summary>Boundary response checks by partition</summary>

```text
Q=19 d=1 g=1 N=324 sets=4 singleton=1 full=1
Q=19 d=1 g=3 N=108 sets=4 singleton=1 full=1
Q=19 d=2 g=1 N=81 sets=4 singleton=1 full=1
Q=19 d=2 g=3 N=27 sets=4 singleton=1 full=1
Q=19 d=3 g=1 N=36 sets=4 singleton=1 full=1
Q=19 d=3 g=3 N=12 sets=4095 singleton=12 full=1
Q=19 d=6 g=1 N=9 sets=511 singleton=9 full=1
Q=19 d=6 g=3 N=3 sets=7 singleton=3 full=1
Q=19 d=9 g=1 N=4 sets=15 singleton=4 full=1
Q=19 d=18 g=1 N=1 sets=1 singleton=1 full=1
Q=8 d=1 g=1 N=49 sets=4 singleton=1 full=1
Q=8 d=7 g=1 N=1 sets=1 singleton=1 full=1
Q=5 d=1 g=1 N=16 sets=4 singleton=1 full=1
Q=5 d=2 g=1 N=4 sets=15 singleton=4 full=1
Q=5 d=4 g=1 N=1 sets=1 singleton=1 full=1
Q=5 d=1 g=1 N=16 sets=4 singleton=1 full=1
Q=5 d=2 g=1 N=4 sets=15 singleton=4 full=1
Q=5 d=4 g=1 N=1 sets=1 singleton=1 full=1
Q=5 d=1 g=1 N=16 sets=4 singleton=1 full=1
Q=5 d=2 g=1 N=4 sets=15 singleton=4 full=1
Q=5 d=4 g=1 N=1 sets=1 singleton=1 full=1
Q=5 d=1 g=1 N=16 sets=4 singleton=1 full=1
Q=5 d=2 g=1 N=4 sets=15 singleton=4 full=1
Q=5 d=4 g=1 N=1 sets=1 singleton=1 full=1
Q=5 d=1 g=1 N=16 sets=4 singleton=1 full=1
Q=5 d=2 g=1 N=4 sets=15 singleton=4 full=1
Q=5 d=4 g=1 N=1 sets=1 singleton=1 full=1
Q=5 d=1 g=1 N=16 sets=4 singleton=1 full=1
Q=5 d=2 g=1 N=4 sets=15 singleton=4 full=1
Q=5 d=4 g=1 N=1 sets=1 singleton=1 full=1
Q=5 d=1 g=1 N=16 sets=4 singleton=1 full=1
Q=5 d=2 g=1 N=4 sets=15 singleton=4 full=1
Q=5 d=4 g=1 N=1 sets=1 singleton=1 full=1
Q=5 d=1 g=1 N=16 sets=4 singleton=1 full=1
Q=5 d=2 g=1 N=4 sets=15 singleton=4 full=1
Q=5 d=4 g=1 N=1 sets=1 singleton=1 full=1
Q=7 d=1 g=1 N=36 sets=4 singleton=1 full=1
Q=7 d=1 g=3 N=12 sets=4095 singleton=12 full=1
Q=7 d=2 g=1 N=9 sets=511 singleton=9 full=1
Q=7 d=2 g=3 N=3 sets=7 singleton=3 full=1
Q=7 d=3 g=1 N=4 sets=15 singleton=4 full=1
Q=7 d=6 g=1 N=1 sets=1 singleton=1 full=1
Q=7 d=1 g=1 N=36 sets=4 singleton=1 full=1
Q=7 d=1 g=3 N=12 sets=4095 singleton=12 full=1
Q=7 d=2 g=1 N=9 sets=511 singleton=9 full=1
Q=7 d=2 g=3 N=3 sets=7 singleton=3 full=1
Q=7 d=3 g=1 N=4 sets=15 singleton=4 full=1
Q=7 d=6 g=1 N=1 sets=1 singleton=1 full=1
Q=7 d=1 g=1 N=36 sets=4 singleton=1 full=1
Q=7 d=1 g=3 N=12 sets=4095 singleton=12 full=1
Q=7 d=2 g=1 N=9 sets=511 singleton=9 full=1
Q=7 d=2 g=3 N=3 sets=7 singleton=3 full=1
Q=7 d=3 g=1 N=4 sets=15 singleton=4 full=1
Q=7 d=6 g=1 N=1 sets=1 singleton=1 full=1
Q=7 d=1 g=1 N=36 sets=4 singleton=1 full=1
Q=7 d=1 g=3 N=12 sets=4095 singleton=12 full=1
Q=7 d=2 g=1 N=9 sets=511 singleton=9 full=1
Q=7 d=2 g=3 N=3 sets=7 singleton=3 full=1
Q=7 d=3 g=1 N=4 sets=15 singleton=4 full=1
Q=7 d=6 g=1 N=1 sets=1 singleton=1 full=1
Q=7 d=1 g=1 N=36 sets=4 singleton=1 full=1
Q=7 d=1 g=3 N=12 sets=4095 singleton=12 full=1
Q=7 d=2 g=1 N=9 sets=511 singleton=9 full=1
Q=7 d=2 g=3 N=3 sets=7 singleton=3 full=1
Q=7 d=3 g=1 N=4 sets=15 singleton=4 full=1
Q=7 d=6 g=1 N=1 sets=1 singleton=1 full=1
Q=7 d=1 g=1 N=36 sets=4 singleton=1 full=1
Q=7 d=1 g=3 N=12 sets=4095 singleton=12 full=1
Q=7 d=2 g=1 N=9 sets=511 singleton=9 full=1
Q=7 d=2 g=3 N=3 sets=7 singleton=3 full=1
Q=7 d=3 g=1 N=4 sets=15 singleton=4 full=1
Q=7 d=6 g=1 N=1 sets=1 singleton=1 full=1
Q=7 d=1 g=1 N=36 sets=4 singleton=1 full=1
Q=7 d=1 g=3 N=12 sets=4095 singleton=12 full=1
Q=7 d=2 g=1 N=9 sets=511 singleton=9 full=1
Q=7 d=2 g=3 N=3 sets=7 singleton=3 full=1
Q=7 d=3 g=1 N=4 sets=15 singleton=4 full=1
Q=7 d=6 g=1 N=1 sets=1 singleton=1 full=1
Q=7 d=1 g=1 N=36 sets=4 singleton=1 full=1
Q=7 d=1 g=3 N=12 sets=4095 singleton=12 full=1
Q=7 d=2 g=1 N=9 sets=511 singleton=9 full=1
Q=7 d=2 g=3 N=3 sets=7 singleton=3 full=1
Q=7 d=3 g=1 N=4 sets=15 singleton=4 full=1
Q=7 d=6 g=1 N=1 sets=1 singleton=1 full=1
Q=9 d=1 g=1 N=64 sets=4 singleton=1 full=1
Q=9 d=2 g=1 N=16 sets=4 singleton=1 full=1
Q=9 d=4 g=1 N=4 sets=15 singleton=4 full=1
Q=9 d=8 g=1 N=1 sets=1 singleton=1 full=1
Q=9 d=1 g=1 N=64 sets=4 singleton=1 full=1
Q=9 d=2 g=1 N=16 sets=4 singleton=1 full=1
Q=9 d=4 g=1 N=4 sets=15 singleton=4 full=1
Q=9 d=8 g=1 N=1 sets=1 singleton=1 full=1
Q=9 d=1 g=1 N=64 sets=4 singleton=1 full=1
Q=9 d=2 g=1 N=16 sets=4 singleton=1 full=1
Q=9 d=4 g=1 N=4 sets=15 singleton=4 full=1
Q=9 d=8 g=1 N=1 sets=1 singleton=1 full=1
Q=9 d=1 g=1 N=64 sets=4 singleton=1 full=1
Q=9 d=2 g=1 N=16 sets=4 singleton=1 full=1
Q=9 d=4 g=1 N=4 sets=15 singleton=4 full=1
Q=9 d=8 g=1 N=1 sets=1 singleton=1 full=1
Q=9 d=1 g=1 N=64 sets=4 singleton=1 full=1
Q=9 d=2 g=1 N=16 sets=4 singleton=1 full=1
Q=9 d=4 g=1 N=4 sets=15 singleton=4 full=1
Q=9 d=8 g=1 N=1 sets=1 singleton=1 full=1
Q=9 d=1 g=1 N=64 sets=4 singleton=1 full=1
Q=9 d=2 g=1 N=16 sets=4 singleton=1 full=1
Q=9 d=4 g=1 N=4 sets=15 singleton=4 full=1
Q=9 d=8 g=1 N=1 sets=1 singleton=1 full=1
Q=9 d=1 g=1 N=64 sets=4 singleton=1 full=1
Q=9 d=2 g=1 N=16 sets=4 singleton=1 full=1
Q=9 d=4 g=1 N=4 sets=15 singleton=4 full=1
Q=9 d=8 g=1 N=1 sets=1 singleton=1 full=1
Q=9 d=1 g=1 N=64 sets=4 singleton=1 full=1
Q=9 d=2 g=1 N=16 sets=4 singleton=1 full=1
Q=9 d=4 g=1 N=4 sets=15 singleton=4 full=1
Q=9 d=8 g=1 N=1 sets=1 singleton=1 full=1
matrices=116 sets=42070 singleton=380 full=116 forms=84140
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
sha256sum BoundaryFlux.lean FluxEnergy.lean FluxSigns.lean FluxFamilies.lean boundary_flux.py harmonic_measure.py principal_complements.py green_matrix.py laplacian_cofactors.py characteristic_polynomial.py weighted_quotient.rs MeasureFamilies.lean
python3 -B boundary_flux.py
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
    BoundaryFlux FluxEnergy FluxSigns FluxFamilies
do
  lake env lean -R "$study" -o "$build/$module.olean" "$study/$module.lean"
done
lake env leanchecker -v BoundaryFlux FluxEnergy FluxSigns FluxFamilies
```

<details>
<summary>Source digests, axiom reports and kernel replay</summary>

```text
7b8376a7ee59537128b1d2a87dd39d7d00a0b8a2140ead716541e00514aa422a  BoundaryFlux.lean
6e1208181fef001bef9bc77351e5a2edd29e65caaf2381028ed79155b767da23  FluxEnergy.lean
1fb4b281817a4b6310d2d7e7bbd744f8ae2b9bac34881ae152855dc8311f6b52  FluxSigns.lean
d075fce9b6147cfb9f2654381f2431c4854a7fef2b51a2b4f1640c8257ee8402  FluxFamilies.lean
5bd97cb38138b36ad62e8dd75c9495c4240bf3217dcc2ba00fcf4554dddf2bec  boundary_flux.py
0e9e6d6a40096b85658dba60db948a605f77507558c116932f84976549fdb1f0  harmonic_measure.py
39eb02956e4368ae014fa2ab27801f296eb46af706747545fbbd702afc3b6551  principal_complements.py
e6734ec13b3dad4e0afaaa29ba1372876b4bd488cb65c9a6eddf3cbe974de66f  green_matrix.py
29547fbd554f583b4adf6ccd6c5b21207425482e540367dbd301716af57a1cd4  laplacian_cofactors.py
2326ad9041e70531c42d681d784ac7e884a8184a9c71bf0dbec42dc9d3f4e754  characteristic_polynomial.py
dfd3b7df3a3dfd5563da4176b95f504d08b5fbfac1452d765b0ff6324da68967  weighted_quotient.rs
678d26d586a120522658208a37f44fbdb70d818c7f887f6aefd292800a421e09  MeasureFamilies.lean

'ChebyshevLocal.Effective.flux_column' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.flux_row' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.flux_factor' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.flux_semidefinite' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.flux_symmetric' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.flux_energy' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.flux_energy_zero' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.flux_sum' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.flux_offdiag' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.flux_singleton' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.flux_full' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.quotient_flux' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.small_flux' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.large_flux' depends on axioms: [propext, Classical.choice, Quot.sound]
replaying FluxFamilies
replaying FluxSigns
replaying FluxEnergy
replaying BoundaryFlux
```

</details>
