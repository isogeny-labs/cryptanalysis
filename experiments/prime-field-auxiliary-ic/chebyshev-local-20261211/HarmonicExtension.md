# Harmonic extension and the rational Dirichlet principle

Let $K$ have order $Q\ge5$, choose a subgroup $D\le K^\times$
and take a three-cycle $h$ conjugate to its inverse in $H\le S_4$.
For either block family $A_D$ or $B_D$, write $V$ for the blocks
and $L$ for their weighted quotient Laplacian.

**For every nonempty boundary $S\subseteq V$ and rational data
$f:V\to\mathbb Q$, there is exactly one vector $u$ satisfying**

$$
u_i=f_i\quad(i\in S),\qquad (Lu)_i=0\quad(i\notin S).
$$

Only the values of $f$ on $S$ matter. The extension $u$ uniquely
minimizes the [energy](DirichletEnergy.md) $\mathcal E(v)=v^\top Lv$
among vectors matching those values. Every lower or upper bound on
the prescribed values holds throughout $V$.

## Construction

Replace each boundary row of $L$ by the corresponding coordinate
row to obtain $A$. Let $r$ be $f$ on $S$ and zero elsewhere.
The boundary and interior equations together are $Au=r$.
By the [pinning identity](PrincipalDeletion.lean),
$\det A=\det L[S^c,S^c]$. This is positive by the
[zero-boundary theorem](DirichletEnergy.md), so $u=A^{-1}r$
exists and is unique.

## Orthogonality and strict minimality

Let $v$ match $f$ on $S$ and set $w=v-u$. At a boundary vertex
$w_i=0$, and at an interior vertex $(Lu)_i=0$. Consequently
$w^\top Lu=0$. Symmetry gives $u^\top Lw=0$ as well. Expanding
the quadratic form yields the exact identity

$$
\mathcal E(v)=\mathcal E(u)+\mathcal E(v-u).
$$

The second term is nonnegative. It vanishes exactly when $w$ is
constant. Since $S$ is nonempty, such a constant must be zero.
Thus every distinct competitor has strictly greater energy.

## Boundary bounds

If a scalar function $t$ fixes the prescribed values and satisfies
$|t(x)-t(y)|\le|x-y|$, the edge sum for the energy gives

$$
\mathcal E(t\circ u)
=\frac12\sum_{i,j} W_{ij}(t(u_i)-t(u_j))^2
\le\mathcal E(u).
$$

Strict minimality forces $t\circ u=u$. Apply this first to
$t(x)=\min(M,x)$ for any upper bound $M$ and then to
$t(x)=\max(m,x)$ for any lower bound $m$.
For a singleton boundary both bounds can be taken equal to the
one prescribed value. For a full boundary the equations directly
give $u=f$. Both statements apply to a one-block quotient.

| Lean source | Results |
| --- | --- |
| [HarmonicExtension](HarmonicExtension.lean) | Pinned system, explicit inverse and unique solution |
| [DirichletMinimum](DirichletMinimum.lean) | Orthogonality, exact energy decomposition and strict minimality |
| [HarmonicBounds](HarmonicBounds.lean) | Contraction argument, separate bounds, singleton and full boundary |
| [HarmonicFamilies](HarmonicFamilies.lean) | `small_harmonic` and `large_harmonic` |

## Independent rational computations

The [Python verifier](harmonic_extension.py) uses the same
[boundary enumeration](principal_complements.py) as the earlier
determinant checks. With zero-based indices, it prescribes
$f_i=(-1)^i(2i+1)/7$ on each boundary. It forms the interior system

$$
L[S^c,S^c]u_{S^c}=-L[S^c,S]f_S.
$$

It eliminates integer augmented rows, performs exact rational
back substitution and clears denominators. It checks the original
boundary equations, all interior residuals and agreement of global
and boundary minima and maxima. On singleton boundaries it also
checks constancy and zero energy.

The perturbation $w$ is zero on the boundary and
$w_i=(-1)^i(i+1)/7$ in the interior. The verifier computes the
three energies separately with a common squared denominator and
checks the decomposition. The increase must be strict whenever
there is at least one interior vertex. For the full boundary it
must be zero.

[pcc:unverified] Python 3.12.14 with Rust 1.78.0 and 1.100.1 produced
identical output on 116 matrices. The 42,070 cases cover all
nonempty boundaries through order 12 and four deterministic
boundaries per larger matrix. Exactly 116 full boundaries have
no interior. Field orders 8 and 19 use direct weight graphs and
the remaining orders use basis-image incidence.

