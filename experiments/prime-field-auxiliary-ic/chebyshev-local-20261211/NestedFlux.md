# Energy comparison for nested boundaries

Let $K$ be a finite field, $D\le K^\times$ a subgroup and $h$ a
three-cycle conjugate to its inverse in $H\le S_4$. For either
quotient family $A_D$ or $B_D$, let $V$ denote the vertices and
$L$ the weighted Laplacian. For a nonempty boundary $S$ write
$M_S$ for [harmonic extension](HarmonicMeasure.md),
$\Lambda_S=LM_S$ for [boundary response](BoundaryFlux.md) and
$E_S(f)=f^\top\Lambda_S f$ for the energy of the extension.

**Enlarging the boundary from $S$ to $T$ can only raise the minimum
energy for the same rational data $f$.** The increase is exactly
the energy of the difference of the extensions. It is zero if and
only if the new boundary vertices all carry zero net flux.

## Response difference

Fix $\varnothing\ne S\subseteq T\subseteq V$. The nested projection
law $M_T M_S=M_S$ gives $\Lambda_T M_S=\Lambda_S$ after left
multiplication by $L$. Transposing and using symmetry gives
$M_S^\top\Lambda_T=\Lambda_S$. The other projection order
$M_S M_T=M_S$ likewise gives $M_T^\top\Lambda_S=\Lambda_S$.

Set $P=M_T-M_S$. The response factorization and the two cross
terms just computed give

$$
P^\top L P
= M_T^\top\Lambda_T-M_T^\top\Lambda_S
  -M_S^\top\Lambda_T+M_S^\top\Lambda_S
=\Lambda_T-\Lambda_S.
$$

This difference is positive semidefinite because $L$ is. Thus

$$
E_T(f)-E_S(f)=\mathcal E(Pf)\ge0.
$$

The Lean proof also obtains this scalar identity from the
[Dirichlet principle](HarmonicExtension.md), using $M_T f$ as a
competitor for the problem on $S$.

## Equality and strict increase

[pcc:unverified] The vector $Pf$ vanishes on $S$. If its energy vanishes it must
be constant, hence zero since $S$ is nonempty. This proves the
first equivalence below.

$$
E_T(f)=E_S(f)
\iff M_T f=M_S f
\iff (\Lambda_T f)_i=0\quad\text{for all }i\in T\setminus S.
$$

Indeed $M_S f$ is harmonic at all newly added vertices. Conversely,
if $M_T f$ has zero flux there, it is harmonic everywhere outside
$S$ and already has the required values on $S$. Uniqueness forces
the two extensions to agree.

For any $j\in T\setminus S$, the coordinate vector $e_j$ is zero
on $S$, so $M_S e_j=0$. At $j$ the larger extension has value one.
Consequently $E_T(e_j)>E_S(e_j)$. Prescribing data
already harmonic off $S$ gives equality even for a proper enlargement.

## Example with two added vertices

[pcc:unverified] Take a path with successive edge weights $2,3,5$,
boundary $S=\{0,3\}$ and $T$ the full path. The nonconstant data
$f=(31,-89,-169,-217)$ give equal energies. The three edge flows
are $2\cdot120=3\cdot80=5\cdot48=240$, so both interior fluxes
vanish. Raising just $f_1$ by one leaves the smaller extension
unchanged. The difference of the two extensions is now $e_1$, so
the energy increase is $2+3=5$.

| Lean source | Results |
| --- | --- |
| [NestedFlux](NestedFlux.lean) | Both mixed products, factorization and positive semidefiniteness |
| [NestedEnergy](NestedEnergy.lean) | Exact energy difference and both equality criteria |
| [StrictFlux](StrictFlux.lean) | Strict increase at each new coordinate and existence of a witness |
| [NestedFluxFamilies](NestedFluxFamilies.lean) | Monotonicity, `small_nested_flux` and `large_nested_flux` |

## Independent exact checks

The [verifier](nested_flux.py) constructs both extensions from
[interior elimination](harmonic_measure.py) and checks their
boundary values and harmonic equations. Let $A=sM_S$, $B=uM_T$
be the integer numerators with positive denominators $s,u$. The
program forms $R=LA$ and $F=LB$ and checks both $FA=uR$ and
$A^\top F=uR$ by separate matrix products.

