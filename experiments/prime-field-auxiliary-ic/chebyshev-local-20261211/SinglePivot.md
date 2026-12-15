# Adding one boundary vertex

Let $K$ be a finite field, $D\le K^\times$ a subgroup and $h$ a
three-cycle conjugate to its inverse in $H\le S_4$. Use either
weighted quotient family $A_D$ or $B_D$. For a nonempty boundary
$S$, write $M_S$ for the [harmonic measure](HarmonicMeasure.md)
and $\Lambda_S=LM_S$ for the [response](BoundaryFlux.md).
All matrices have the full vertex index set.

**Adding a single vertex changes both matrices by rank one.**
For $j\notin S$ put $T=S\cup\{j\}$, $m=M_T e_j$, $v=\Lambda_T e_j$
and $c=(\Lambda_T)_{jj}$. Then $c>0$ and

$$
M_T-M_S=\frac{m v^\top}{c},\qquad
\Lambda_T-\Lambda_S=\frac{v v^\top}{c}.
$$

In particular, for rational data $f$ the entire increase in energy
$E_S(f)=f^\top\Lambda_S f$ is determined by one flux value and $c$.

$$
E_T(f)-E_S(f)=\frac{((\Lambda_T f)_j)^2}{c}.
$$

## Derivation

The [strict coordinate test](NestedFlux.md) gives
$E_T(e_j)>E_S(e_j)=0$, so $c>0$. For any matrix $A$ with zero
columns outside $T$, consider $A(I-M_S)$. The rows of $I-M_S$
on $S$ are zero. In the product only the term indexed by $j$
can therefore survive. Writing $r^\top=e_j^\top(I-M_S)$ gives

$$
A-A M_S=(A e_j)r^\top.
$$

Take $A=\Lambda_T$. The mixed product $\Lambda_T M_S=\Lambda_S$
has a zero row at $j$. Reading the new row gives
$e_j^\top\Lambda_T=c r^\top$. By symmetry $r^\top=v^\top/c$.
Substitution yields the response formula. Taking $A=M_T$ and
using $M_T M_S=M_S$ gives the harmonic measure formula.

Each outer product has rank at most one. The two differences
have diagonal entries $1$ and $c$, respectively, at $j$. These
nonzero minors give the matching rank lower bounds. Finally the
response quadratic form is $(v^\top f)^2/c$ and symmetry gives
$v^\top f=(\Lambda_T f)_j$.

## A weighted path

[pcc:unverified] On the three-vertex path with successive weights
$2,3$, prescribe endpoint values $a,b$ and then add the middle
vertex with value $x$. The original middle value is $(2a+3b)/5$.
The new flux is $5x-2a-3b$ and the diagonal entry is $5$.
The energy increase is therefore

$$
2(a-x)^2+3(x-b)^2-\frac65(a-b)^2
=\frac{(5x-2a-3b)^2}{5}.
$$

| Lean source | Results |
| --- | --- |
| [SinglePivot](SinglePivot.lean) | Positive diagonal, reduction to one column and normalized response row |
| [SingleUpdate](SingleUpdate.lean) | Both outer products |
| [SingleRank](SingleRank.lean) | Exact ranks via nonzero diagonal minors |
| [SingleEnergy](SingleEnergy.lean) | Energy increase for arbitrary rational data |
| [SingleFamilies](SingleFamilies.lean) | `small_single_update` and `large_single_update` |

## Independent integer checks

The [verifier](single_flux.py) obtains $A=sM_S$ and $B=uM_T$ by
[interior elimination](harmonic_measure.py) with positive integer
denominators $s,u$. Each extension is checked against its boundary
conditions and harmonic equations. Set $R=LA$, $F=LB$ and $p=F_{jj}$.
The program checks $p>0$, symmetry of the new row and column of
$F$, and every entry of the identities

$$
p(sB-uA)=s(B e_j)(e_j^\top F),\qquad
p(sF-uR)=s(F e_j)(e_j^\top F).
$$

It checks the new diagonal entries of the unscaled differences
$sB-uA$ and $sF-uR$ against $su$ and $sp$. Together with the
outer products these certify both ranks. For $f_i=(-1)^i(2i+1)$
it separately computes $f^\top R f$, $f^\top F f$ and $Ff$ and
checks $p(s f^\top F f-u f^\top R f)=s((Ff)_j)^2$.

[pcc:unverified] For each matrix of order $n\le12$ the test covers
every nonempty boundary and each missing vertex. This gives
$n(2^{n-1}-1)$ updates, including zero for a one-vertex matrix.
For larger orders the test adds the last vertex to the first
singleton, vertex 1 to the even indices and the last vertex to all
other vertices. Indices start at zero. Each partition counts
separately. Field orders 8 and 19 use direct weight graphs and
the remaining orders use basis-image incidence.

[pcc:unverified] Python 3.12.14 with Rust 1.78.0 and 1.100.1 gave
identical output over 242,626 updates. The exhaustive column covers
78 matrices and the sampled column covers 38.

