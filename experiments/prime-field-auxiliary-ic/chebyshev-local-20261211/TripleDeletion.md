# Three-vertex principal deletion determinants

Let $K$ have order $Q\ge5$. Fix a three-cycle $h$ conjugate to its
inverse in $H\le S_4$ and a subgroup $D\le K^\times$ of order $d$.
Use either block family $A_D$ or $B_D$. Put $n=Q-1$, let $W$ be the
weighted quotient and write $L=3(n-1)I-W$. Let $\tau>0$ be the
[common signed cofactor](LaplacianCofactors.md).

For three distinct blocks $a,b,c$, delete their rows and columns
and denote the remaining determinant by $\Delta_{abc}$. Write
$x=R_{ac}$, $y=R_{bc}$ and $z=R_{ab}$ for the
[effective resistances](GreenMatrix.md). Then

$$
\Delta_{abc}=\frac{\tau}{4}
(2xy+2yz+2zx-x^2-y^2-z^2)
\ \ge\ \frac{\tau}{3n^2}>0.
$$

The expression is symmetric in all three labels. With exactly three
blocks the complement is empty and its determinant is one. Partitions
with fewer than three blocks have no triples.

## Two grounded responses

Ground $c$ by replacing row $c$ of $L$ with $e_c$. The resulting
matrix $A$ has determinant $\tau$. Let $u,v$ be the voltage vectors
with $Au=e_a$ and $Av=e_b$. Both vanish at $c$. By the
[transfer identity](VoltageTransfer.md), $u_a=x>0$ and $v_b=y$.

Pin row $a$ of $A$ to $e_a$ to obtain $B$. Its determinant is
$\tau u_a$. The vector $w=v-(v_a/u_a)u$ satisfies $Bw=e_b$
because its $a$ coordinate vanishes and the other equations are
unchanged. Pinning row $b$ to $e_b$ now multiplies the determinant
by $w_b$. The pinning and deletion lemma identifies this determinant
with the complementary principal minor. Therefore

$$
\Delta_{abc}=\tau u_a w_b
=\tau\det\begin{pmatrix}u_a&v_a\\u_b&v_b\end{pmatrix}.
$$

Writing $G$ for the Green matrix gives
$v_a=G_{ab}-G_{ac}-G_{cb}+G_{cc}$. Symmetry gives $u_b=v_a$.
Expanding the three resistances yields $2v_a=x+y-z$. Substitution
into $\tau(xy-v_a^2)$ gives the stated formula.

## A uniform positive lower bound

Put $m=2n/(3n^2)$. For distinct blocks $i,j$, the resistance is
$(2n+3d-W_{ij})/(3n^2)$. Since $0\le W_{ij}\le3d$ and $d\le n$,
each of $x,y,z$ lies in $[m,5m/2]$. Set
$F=2xy+2yz+2zx-x^2-y^2-z^2$. The following identity uses the
cyclic pairs $(t,u)=(x,y),(y,z),(z,x)$.

$$
2(F-3m^2)=
\sum_{\mathrm{cyc}}(t-m)(6m-2t)
+4\sum_{\mathrm{cyc}}(t-m)(u-m).
$$

Count the three terms with multiplicity, including when the
resistances coincide. Every summand is nonnegative. Hence
$\Delta_{abc}\ge3\tau m^2/4=\tau/(3n^2)$.
This argument needs no nonzero multiplicity assumption on either
nonconstant eigenspace.

| Lean source | Main results |
| --- | --- |
| [TwoResponseDet](TwoResponseDet.lean) | Second pinned solution and complementary determinant |
| [TripleResistance](TripleResistance.lean) | Polarization and symmetric resistance expression |
| [TriplePositivity](TriplePositivity.lean) | Resistance interval, lower bound and strict positivity |
| [TripleFamilies](TripleFamilies.lean) | `small_triple_deletion` and `large_triple_deletion` |

## Independent exact calculations