For $d=\operatorname{lcm}(s,u)$, form the integer differences
$X=(d/u)B-(d/s)A$ and $Y=(d/u)F-(d/s)R$. The check is
$X^\top L X=dY$. This compares the full matrices, so it covers
the quadratic identity for all data on each pair.

For the strict test, choose the first new vertex $j$ in index order.
The verifier requires $Y_{jj}>0$, a nonzero column $Xe_j$ and a
nonzero entry of $Fe_j$ among the new vertices. For the equality
test, set $v_i=(-1)^i(2i+1)$ with indices starting at zero and
take $f=Av$. This is a scaled extension from $S$. The tests require
$f^\top Y f=0$, $Xf=0$ and vanishing of $Ff$ at every new vertex.

[pcc:unverified] On the 78 matrices of order $n\le12$, the
[enumeration](principal_complements.py) takes every nonempty
boundary and adds each missing vertex in turn. This gives
$n(2^{n-1}-1)$ strict pairs per matrix, totaling 242,512. On 38
larger matrices, it checks every strict inclusion among the first
singleton, the pair of endpoints in index order, the even indices
and the full set. These contribute another 193 pairs, some adding
multiple vertices. Each quotient partition counts separately.

[pcc:unverified] Python 3.12.14 with Rust 1.78.0 and 1.100.1 produced
identical output. All 242,705 pairs passed both the equality and
strict tests. Field orders 8 and 19 use direct weight graphs and
the remaining orders use basis-image incidence.

| Field order | Matrices | Boundaries | Strict nested pairs |
| ---: | ---: | ---: | ---: |
| 5 | 24 | 160 | 264 |
| 7 | 48 | 37064 | 215208 |
| 8 | 2 | 5 | 6 |
| 9 | 32 | 192 | 304 |
| 19 | 10 | 4649 | 26923 |
| **Total** | **116** | **42070** | **242705** |

<details>
<summary>Nested response checks by partition</summary>