| Field order | Matrices | Exhaustive | Sampled |
| ---: | ---: | ---: | ---: |
| 5 | 24 | 224 | 24 |
| 7 | 48 | 215168 | 24 |
| 8 | 2 | 0 | 3 |
| 9 | 32 | 224 | 48 |
| 19 | 10 | 26896 | 15 |
| **Total** | **116** | **242512** | **114** |

<details>
<summary>Single-vertex updates by partition</summary>

```text
Q=19 d=1 g=1 N=324 updates=3
Q=19 d=1 g=3 N=108 updates=3
Q=19 d=2 g=1 N=81 updates=3
Q=19 d=2 g=3 N=27 updates=3
Q=19 d=3 g=1 N=36 updates=3
Q=19 d=3 g=3 N=12 updates=24564
Q=19 d=6 g=1 N=9 updates=2295
Q=19 d=6 g=3 N=3 updates=9
Q=19 d=9 g=1 N=4 updates=28
Q=19 d=18 g=1 N=1 updates=0
Q=8 d=1 g=1 N=49 updates=3
Q=8 d=7 g=1 N=1 updates=0
Q=5 d=1 g=1 N=16 updates=3
Q=5 d=2 g=1 N=4 updates=28
Q=5 d=4 g=1 N=1 updates=0
Q=5 d=1 g=1 N=16 updates=3
Q=5 d=2 g=1 N=4 updates=28
Q=5 d=4 g=1 N=1 updates=0
Q=5 d=1 g=1 N=16 updates=3
Q=5 d=2 g=1 N=4 updates=28
Q=5 d=4 g=1 N=1 updates=0
Q=5 d=1 g=1 N=16 updates=3
Q=5 d=2 g=1 N=4 updates=28
Q=5 d=4 g=1 N=1 updates=0
Q=5 d=1 g=1 N=16 updates=3
Q=5 d=2 g=1 N=4 updates=28
Q=5 d=4 g=1 N=1 updates=0
Q=5 d=1 g=1 N=16 updates=3
Q=5 d=2 g=1 N=4 updates=28
Q=5 d=4 g=1 N=1 updates=0
Q=5 d=1 g=1 N=16 updates=3
Q=5 d=2 g=1 N=4 updates=28
Q=5 d=4 g=1 N=1 updates=0
Q=5 d=1 g=1 N=16 updates=3
Q=5 d=2 g=1 N=4 updates=28
Q=5 d=4 g=1 N=1 updates=0
Q=7 d=1 g=1 N=36 updates=3
Q=7 d=1 g=3 N=12 updates=24564
Q=7 d=2 g=1 N=9 updates=2295
Q=7 d=2 g=3 N=3 updates=9
Q=7 d=3 g=1 N=4 updates=28
Q=7 d=6 g=1 N=1 updates=0
Q=7 d=1 g=1 N=36 updates=3
Q=7 d=1 g=3 N=12 updates=24564
Q=7 d=2 g=1 N=9 updates=2295
Q=7 d=2 g=3 N=3 updates=9
Q=7 d=3 g=1 N=4 updates=28
Q=7 d=6 g=1 N=1 updates=0
Q=7 d=1 g=1 N=36 updates=3
Q=7 d=1 g=3 N=12 updates=24564
Q=7 d=2 g=1 N=9 updates=2295
Q=7 d=2 g=3 N=3 updates=9
Q=7 d=3 g=1 N=4 updates=28
Q=7 d=6 g=1 N=1 updates=0
Q=7 d=1 g=1 N=36 updates=3
Q=7 d=1 g=3 N=12 updates=24564
Q=7 d=2 g=1 N=9 updates=2295
Q=7 d=2 g=3 N=3 updates=9
Q=7 d=3 g=1 N=4 updates=28
Q=7 d=6 g=1 N=1 updates=0
Q=7 d=1 g=1 N=36 updates=3
Q=7 d=1 g=3 N=12 updates=24564
Q=7 d=2 g=1 N=9 updates=2295
Q=7 d=2 g=3 N=3 updates=9
Q=7 d=3 g=1 N=4 updates=28
Q=7 d=6 g=1 N=1 updates=0
Q=7 d=1 g=1 N=36 updates=3
Q=7 d=1 g=3 N=12 updates=24564
Q=7 d=2 g=1 N=9 updates=2295
Q=7 d=2 g=3 N=3 updates=9
Q=7 d=3 g=1 N=4 updates=28
Q=7 d=6 g=1 N=1 updates=0
Q=7 d=1 g=1 N=36 updates=3
Q=7 d=1 g=3 N=12 updates=24564
Q=7 d=2 g=1 N=9 updates=2295
Q=7 d=2 g=3 N=3 updates=9
Q=7 d=3 g=1 N=4 updates=28
Q=7 d=6 g=1 N=1 updates=0
Q=7 d=1 g=1 N=36 updates=3
Q=7 d=1 g=3 N=12 updates=24564
Q=7 d=2 g=1 N=9 updates=2295
Q=7 d=2 g=3 N=3 updates=9
Q=7 d=3 g=1 N=4 updates=28
Q=7 d=6 g=1 N=1 updates=0
Q=9 d=1 g=1 N=64 updates=3
Q=9 d=2 g=1 N=16 updates=3
Q=9 d=4 g=1 N=4 updates=28
Q=9 d=8 g=1 N=1 updates=0
Q=9 d=1 g=1 N=64 updates=3
Q=9 d=2 g=1 N=16 updates=3
Q=9 d=4 g=1 N=4 updates=28
Q=9 d=8 g=1 N=1 updates=0
Q=9 d=1 g=1 N=64 updates=3
Q=9 d=2 g=1 N=16 updates=3
Q=9 d=4 g=1 N=4 updates=28
Q=9 d=8 g=1 N=1 updates=0
Q=9 d=1 g=1 N=64 updates=3
Q=9 d=2 g=1 N=16 updates=3
Q=9 d=4 g=1 N=4 updates=28
Q=9 d=8 g=1 N=1 updates=0
Q=9 d=1 g=1 N=64 updates=3
Q=9 d=2 g=1 N=16 updates=3
Q=9 d=4 g=1 N=4 updates=28
Q=9 d=8 g=1 N=1 updates=0
Q=9 d=1 g=1 N=64 updates=3
Q=9 d=2 g=1 N=16 updates=3
Q=9 d=4 g=1 N=4 updates=28
Q=9 d=8 g=1 N=1 updates=0
Q=9 d=1 g=1 N=64 updates=3
Q=9 d=2 g=1 N=16 updates=3
Q=9 d=4 g=1 N=4 updates=28
Q=9 d=8 g=1 N=1 updates=0
Q=9 d=1 g=1 N=64 updates=3
Q=9 d=2 g=1 N=16 updates=3
Q=9 d=4 g=1 N=4 updates=28
Q=9 d=8 g=1 N=1 updates=0
matrices=116 exhaustive=242512 sampled=114 updates=242626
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
sha256sum SinglePivot.lean SingleUpdate.lean SingleRank.lean SingleEnergy.lean SingleFamilies.lean single_flux.py boundary_flux.py harmonic_measure.py principal_complements.py green_matrix.py laplacian_cofactors.py characteristic_polynomial.py weighted_quotient.rs NestedFluxFamilies.lean
python3 -B single_flux.py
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
    SinglePivot SingleUpdate SingleRank SingleEnergy SingleFamilies
do
  lake env lean -R "$study" -o "$build/$module.olean" "$study/$module.lean"
done
lake env leanchecker -v SinglePivot SingleUpdate SingleRank SingleEnergy SingleFamilies
```