The [Python verifier](triple_deletion.py) uses an integer
[grounded solve](green_matrix.py) to obtain the rational Green
matrix from the graph entries. It computes $\tau$ separately by
[Bareiss elimination](laplacian_cofactors.py). For every unordered
triple it forms the four response entries from the computed matrix.
It compares their determinant with the symmetric expression obtained
directly from the three weights. All comparisons use integer cross
multiplication and each resulting principal determinant must be a
positive integer.

[pcc:unverified] For matrices of order at most 12 the verifier
also deletes the three rows and columns and calculates every
remaining determinant directly. This includes nine empty determinants
from matrices of order three. For larger matrices it uses the exact
response certificate. Partitions are counted separately.

[pcc:unverified] Python 3.12.14 with Rust 1.78.0 and 1.100.1 produced
identical output. Orders 8 and 19 use direct weight graphs. The other
orders use basis-image incidence.

| Field order | Matrices | Triples | Direct deletions |
| ---: | ---: | ---: | ---: |
| 5 | 24 | 4512 | 32 |
| 7 | 48 | 59592 | 2472 |
| 8 | 2 | 18424 | 0 |
| 9 | 32 | 337824 | 32 |
| 19 | 10 | 5916174 | 309 |
| **Total** | **116** | **6336526** | **2845** |

<details>
<summary>Triple counts by partition</summary>