```text
Q=19 d=1 g=1 N=324 sets=4 nested=5
Q=19 d=1 g=3 N=108 sets=4 nested=5
Q=19 d=2 g=1 N=81 sets=4 nested=6
Q=19 d=2 g=3 N=27 sets=4 nested=6
Q=19 d=3 g=1 N=36 sets=4 nested=5
Q=19 d=3 g=3 N=12 sets=4095 nested=24564
Q=19 d=6 g=1 N=9 sets=511 nested=2295
Q=19 d=6 g=3 N=3 sets=7 nested=9
Q=19 d=9 g=1 N=4 sets=15 nested=28
Q=19 d=18 g=1 N=1 sets=1 nested=0
Q=8 d=1 g=1 N=49 sets=4 nested=6
Q=8 d=7 g=1 N=1 sets=1 nested=0
Q=5 d=1 g=1 N=16 sets=4 nested=5
Q=5 d=2 g=1 N=4 sets=15 nested=28
Q=5 d=4 g=1 N=1 sets=1 nested=0
Q=5 d=1 g=1 N=16 sets=4 nested=5
Q=5 d=2 g=1 N=4 sets=15 nested=28
Q=5 d=4 g=1 N=1 sets=1 nested=0
Q=5 d=1 g=1 N=16 sets=4 nested=5
Q=5 d=2 g=1 N=4 sets=15 nested=28
Q=5 d=4 g=1 N=1 sets=1 nested=0
Q=5 d=1 g=1 N=16 sets=4 nested=5
Q=5 d=2 g=1 N=4 sets=15 nested=28
Q=5 d=4 g=1 N=1 sets=1 nested=0
Q=5 d=1 g=1 N=16 sets=4 nested=5
Q=5 d=2 g=1 N=4 sets=15 nested=28
Q=5 d=4 g=1 N=1 sets=1 nested=0
Q=5 d=1 g=1 N=16 sets=4 nested=5
Q=5 d=2 g=1 N=4 sets=15 nested=28
Q=5 d=4 g=1 N=1 sets=1 nested=0
Q=5 d=1 g=1 N=16 sets=4 nested=5
Q=5 d=2 g=1 N=4 sets=15 nested=28
Q=5 d=4 g=1 N=1 sets=1 nested=0
Q=5 d=1 g=1 N=16 sets=4 nested=5
Q=5 d=2 g=1 N=4 sets=15 nested=28
Q=5 d=4 g=1 N=1 sets=1 nested=0
Q=7 d=1 g=1 N=36 sets=4 nested=5
Q=7 d=1 g=3 N=12 sets=4095 nested=24564
Q=7 d=2 g=1 N=9 sets=511 nested=2295
Q=7 d=2 g=3 N=3 sets=7 nested=9
Q=7 d=3 g=1 N=4 sets=15 nested=28
Q=7 d=6 g=1 N=1 sets=1 nested=0
Q=7 d=1 g=1 N=36 sets=4 nested=5
Q=7 d=1 g=3 N=12 sets=4095 nested=24564
Q=7 d=2 g=1 N=9 sets=511 nested=2295
Q=7 d=2 g=3 N=3 sets=7 nested=9
Q=7 d=3 g=1 N=4 sets=15 nested=28
Q=7 d=6 g=1 N=1 sets=1 nested=0
Q=7 d=1 g=1 N=36 sets=4 nested=5
Q=7 d=1 g=3 N=12 sets=4095 nested=24564
Q=7 d=2 g=1 N=9 sets=511 nested=2295
Q=7 d=2 g=3 N=3 sets=7 nested=9
Q=7 d=3 g=1 N=4 sets=15 nested=28
Q=7 d=6 g=1 N=1 sets=1 nested=0
Q=7 d=1 g=1 N=36 sets=4 nested=5
Q=7 d=1 g=3 N=12 sets=4095 nested=24564
Q=7 d=2 g=1 N=9 sets=511 nested=2295
Q=7 d=2 g=3 N=3 sets=7 nested=9
Q=7 d=3 g=1 N=4 sets=15 nested=28
Q=7 d=6 g=1 N=1 sets=1 nested=0
Q=7 d=1 g=1 N=36 sets=4 nested=5
Q=7 d=1 g=3 N=12 sets=4095 nested=24564
Q=7 d=2 g=1 N=9 sets=511 nested=2295
Q=7 d=2 g=3 N=3 sets=7 nested=9
Q=7 d=3 g=1 N=4 sets=15 nested=28
Q=7 d=6 g=1 N=1 sets=1 nested=0
Q=7 d=1 g=1 N=36 sets=4 nested=5
Q=7 d=1 g=3 N=12 sets=4095 nested=24564
Q=7 d=2 g=1 N=9 sets=511 nested=2295
Q=7 d=2 g=3 N=3 sets=7 nested=9
Q=7 d=3 g=1 N=4 sets=15 nested=28
Q=7 d=6 g=1 N=1 sets=1 nested=0
Q=7 d=1 g=1 N=36 sets=4 nested=5
Q=7 d=1 g=3 N=12 sets=4095 nested=24564
Q=7 d=2 g=1 N=9 sets=511 nested=2295
Q=7 d=2 g=3 N=3 sets=7 nested=9
Q=7 d=3 g=1 N=4 sets=15 nested=28
Q=7 d=6 g=1 N=1 sets=1 nested=0
Q=7 d=1 g=1 N=36 sets=4 nested=5
Q=7 d=1 g=3 N=12 sets=4095 nested=24564
Q=7 d=2 g=1 N=9 sets=511 nested=2295
Q=7 d=2 g=3 N=3 sets=7 nested=9
Q=7 d=3 g=1 N=4 sets=15 nested=28
Q=7 d=6 g=1 N=1 sets=1 nested=0
Q=9 d=1 g=1 N=64 sets=4 nested=5
Q=9 d=2 g=1 N=16 sets=4 nested=5
Q=9 d=4 g=1 N=4 sets=15 nested=28
Q=9 d=8 g=1 N=1 sets=1 nested=0
Q=9 d=1 g=1 N=64 sets=4 nested=5
Q=9 d=2 g=1 N=16 sets=4 nested=5
Q=9 d=4 g=1 N=4 sets=15 nested=28
Q=9 d=8 g=1 N=1 sets=1 nested=0
Q=9 d=1 g=1 N=64 sets=4 nested=5
Q=9 d=2 g=1 N=16 sets=4 nested=5
Q=9 d=4 g=1 N=4 sets=15 nested=28
Q=9 d=8 g=1 N=1 sets=1 nested=0
Q=9 d=1 g=1 N=64 sets=4 nested=5
Q=9 d=2 g=1 N=16 sets=4 nested=5
Q=9 d=4 g=1 N=4 sets=15 nested=28
Q=9 d=8 g=1 N=1 sets=1 nested=0
Q=9 d=1 g=1 N=64 sets=4 nested=5
Q=9 d=2 g=1 N=16 sets=4 nested=5
Q=9 d=4 g=1 N=4 sets=15 nested=28
Q=9 d=8 g=1 N=1 sets=1 nested=0
Q=9 d=1 g=1 N=64 sets=4 nested=5
Q=9 d=2 g=1 N=16 sets=4 nested=5
Q=9 d=4 g=1 N=4 sets=15 nested=28
Q=9 d=8 g=1 N=1 sets=1 nested=0
Q=9 d=1 g=1 N=64 sets=4 nested=5
Q=9 d=2 g=1 N=16 sets=4 nested=5
Q=9 d=4 g=1 N=4 sets=15 nested=28
Q=9 d=8 g=1 N=1 sets=1 nested=0
Q=9 d=1 g=1 N=64 sets=4 nested=5
Q=9 d=2 g=1 N=16 sets=4 nested=5
Q=9 d=4 g=1 N=4 sets=15 nested=28
Q=9 d=8 g=1 N=1 sets=1 nested=0
matrices=116 sets=42070 nested=242705 strict=242705 equal=242705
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
sha256sum NestedFlux.lean NestedEnergy.lean StrictFlux.lean NestedFluxFamilies.lean nested_flux.py boundary_flux.py harmonic_measure.py principal_complements.py green_matrix.py laplacian_cofactors.py characteristic_polynomial.py weighted_quotient.rs FluxFamilies.lean
python3 -B nested_flux.py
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
    NestedFlux NestedEnergy StrictFlux NestedFluxFamilies
do
  lake env lean -R "$study" -o "$build/$module.olean" "$study/$module.lean"
done
lake env leanchecker -v NestedFlux NestedEnergy StrictFlux NestedFluxFamilies
```

