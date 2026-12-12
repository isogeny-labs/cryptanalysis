# Harmonic measure on the weighted quotients

Let $K$ be a finite field of order $Q\ge5$, $D\le K^\times$ a subgroup,
and $h$ a three-cycle conjugate to its inverse in $H\le S_4$.
Take either quotient family $A_D$ or $B_D$, with vertex set $V$
and weighted Laplacian $L$. Fix a nonempty boundary $S\subseteq V$.

**Each vertex has a probability distribution on the boundary.**
Its average of any rational boundary data gives the value of the
[harmonic extension](HarmonicExtension.md) at that vertex.

## Matrix and dimension

[pcc:unverified] Let $P_S$ be the diagonal indicator of $S$. Form $A_S$ by replacing
the rows of $L$ indexed by $S$ with the corresponding identity rows.
The [positive interior determinant](DirichletEnergy.md) makes $A_S$
invertible. The extension of $f$ solves $A_S u=P_S f$, so the
harmonic measure matrix is

$$
M_S=A_S^{-1}P_S,\qquad u=M_S f.
$$

Column $j$ extends the coordinate function at $j$. Nonnegativity
follows from the lower bound on harmonic functions. The boundary
rows are identity rows, and columns outside $S$ vanish because
$P_S$ kills those coordinates. Extending constant data equal to
one gives one everywhere by the upper and lower bounds. Thus
every row sums to one.

The diagonal of $M_S$ is the indicator of $S$, so its trace is
$|S|$. Left multiplication by $A_S$ preserves rank and gives
$P_S$, so the rank also equals $|S|$. A full boundary gives
$M_V=I$. If $S=\{b\}$, every row equals $e_b^\top$.

## Why both products agree

[pcc:unverified] For $S\subseteq T\subseteq V$, the extension $M_T f$ agrees
with $f$ on $S$. Hence $M_S M_T f=M_S f$ by uniqueness.
In the other order, $M_S f$ is harmonic outside $S$ and therefore
outside $T$. It already solves the extension problem with its
own values prescribed on $T$. This gives $M_T M_S f=M_S f$.
In particular, $M_S^2=M_S$. These arguments require nested sets.

| Lean source | Results |
| --- | --- |
| [HarmonicMeasure](HarmonicMeasure.lean) | Matrix action, coordinate functions, support and probability rows |
| [NestedMeasures](NestedMeasures.lean) | Both product orders, idempotence, full and singleton cases |
| [MeasureDimensions](MeasureDimensions.lean) | Rank and trace |
| [MeasureFamilies](MeasureFamilies.lean) | `small_measure` and `large_measure` |

## Exact checks

[pcc:unverified] The [verifier](harmonic_measure.py) solves all coordinate problems
together on the interior $C=V\setminus S$. Its augmented integer
matrix is $[L[C,C]\mid -L[C,S]]$. It eliminates above and below
each positive pivot using integer row combinations and divides
out common factors. Clearing the remaining pivot denominators gives
a common positive scale for the whole matrix.

The verifier checks nonnegativity, row sums, column support,
boundary values, all interior residuals and the trace. The identity
minor on $S$ gives the rank lower bound and the zero columns give
the matching upper bound. Each square and both products for each
nested pair are multiplied explicitly with integer numerators
and compared by cross multiplication.

[pcc:unverified] For matrix order $n\le12$ the verifier takes all
nonempty boundaries and adds each possible missing vertex in turn.
For each new vertex the smaller set is any nonempty subset of
the other vertices, giving $n(2^{n-1}-1)$ strict pairs per matrix.
For larger orders the [sample](principal_complements.py) consists
of the first singleton, the pair of endpoints in index order,
the even indices starting at zero and the full set. It checks every
strict inclusion among those sets.

[pcc:unverified] Python 3.12.14 with Rust 1.78.0 and 1.100.1 gave
identical output. There were 41,918 exhaustive cases on 78 matrices
and 152 sampled cases on 38 larger matrices. Field orders 8 and 19
use direct weight graphs and the others use basis-image incidence.
Counts include each quotient partition separately.

| Field order | Matrices | Boundaries | Strict nested pairs |
| ---: | ---: | ---: | ---: |
| 5 | 24 | 160 | 264 |
| 7 | 48 | 37064 | 215208 |
| 8 | 2 | 5 | 6 |
| 9 | 32 | 192 | 304 |
| 19 | 10 | 4649 | 26923 |
| **Total** | **116** | **42070** | **242705** |

<details>
<summary>Boundary counts and nested comparisons</summary>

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
matrices=116 sets=42070 nested=242705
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
sha256sum HarmonicMeasure.lean NestedMeasures.lean MeasureDimensions.lean MeasureFamilies.lean harmonic_measure.py principal_complements.py green_matrix.py laplacian_cofactors.py characteristic_polynomial.py weighted_quotient.rs HarmonicFamilies.lean
python3 -B harmonic_measure.py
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
    HarmonicMeasure NestedMeasures MeasureDimensions MeasureFamilies
do
  lake env lean -R "$study" -o "$build/$module.olean" "$study/$module.lean"
done
lake env leanchecker -v HarmonicMeasure NestedMeasures MeasureDimensions MeasureFamilies
```

<details>
<summary>Source digests, axiom reports and kernel replay</summary>

```text
c6582fd5970504490c8be9424d798c36149dd0c0c973ff4a93a61495f981e709  HarmonicMeasure.lean
68d3c8ea973a527616426a41cb1b5235d66ac29ee30426d9d308b9bbb23073c1  NestedMeasures.lean
71f4d8900a9fb398399a68a7a6861748b06668b364b5d2424105c9e4dbdf8411  MeasureDimensions.lean
678d26d586a120522658208a37f44fbdb70d818c7f887f6aefd292800a421e09  MeasureFamilies.lean
0e9e6d6a40096b85658dba60db948a605f77507558c116932f84976549fdb1f0  harmonic_measure.py
39eb02956e4368ae014fa2ab27801f296eb46af706747545fbbd702afc3b6551  principal_complements.py
e6734ec13b3dad4e0afaaa29ba1372876b4bd488cb65c9a6eddf3cbe974de66f  green_matrix.py
29547fbd554f583b4adf6ccd6c5b21207425482e540367dbd301716af57a1cd4  laplacian_cofactors.py
2326ad9041e70531c42d681d784ac7e884a8184a9c71bf0dbec42dc9d3f4e754  characteristic_polynomial.py
dfd3b7df3a3dfd5563da4176b95f504d08b5fbfac1452d765b0ff6324da68967  weighted_quotient.rs
0f6adfeaf8e41878595b7372f37757f9845d4a26681caf9b4bebd76125a502b1  HarmonicFamilies.lean

'ChebyshevLocal.Effective.measure_action' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.measure_entry' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.measure_harmonic' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.measure_nonnegative' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.measure_boundary_row' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.measure_outside' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.measure_sum' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.measure_nested' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.measure_idempotent' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.measure_full' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.measure_singleton' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.measure_rank' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.measure_trace' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.quotient_measure' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.small_measure' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.large_measure' depends on axioms: [propext, Classical.choice, Quot.sound]
replaying MeasureFamilies
replaying MeasureDimensions
replaying NestedMeasures
replaying HarmonicMeasure
```

</details>