```text
Q=19 d=1 g=1 N=324 triples=5616324 direct=0
Q=19 d=1 g=3 N=108 triples=204156 direct=0
Q=19 d=2 g=1 N=81 triples=85320 direct=0
Q=19 d=2 g=3 N=27 triples=2925 direct=0
Q=19 d=3 g=1 N=36 triples=7140 direct=0
Q=19 d=3 g=3 N=12 triples=220 direct=220
Q=19 d=6 g=1 N=9 triples=84 direct=84
Q=19 d=6 g=3 N=3 triples=1 direct=1
Q=19 d=9 g=1 N=4 triples=4 direct=4
Q=19 d=18 g=1 N=1 triples=0 direct=0
Q=8 d=1 g=1 N=49 triples=18424 direct=0
Q=8 d=7 g=1 N=1 triples=0 direct=0
Q=5 d=1 g=1 N=16 triples=560 direct=0
Q=5 d=2 g=1 N=4 triples=4 direct=4
Q=5 d=4 g=1 N=1 triples=0 direct=0
Q=5 d=1 g=1 N=16 triples=560 direct=0
Q=5 d=2 g=1 N=4 triples=4 direct=4
Q=5 d=4 g=1 N=1 triples=0 direct=0
Q=5 d=1 g=1 N=16 triples=560 direct=0
Q=5 d=2 g=1 N=4 triples=4 direct=4
Q=5 d=4 g=1 N=1 triples=0 direct=0
Q=5 d=1 g=1 N=16 triples=560 direct=0
Q=5 d=2 g=1 N=4 triples=4 direct=4
Q=5 d=4 g=1 N=1 triples=0 direct=0
Q=5 d=1 g=1 N=16 triples=560 direct=0
Q=5 d=2 g=1 N=4 triples=4 direct=4
Q=5 d=4 g=1 N=1 triples=0 direct=0
Q=5 d=1 g=1 N=16 triples=560 direct=0
Q=5 d=2 g=1 N=4 triples=4 direct=4
Q=5 d=4 g=1 N=1 triples=0 direct=0
Q=5 d=1 g=1 N=16 triples=560 direct=0
Q=5 d=2 g=1 N=4 triples=4 direct=4
Q=5 d=4 g=1 N=1 triples=0 direct=0
Q=5 d=1 g=1 N=16 triples=560 direct=0
Q=5 d=2 g=1 N=4 triples=4 direct=4
Q=5 d=4 g=1 N=1 triples=0 direct=0
Q=7 d=1 g=1 N=36 triples=7140 direct=0
Q=7 d=1 g=3 N=12 triples=220 direct=220
Q=7 d=2 g=1 N=9 triples=84 direct=84
Q=7 d=2 g=3 N=3 triples=1 direct=1
Q=7 d=3 g=1 N=4 triples=4 direct=4
Q=7 d=6 g=1 N=1 triples=0 direct=0
Q=7 d=1 g=1 N=36 triples=7140 direct=0
Q=7 d=1 g=3 N=12 triples=220 direct=220
Q=7 d=2 g=1 N=9 triples=84 direct=84
Q=7 d=2 g=3 N=3 triples=1 direct=1
Q=7 d=3 g=1 N=4 triples=4 direct=4
Q=7 d=6 g=1 N=1 triples=0 direct=0
Q=7 d=1 g=1 N=36 triples=7140 direct=0
Q=7 d=1 g=3 N=12 triples=220 direct=220
Q=7 d=2 g=1 N=9 triples=84 direct=84
Q=7 d=2 g=3 N=3 triples=1 direct=1
Q=7 d=3 g=1 N=4 triples=4 direct=4
Q=7 d=6 g=1 N=1 triples=0 direct=0
Q=7 d=1 g=1 N=36 triples=7140 direct=0
Q=7 d=1 g=3 N=12 triples=220 direct=220
Q=7 d=2 g=1 N=9 triples=84 direct=84
Q=7 d=2 g=3 N=3 triples=1 direct=1
Q=7 d=3 g=1 N=4 triples=4 direct=4
Q=7 d=6 g=1 N=1 triples=0 direct=0
Q=7 d=1 g=1 N=36 triples=7140 direct=0
Q=7 d=1 g=3 N=12 triples=220 direct=220
Q=7 d=2 g=1 N=9 triples=84 direct=84
Q=7 d=2 g=3 N=3 triples=1 direct=1
Q=7 d=3 g=1 N=4 triples=4 direct=4
Q=7 d=6 g=1 N=1 triples=0 direct=0
Q=7 d=1 g=1 N=36 triples=7140 direct=0
Q=7 d=1 g=3 N=12 triples=220 direct=220
Q=7 d=2 g=1 N=9 triples=84 direct=84
Q=7 d=2 g=3 N=3 triples=1 direct=1
Q=7 d=3 g=1 N=4 triples=4 direct=4
Q=7 d=6 g=1 N=1 triples=0 direct=0
Q=7 d=1 g=1 N=36 triples=7140 direct=0
Q=7 d=1 g=3 N=12 triples=220 direct=220
Q=7 d=2 g=1 N=9 triples=84 direct=84
Q=7 d=2 g=3 N=3 triples=1 direct=1
Q=7 d=3 g=1 N=4 triples=4 direct=4
Q=7 d=6 g=1 N=1 triples=0 direct=0
Q=7 d=1 g=1 N=36 triples=7140 direct=0
Q=7 d=1 g=3 N=12 triples=220 direct=220
Q=7 d=2 g=1 N=9 triples=84 direct=84
Q=7 d=2 g=3 N=3 triples=1 direct=1
Q=7 d=3 g=1 N=4 triples=4 direct=4
Q=7 d=6 g=1 N=1 triples=0 direct=0
Q=9 d=1 g=1 N=64 triples=41664 direct=0
Q=9 d=2 g=1 N=16 triples=560 direct=0
Q=9 d=4 g=1 N=4 triples=4 direct=4
Q=9 d=8 g=1 N=1 triples=0 direct=0
Q=9 d=1 g=1 N=64 triples=41664 direct=0
Q=9 d=2 g=1 N=16 triples=560 direct=0
Q=9 d=4 g=1 N=4 triples=4 direct=4
Q=9 d=8 g=1 N=1 triples=0 direct=0
Q=9 d=1 g=1 N=64 triples=41664 direct=0
Q=9 d=2 g=1 N=16 triples=560 direct=0
Q=9 d=4 g=1 N=4 triples=4 direct=4
Q=9 d=8 g=1 N=1 triples=0 direct=0
Q=9 d=1 g=1 N=64 triples=41664 direct=0
Q=9 d=2 g=1 N=16 triples=560 direct=0
Q=9 d=4 g=1 N=4 triples=4 direct=4
Q=9 d=8 g=1 N=1 triples=0 direct=0
Q=9 d=1 g=1 N=64 triples=41664 direct=0
Q=9 d=2 g=1 N=16 triples=560 direct=0
Q=9 d=4 g=1 N=4 triples=4 direct=4
Q=9 d=8 g=1 N=1 triples=0 direct=0
Q=9 d=1 g=1 N=64 triples=41664 direct=0
Q=9 d=2 g=1 N=16 triples=560 direct=0
Q=9 d=4 g=1 N=4 triples=4 direct=4
Q=9 d=8 g=1 N=1 triples=0 direct=0
Q=9 d=1 g=1 N=64 triples=41664 direct=0
Q=9 d=2 g=1 N=16 triples=560 direct=0
Q=9 d=4 g=1 N=4 triples=4 direct=4
Q=9 d=8 g=1 N=1 triples=0 direct=0
Q=9 d=1 g=1 N=64 triples=41664 direct=0
Q=9 d=2 g=1 N=16 triples=560 direct=0
Q=9 d=4 g=1 N=4 triples=4 direct=4
Q=9 d=8 g=1 N=1 triples=0 direct=0
matrices=116 triples=6336526 direct=2845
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
sha256sum TwoResponseDet.lean TripleResistance.lean TriplePositivity.lean TripleFamilies.lean triple_deletion.py green_matrix.py laplacian_cofactors.py characteristic_polynomial.py weighted_quotient.rs TransferFamilies.lean
python3 -B triple_deletion.py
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
    GroundedVoltage PrincipalDeletion TransferMinors TransferFamilies \
    TwoResponseDet TripleResistance TriplePositivity TripleFamilies
do
  lake env lean -R "$study" -o "$build/$module.olean" "$study/$module.lean"
done
lake env leanchecker -v TwoResponseDet TripleResistance TriplePositivity TripleFamilies
```