<details>
<summary>Source digests, axiom reports and kernel replay</summary>

```text
7dbbd36475251d021f3dc38488c29b274294537a7a1807628f2e4cd930f785f5  SinglePivot.lean
5a20007468edb45506560787aa2af50780b7dfc354f9ffa5ab57d49b26e169af  SingleUpdate.lean
8b62be67cac44769c8ad60df2548e36bac91de0d7ce682e31773daf00ed59c2f  SingleRank.lean
b91ceed863c2f289e13d7c90d3c80251b7c8eaed5f8f0e03a72cedc9d4f9b1bd  SingleEnergy.lean
38fbd86adafcbf85e595f87f227301eca884c43c738c599a5f71a398d7bed3a6  SingleFamilies.lean
ea0fb6010d441b4ddff2f72de3151b4e4f520dccafaf66f79fba27a55c8d02d2  single_flux.py
5bd97cb38138b36ad62e8dd75c9495c4240bf3217dcc2ba00fcf4554dddf2bec  boundary_flux.py
0e9e6d6a40096b85658dba60db948a605f77507558c116932f84976549fdb1f0  harmonic_measure.py
39eb02956e4368ae014fa2ab27801f296eb46af706747545fbbd702afc3b6551  principal_complements.py
e6734ec13b3dad4e0afaaa29ba1372876b4bd488cb65c9a6eddf3cbe974de66f  green_matrix.py
29547fbd554f583b4adf6ccd6c5b21207425482e540367dbd301716af57a1cd4  laplacian_cofactors.py
2326ad9041e70531c42d681d784ac7e884a8184a9c71bf0dbec42dc9d3f4e754  characteristic_polynomial.py
dfd3b7df3a3dfd5563da4176b95f504d08b5fbfac1452d765b0ff6324da68967  weighted_quotient.rs
5de69f74620d093a340747b4c202465e31d2f01d6b9465f35c02a9cc5f5213b0  NestedFluxFamilies.lean

'ChebyshevLocal.Effective.flux_pivot_positive' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.single_projection_difference' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.flux_pivot_row' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.measure_single_update' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.flux_single_update' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.one_le_rank_of_diagonal' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.measure_single_rank' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.flux_single_rank' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.flux_single_energy' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.quotient_single_update' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.small_single_update' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.large_single_update' depends on axioms: [propext, Classical.choice, Quot.sound]
replaying SingleFamilies
replaying SingleEnergy
replaying SingleRank
replaying SingleUpdate
replaying SinglePivot
```

</details>