| Field order | Matrices | Problems | Strict increases | Singletons |
| ---: | ---: | ---: | ---: | ---: |
| 5 | 24 | 160 | 136 | 48 |
| 7 | 48 | 37064 | 37016 | 240 |
| 8 | 2 | 5 | 3 | 2 |
| 9 | 32 | 192 | 160 | 56 |
| 19 | 10 | 4649 | 4639 | 34 |
| **Total** | **116** | **42070** | **41954** | **380** |

<details>
<summary>Harmonic extension tests by partition</summary>

```text
Q=19 d=1 g=1 N=324 cases=4 strict=3 singleton=1
Q=19 d=1 g=3 N=108 cases=4 strict=3 singleton=1
Q=19 d=2 g=1 N=81 cases=4 strict=3 singleton=1
Q=19 d=2 g=3 N=27 cases=4 strict=3 singleton=1
Q=19 d=3 g=1 N=36 cases=4 strict=3 singleton=1
Q=19 d=3 g=3 N=12 cases=4095 strict=4094 singleton=12
Q=19 d=6 g=1 N=9 cases=511 strict=510 singleton=9
Q=19 d=6 g=3 N=3 cases=7 strict=6 singleton=3
Q=19 d=9 g=1 N=4 cases=15 strict=14 singleton=4
Q=19 d=18 g=1 N=1 cases=1 strict=0 singleton=1
Q=8 d=1 g=1 N=49 cases=4 strict=3 singleton=1
Q=8 d=7 g=1 N=1 cases=1 strict=0 singleton=1
Q=5 d=1 g=1 N=16 cases=4 strict=3 singleton=1
Q=5 d=2 g=1 N=4 cases=15 strict=14 singleton=4
Q=5 d=4 g=1 N=1 cases=1 strict=0 singleton=1
Q=5 d=1 g=1 N=16 cases=4 strict=3 singleton=1
Q=5 d=2 g=1 N=4 cases=15 strict=14 singleton=4
Q=5 d=4 g=1 N=1 cases=1 strict=0 singleton=1
Q=5 d=1 g=1 N=16 cases=4 strict=3 singleton=1
Q=5 d=2 g=1 N=4 cases=15 strict=14 singleton=4
Q=5 d=4 g=1 N=1 cases=1 strict=0 singleton=1
Q=5 d=1 g=1 N=16 cases=4 strict=3 singleton=1
Q=5 d=2 g=1 N=4 cases=15 strict=14 singleton=4
Q=5 d=4 g=1 N=1 cases=1 strict=0 singleton=1
Q=5 d=1 g=1 N=16 cases=4 strict=3 singleton=1
Q=5 d=2 g=1 N=4 cases=15 strict=14 singleton=4
Q=5 d=4 g=1 N=1 cases=1 strict=0 singleton=1
Q=5 d=1 g=1 N=16 cases=4 strict=3 singleton=1
Q=5 d=2 g=1 N=4 cases=15 strict=14 singleton=4
Q=5 d=4 g=1 N=1 cases=1 strict=0 singleton=1
Q=5 d=1 g=1 N=16 cases=4 strict=3 singleton=1
Q=5 d=2 g=1 N=4 cases=15 strict=14 singleton=4
Q=5 d=4 g=1 N=1 cases=1 strict=0 singleton=1
Q=5 d=1 g=1 N=16 cases=4 strict=3 singleton=1
Q=5 d=2 g=1 N=4 cases=15 strict=14 singleton=4
Q=5 d=4 g=1 N=1 cases=1 strict=0 singleton=1
Q=7 d=1 g=1 N=36 cases=4 strict=3 singleton=1
Q=7 d=1 g=3 N=12 cases=4095 strict=4094 singleton=12
Q=7 d=2 g=1 N=9 cases=511 strict=510 singleton=9
Q=7 d=2 g=3 N=3 cases=7 strict=6 singleton=3
Q=7 d=3 g=1 N=4 cases=15 strict=14 singleton=4
Q=7 d=6 g=1 N=1 cases=1 strict=0 singleton=1
Q=7 d=1 g=1 N=36 cases=4 strict=3 singleton=1
Q=7 d=1 g=3 N=12 cases=4095 strict=4094 singleton=12
Q=7 d=2 g=1 N=9 cases=511 strict=510 singleton=9
Q=7 d=2 g=3 N=3 cases=7 strict=6 singleton=3
Q=7 d=3 g=1 N=4 cases=15 strict=14 singleton=4
Q=7 d=6 g=1 N=1 cases=1 strict=0 singleton=1
Q=7 d=1 g=1 N=36 cases=4 strict=3 singleton=1
Q=7 d=1 g=3 N=12 cases=4095 strict=4094 singleton=12
Q=7 d=2 g=1 N=9 cases=511 strict=510 singleton=9
Q=7 d=2 g=3 N=3 cases=7 strict=6 singleton=3
Q=7 d=3 g=1 N=4 cases=15 strict=14 singleton=4
Q=7 d=6 g=1 N=1 cases=1 strict=0 singleton=1
Q=7 d=1 g=1 N=36 cases=4 strict=3 singleton=1
Q=7 d=1 g=3 N=12 cases=4095 strict=4094 singleton=12
Q=7 d=2 g=1 N=9 cases=511 strict=510 singleton=9
Q=7 d=2 g=3 N=3 cases=7 strict=6 singleton=3
Q=7 d=3 g=1 N=4 cases=15 strict=14 singleton=4
Q=7 d=6 g=1 N=1 cases=1 strict=0 singleton=1
Q=7 d=1 g=1 N=36 cases=4 strict=3 singleton=1
Q=7 d=1 g=3 N=12 cases=4095 strict=4094 singleton=12
Q=7 d=2 g=1 N=9 cases=511 strict=510 singleton=9
Q=7 d=2 g=3 N=3 cases=7 strict=6 singleton=3
Q=7 d=3 g=1 N=4 cases=15 strict=14 singleton=4
Q=7 d=6 g=1 N=1 cases=1 strict=0 singleton=1
Q=7 d=1 g=1 N=36 cases=4 strict=3 singleton=1
Q=7 d=1 g=3 N=12 cases=4095 strict=4094 singleton=12
Q=7 d=2 g=1 N=9 cases=511 strict=510 singleton=9
Q=7 d=2 g=3 N=3 cases=7 strict=6 singleton=3
Q=7 d=3 g=1 N=4 cases=15 strict=14 singleton=4
Q=7 d=6 g=1 N=1 cases=1 strict=0 singleton=1
Q=7 d=1 g=1 N=36 cases=4 strict=3 singleton=1
Q=7 d=1 g=3 N=12 cases=4095 strict=4094 singleton=12
Q=7 d=2 g=1 N=9 cases=511 strict=510 singleton=9
Q=7 d=2 g=3 N=3 cases=7 strict=6 singleton=3
Q=7 d=3 g=1 N=4 cases=15 strict=14 singleton=4
Q=7 d=6 g=1 N=1 cases=1 strict=0 singleton=1
Q=7 d=1 g=1 N=36 cases=4 strict=3 singleton=1
Q=7 d=1 g=3 N=12 cases=4095 strict=4094 singleton=12
Q=7 d=2 g=1 N=9 cases=511 strict=510 singleton=9
Q=7 d=2 g=3 N=3 cases=7 strict=6 singleton=3
Q=7 d=3 g=1 N=4 cases=15 strict=14 singleton=4
Q=7 d=6 g=1 N=1 cases=1 strict=0 singleton=1
Q=9 d=1 g=1 N=64 cases=4 strict=3 singleton=1
Q=9 d=2 g=1 N=16 cases=4 strict=3 singleton=1
Q=9 d=4 g=1 N=4 cases=15 strict=14 singleton=4
Q=9 d=8 g=1 N=1 cases=1 strict=0 singleton=1
Q=9 d=1 g=1 N=64 cases=4 strict=3 singleton=1
Q=9 d=2 g=1 N=16 cases=4 strict=3 singleton=1
Q=9 d=4 g=1 N=4 cases=15 strict=14 singleton=4
Q=9 d=8 g=1 N=1 cases=1 strict=0 singleton=1
Q=9 d=1 g=1 N=64 cases=4 strict=3 singleton=1
Q=9 d=2 g=1 N=16 cases=4 strict=3 singleton=1
Q=9 d=4 g=1 N=4 cases=15 strict=14 singleton=4
Q=9 d=8 g=1 N=1 cases=1 strict=0 singleton=1
Q=9 d=1 g=1 N=64 cases=4 strict=3 singleton=1
Q=9 d=2 g=1 N=16 cases=4 strict=3 singleton=1
Q=9 d=4 g=1 N=4 cases=15 strict=14 singleton=4
Q=9 d=8 g=1 N=1 cases=1 strict=0 singleton=1
Q=9 d=1 g=1 N=64 cases=4 strict=3 singleton=1
Q=9 d=2 g=1 N=16 cases=4 strict=3 singleton=1
Q=9 d=4 g=1 N=4 cases=15 strict=14 singleton=4
Q=9 d=8 g=1 N=1 cases=1 strict=0 singleton=1
Q=9 d=1 g=1 N=64 cases=4 strict=3 singleton=1
Q=9 d=2 g=1 N=16 cases=4 strict=3 singleton=1
Q=9 d=4 g=1 N=4 cases=15 strict=14 singleton=4
Q=9 d=8 g=1 N=1 cases=1 strict=0 singleton=1
Q=9 d=1 g=1 N=64 cases=4 strict=3 singleton=1
Q=9 d=2 g=1 N=16 cases=4 strict=3 singleton=1
Q=9 d=4 g=1 N=4 cases=15 strict=14 singleton=4
Q=9 d=8 g=1 N=1 cases=1 strict=0 singleton=1
Q=9 d=1 g=1 N=64 cases=4 strict=3 singleton=1
Q=9 d=2 g=1 N=16 cases=4 strict=3 singleton=1
Q=9 d=4 g=1 N=4 cases=15 strict=14 singleton=4
Q=9 d=8 g=1 N=1 cases=1 strict=0 singleton=1
matrices=116 cases=42070 strict=41954 singleton=380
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
sha256sum HarmonicExtension.lean DirichletMinimum.lean HarmonicBounds.lean HarmonicFamilies.lean harmonic_extension.py principal_complements.py green_matrix.py laplacian_cofactors.py characteristic_polynomial.py weighted_quotient.rs EnergyFamilies.lean
python3 -B harmonic_extension.py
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
    HarmonicExtension DirichletMinimum HarmonicBounds HarmonicFamilies
do
  lake env lean -R "$study" -o "$build/$module.olean" "$study/$module.lean"
done
lake env leanchecker -v HarmonicExtension DirichletMinimum HarmonicBounds HarmonicFamilies
```