<details>
<summary>Source digests, axiom reports and kernel replay</summary>

```text
a9b18dad8f17756b699f26d6d24069d1c177495b2dd97f1df6720caa892a2ac2  NestedFlux.lean
49c5851c312e9c206c682cdbd1627286148848d4de263caa5914bb1cd5989a0c  NestedEnergy.lean
04894d7e27441acfeeeabcdfa770e93708c628171d21ad2e6da7f343fd6bd11a  StrictFlux.lean
5de69f74620d093a340747b4c202465e31d2f01d6b9465f35c02a9cc5f5213b0  NestedFluxFamilies.lean
6ba41cc2cb14d58a8fabcbf5efd9a1a4cf35b5be515f7991a67a0d6f5ae9c602  nested_flux.py
5bd97cb38138b36ad62e8dd75c9495c4240bf3217dcc2ba00fcf4554dddf2bec  boundary_flux.py
0e9e6d6a40096b85658dba60db948a605f77507558c116932f84976549fdb1f0  harmonic_measure.py
39eb02956e4368ae014fa2ab27801f296eb46af706747545fbbd702afc3b6551  principal_complements.py
e6734ec13b3dad4e0afaaa29ba1372876b4bd488cb65c9a6eddf3cbe974de66f  green_matrix.py
29547fbd554f583b4adf6ccd6c5b21207425482e540367dbd301716af57a1cd4  laplacian_cofactors.py
2326ad9041e70531c42d681d784ac7e884a8184a9c71bf0dbec42dc9d3f4e754  characteristic_polynomial.py
dfd3b7df3a3dfd5563da4176b95f504d08b5fbfac1452d765b0ff6324da68967  weighted_quotient.rs
d075fce9b6147cfb9f2654381f2431c4854a7fef2b51a2b4f1640c8257ee8402  FluxFamilies.lean

'ChebyshevLocal.Effective.flux_mixed' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.flux_gap_factor' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.flux_gap_semidefinite' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.flux_energy_difference' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.flux_energy_same' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.flux_energy_iff_zero_new' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.flux_strict_coordinate' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.flux_strict_witness' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.flux_energy_monotone' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.quotient_nested_flux' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.small_nested_flux' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.large_nested_flux' depends on axioms: [propext, Classical.choice, Quot.sound]
replaying NestedFluxFamilies
replaying StrictFlux
replaying NestedEnergy
replaying NestedFlux
```

</details>