<details>
<summary>Source digests, axiom reports and kernel replay</summary>

```text
e3f0bb6bd12b2af4bce99a3654a07bbc60e4fe8fdb0d11a75ea59668efdc72e1  TwoResponseDet.lean
2cab25dcd8d54e2c2ad50025045b748e6a36a4822a9a4e47ac269a563f10e1d3  TripleResistance.lean
fca10223c36603606b8ca364a6bda814c9410d9578739026107a76d700b6b8c4  TriplePositivity.lean
0c054d26f56fae5b4ebf5762caf21caeb87c5d09ea16ebc3503cdb115e36ca85  TripleFamilies.lean
befbd7cdaaa1ed857b0f67cbe7c84c3db8b6fe26dd84a353e3da185938917b8c  triple_deletion.py
e6734ec13b3dad4e0afaaa29ba1372876b4bd488cb65c9a6eddf3cbe974de66f  green_matrix.py
29547fbd554f583b4adf6ccd6c5b21207425482e540367dbd301716af57a1cd4  laplacian_cofactors.py
2326ad9041e70531c42d681d784ac7e884a8184a9c71bf0dbec42dc9d3f4e754  characteristic_polynomial.py
dfd3b7df3a3dfd5563da4176b95f504d08b5fbfac1452d765b0ff6324da68967  weighted_quotient.rs
36678aa9da745cc317271773da38a93e4ce9499688edd0a7dfbde4ae7c14ec83  TransferFamilies.lean

'ChebyshevLocal.Effective.second_pinned_solution' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.two_response_det' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.triple_response' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.pinned_pairing' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.response_symmetric' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.triple_resistance' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.resistance_floor_pos' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.pair_resistance_bounds' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.resistance_area_bound' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.triple_positive' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.quotient_triple_deletion' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.small_triple_deletion' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.large_triple_deletion' depends on axioms: [propext, Classical.choice, Quot.sound]
replaying TripleFamilies
replaying TriplePositivity
replaying TripleResistance
replaying TwoResponseDet
```

</details>