<details>
<summary>Source digests, axiom reports and kernel replay</summary>

```text
164213ce0e113f66bfa4e0d10375a5f022f65ec49dc58d279e467e5d2737da3a  HarmonicExtension.lean
1d0190bc5ba56c1bded1be6d7352a0017075f3d664459d99b08b1fb048cef6db  DirichletMinimum.lean
26aa6aab08c8ccf82a702ceed221fde955694a89f1e47ef5b91d08df8c0ebb87  HarmonicBounds.lean
0f6adfeaf8e41878595b7372f37757f9845d4a26681caf9b4bebd76125a502b1  HarmonicFamilies.lean
da8e4fc991fe37b8f98c52b94772cb2ad18ca615da564ce59ec78693b10fcf36  harmonic_extension.py
39eb02956e4368ae014fa2ab27801f296eb46af706747545fbbd702afc3b6551  principal_complements.py
e6734ec13b3dad4e0afaaa29ba1372876b4bd488cb65c9a6eddf3cbe974de66f  green_matrix.py
29547fbd554f583b4adf6ccd6c5b21207425482e540367dbd301716af57a1cd4  laplacian_cofactors.py
2326ad9041e70531c42d681d784ac7e884a8184a9c71bf0dbec42dc9d3f4e754  characteristic_polynomial.py
dfd3b7df3a3dfd5563da4176b95f504d08b5fbfac1452d765b0ff6324da68967  weighted_quotient.rs
1997e195046f28968378df662fd6ce2fcc816ad7ce617265a162ac3162bc543d  EnergyFamilies.lean

'ChebyshevLocal.Effective.pinned_action' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.harmonic_system' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.harmonic_iff_lift' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.unique_harmonic' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.boundary_orthogonal' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.lap_pair_symmetric' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.dirichlet_split' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.dirichlet_minimum' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.dirichlet_equality' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.dirichlet_strict' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.truncate_min' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.truncate_max' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.harmonic_contraction' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.harmonic_upper' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.harmonic_lower' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.singleton_harmonic' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.full_harmonic' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.quotient_harmonic' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.small_harmonic' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.large_harmonic' depends on axioms: [propext, Classical.choice, Quot.sound]
replaying HarmonicFamilies
replaying HarmonicBounds
replaying DirichletMinimum
replaying HarmonicExtension
```

</details>
