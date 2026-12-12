# Principal deletions and the choice of ground

Let $K$ have order $Q\ge5$ and let a three-cycle $h$ be conjugate
to its inverse in $H\le S_4$. For either block family $A_D$ or $B_D$
associated to $D\le K^\times$, let $L$ denote the weighted quotient
Laplacian on the set $V$ of blocks. Write $G$ for its
[Green matrix](GreenMatrix.md) and $\tau>0$ for the
[common signed cofactor](LaplacianCofactors.md).

Delete any nonempty set $S\subseteq V$ of rows and matching columns.
Choose $b\in S$, put $T=S\setminus\{b\}$ and define

$$
H^{(b)}_{ij}=G_{ij}-G_{ib}-G_{bj}+G_{bb}.
$$

Then

$$
\det L[S^c,S^c]=\tau\det H^{(b)}[T,T].
$$

**The response determinant is independent of the chosen ground.**
The response matrix may change with $b$. The identity fixes its
determinant since the left side and $\tau$ do not change.

This includes the [two-vertex](VoltageTransfer.md) and
[three-vertex](TripleDeletion.md) formulas. At the two extremes
use the convention that the empty determinant is one.

| Deleted set | Remaining determinant | Response determinant |
| --- | --- | --- |
| Singleton | $\tau$ | $1$ |
| All vertices | $1$ | $1/\tau$ |

With one block the two cases coincide and both determinants are one.

## A complementary determinant identity

Let $A$ be any invertible square rational matrix on a finite index
set, and let $B$ replace every row $i\in T$ by the corresponding
coordinate row $e_i$. Reorder rows and columns together with $T$
first. The [pinning lemma](PrincipalDeletion.lean) gives
$\det B=\det A[T^c,T^c]$. On $T$ the rows of $BA^{-1}$ are the
rows of $A^{-1}$, and on its complement they are coordinate rows.
Thus the same simultaneous reordering gives

$$
BA^{-1}\ \sim\
\begin{pmatrix} A^{-1}[T,T] & C \\ 0 & I \end{pmatrix}.
$$

Taking determinants in $B=(BA^{-1})A$ yields

$$
\det A[T^c,T^c]=\det A\cdot\det A^{-1}[T,T].
$$

This argument permits either diagonal block to have size zero.

## Application to the Laplacian

Take $A$ to be $L$ with only row $b$ replaced by $e_b$.
Now $\det A=\tau$, so $A$ is invertible. For $j\ne b$ the vector
$G(e_j-e_b)$ has Laplacian $e_j-e_b$. Subtract its value at $b$
from every coordinate. The Laplacian is unchanged, and the new
coordinate at $b$ is zero. Applying $A$ therefore gives $e_j$.
The resulting vector is column $j$ of $A^{-1}$, with entries
$H^{(b)}_{ij}$.

Pinning the remaining rows in $T$ gives exactly the same matrix as
pinning all of $S$ in $L$. The complementary identity now gives the
formula, since $b$ does not occur in the response submatrix.
In Lean the deleted set is a predicate `p` and a proof of `p b`
supplies the chosen ground and witnesses nonemptiness.

| Lean source | Results |
| --- | --- |
| [ComplementaryPins](ComplementaryPins.lean) | Pinning and complementary determinant identities for rational matrices |
| [GroundedResponse](GroundedResponse.lean) | Grounded inverse columns and the general principal formula |
| [GroundIndependence](GroundIndependence.lean) | Ground independence and all boundary cases |
| [ComplementFamilies](ComplementFamilies.lean) | `small_complements` and `large_complements` |

## Exact integer checks

The [verifier](principal_complements.py) builds the Laplacian from
the graph rows, computes a principal cofactor directly and obtains
$G$ independently by an [exact grounded solve](green_matrix.py).
For every tested set it forms and evaluates the actual complementary
principal matrix. For each chosen ground it constructs the response
matrix separately. If $G$ is represented with denominator $s$, then
the comparison is $s^{|T|}\det L[S^c,S^c]=\tau\det(sH^{(b)}[T,T])$.

For determinant inputs of order at most twelve the verifier uses
Bareiss elimination. For larger inputs it eliminates over the integers
and removes common row factors. Replacing a target row by $f$ times
that row minus a multiple of the pivot row scales the determinant by
$f$. Dividing the new row by its positive gcd $d$ gives a net factor
$f/d$, so the algorithm records the correction $d/f$. It also tracks
the sign of every row exchange.

[pcc:unverified] For the 78 matrices of order $N\le12$, the run
covered all $2^N-1$ nonempty sets and all $N2^{N-1}$ choices of a set
with a distinguished ground per matrix. This gave 41,918 sets and
242,854 ground choices. For each of the other 38 matrices, the four
sets were the first index alone, both extreme indices, all even
indices starting from zero, and the full set. Each used its first
and last member as grounds, counting a singleton once.

[pcc:unverified] Python 3.12.14 with Rust 1.78.0 and 1.100.1 produced
identical results. Orders 8 and 19 use direct weight graphs and
the other orders use basis-image incidence. Each partition counts
separately.

| Field order | Matrices | Deletion sets | Ground choices |
| ---: | ---: | ---: | ---: |
| 5 | 24 | 160 | 320 |
| 7 | 48 | 37064 | 215456 |
| 8 | 2 | 5 | 8 |
| 9 | 32 | 192 | 376 |
| 19 | 10 | 4649 | 26960 |
| **Total** | **116** | **42070** | **243120** |

<details>
<summary>Subset and ground counts by partition</summary>

```text
Q=19 d=1 g=1 N=324 subsets=4 grounds=7
Q=19 d=1 g=3 N=108 subsets=4 grounds=7
Q=19 d=2 g=1 N=81 subsets=4 grounds=7
Q=19 d=2 g=3 N=27 subsets=4 grounds=7
Q=19 d=3 g=1 N=36 subsets=4 grounds=7
Q=19 d=3 g=3 N=12 subsets=4095 grounds=24576
Q=19 d=6 g=1 N=9 subsets=511 grounds=2304
Q=19 d=6 g=3 N=3 subsets=7 grounds=12
Q=19 d=9 g=1 N=4 subsets=15 grounds=32
Q=19 d=18 g=1 N=1 subsets=1 grounds=1
Q=8 d=1 g=1 N=49 subsets=4 grounds=7
Q=8 d=7 g=1 N=1 subsets=1 grounds=1
Q=5 d=1 g=1 N=16 subsets=4 grounds=7
Q=5 d=2 g=1 N=4 subsets=15 grounds=32
Q=5 d=4 g=1 N=1 subsets=1 grounds=1
Q=5 d=1 g=1 N=16 subsets=4 grounds=7
Q=5 d=2 g=1 N=4 subsets=15 grounds=32
Q=5 d=4 g=1 N=1 subsets=1 grounds=1
Q=5 d=1 g=1 N=16 subsets=4 grounds=7
Q=5 d=2 g=1 N=4 subsets=15 grounds=32
Q=5 d=4 g=1 N=1 subsets=1 grounds=1
Q=5 d=1 g=1 N=16 subsets=4 grounds=7
Q=5 d=2 g=1 N=4 subsets=15 grounds=32
Q=5 d=4 g=1 N=1 subsets=1 grounds=1
Q=5 d=1 g=1 N=16 subsets=4 grounds=7
Q=5 d=2 g=1 N=4 subsets=15 grounds=32
Q=5 d=4 g=1 N=1 subsets=1 grounds=1
Q=5 d=1 g=1 N=16 subsets=4 grounds=7
Q=5 d=2 g=1 N=4 subsets=15 grounds=32
Q=5 d=4 g=1 N=1 subsets=1 grounds=1
Q=5 d=1 g=1 N=16 subsets=4 grounds=7
Q=5 d=2 g=1 N=4 subsets=15 grounds=32
Q=5 d=4 g=1 N=1 subsets=1 grounds=1
Q=5 d=1 g=1 N=16 subsets=4 grounds=7
Q=5 d=2 g=1 N=4 subsets=15 grounds=32
Q=5 d=4 g=1 N=1 subsets=1 grounds=1
Q=7 d=1 g=1 N=36 subsets=4 grounds=7
Q=7 d=1 g=3 N=12 subsets=4095 grounds=24576
Q=7 d=2 g=1 N=9 subsets=511 grounds=2304
Q=7 d=2 g=3 N=3 subsets=7 grounds=12
Q=7 d=3 g=1 N=4 subsets=15 grounds=32
Q=7 d=6 g=1 N=1 subsets=1 grounds=1
Q=7 d=1 g=1 N=36 subsets=4 grounds=7
Q=7 d=1 g=3 N=12 subsets=4095 grounds=24576
Q=7 d=2 g=1 N=9 subsets=511 grounds=2304
Q=7 d=2 g=3 N=3 subsets=7 grounds=12
Q=7 d=3 g=1 N=4 subsets=15 grounds=32
Q=7 d=6 g=1 N=1 subsets=1 grounds=1
Q=7 d=1 g=1 N=36 subsets=4 grounds=7
Q=7 d=1 g=3 N=12 subsets=4095 grounds=24576
Q=7 d=2 g=1 N=9 subsets=511 grounds=2304
Q=7 d=2 g=3 N=3 subsets=7 grounds=12
Q=7 d=3 g=1 N=4 subsets=15 grounds=32
Q=7 d=6 g=1 N=1 subsets=1 grounds=1
Q=7 d=1 g=1 N=36 subsets=4 grounds=7
Q=7 d=1 g=3 N=12 subsets=4095 grounds=24576
Q=7 d=2 g=1 N=9 subsets=511 grounds=2304
Q=7 d=2 g=3 N=3 subsets=7 grounds=12
Q=7 d=3 g=1 N=4 subsets=15 grounds=32
Q=7 d=6 g=1 N=1 subsets=1 grounds=1
Q=7 d=1 g=1 N=36 subsets=4 grounds=7
Q=7 d=1 g=3 N=12 subsets=4095 grounds=24576
Q=7 d=2 g=1 N=9 subsets=511 grounds=2304
Q=7 d=2 g=3 N=3 subsets=7 grounds=12
Q=7 d=3 g=1 N=4 subsets=15 grounds=32
Q=7 d=6 g=1 N=1 subsets=1 grounds=1
Q=7 d=1 g=1 N=36 subsets=4 grounds=7
Q=7 d=1 g=3 N=12 subsets=4095 grounds=24576
Q=7 d=2 g=1 N=9 subsets=511 grounds=2304
Q=7 d=2 g=3 N=3 subsets=7 grounds=12
Q=7 d=3 g=1 N=4 subsets=15 grounds=32
Q=7 d=6 g=1 N=1 subsets=1 grounds=1
Q=7 d=1 g=1 N=36 subsets=4 grounds=7
Q=7 d=1 g=3 N=12 subsets=4095 grounds=24576
Q=7 d=2 g=1 N=9 subsets=511 grounds=2304
Q=7 d=2 g=3 N=3 subsets=7 grounds=12
Q=7 d=3 g=1 N=4 subsets=15 grounds=32
Q=7 d=6 g=1 N=1 subsets=1 grounds=1
Q=7 d=1 g=1 N=36 subsets=4 grounds=7
Q=7 d=1 g=3 N=12 subsets=4095 grounds=24576
Q=7 d=2 g=1 N=9 subsets=511 grounds=2304
Q=7 d=2 g=3 N=3 subsets=7 grounds=12
Q=7 d=3 g=1 N=4 subsets=15 grounds=32
Q=7 d=6 g=1 N=1 subsets=1 grounds=1
Q=9 d=1 g=1 N=64 subsets=4 grounds=7
Q=9 d=2 g=1 N=16 subsets=4 grounds=7
Q=9 d=4 g=1 N=4 subsets=15 grounds=32
Q=9 d=8 g=1 N=1 subsets=1 grounds=1
Q=9 d=1 g=1 N=64 subsets=4 grounds=7
Q=9 d=2 g=1 N=16 subsets=4 grounds=7
Q=9 d=4 g=1 N=4 subsets=15 grounds=32
Q=9 d=8 g=1 N=1 subsets=1 grounds=1
Q=9 d=1 g=1 N=64 subsets=4 grounds=7
Q=9 d=2 g=1 N=16 subsets=4 grounds=7
Q=9 d=4 g=1 N=4 subsets=15 grounds=32
Q=9 d=8 g=1 N=1 subsets=1 grounds=1
Q=9 d=1 g=1 N=64 subsets=4 grounds=7
Q=9 d=2 g=1 N=16 subsets=4 grounds=7
Q=9 d=4 g=1 N=4 subsets=15 grounds=32
Q=9 d=8 g=1 N=1 subsets=1 grounds=1
Q=9 d=1 g=1 N=64 subsets=4 grounds=7
Q=9 d=2 g=1 N=16 subsets=4 grounds=7
Q=9 d=4 g=1 N=4 subsets=15 grounds=32
Q=9 d=8 g=1 N=1 subsets=1 grounds=1
Q=9 d=1 g=1 N=64 subsets=4 grounds=7
Q=9 d=2 g=1 N=16 subsets=4 grounds=7
Q=9 d=4 g=1 N=4 subsets=15 grounds=32
Q=9 d=8 g=1 N=1 subsets=1 grounds=1
Q=9 d=1 g=1 N=64 subsets=4 grounds=7
Q=9 d=2 g=1 N=16 subsets=4 grounds=7
Q=9 d=4 g=1 N=4 subsets=15 grounds=32
Q=9 d=8 g=1 N=1 subsets=1 grounds=1
Q=9 d=1 g=1 N=64 subsets=4 grounds=7
Q=9 d=2 g=1 N=16 subsets=4 grounds=7
Q=9 d=4 g=1 N=4 subsets=15 grounds=32
Q=9 d=8 g=1 N=1 subsets=1 grounds=1
matrices=116 subsets=42070 grounds=243120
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
sha256sum ComplementaryPins.lean GroundedResponse.lean GroundIndependence.lean ComplementFamilies.lean principal_complements.py green_matrix.py laplacian_cofactors.py characteristic_polynomial.py weighted_quotient.rs TripleFamilies.lean
python3 -B principal_complements.py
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
    TwoResponseDet TripleResistance TriplePositivity TripleFamilies \
    ComplementaryPins GroundedResponse GroundIndependence ComplementFamilies
do
  lake env lean -R "$study" -o "$build/$module.olean" "$study/$module.lean"
done
lake env leanchecker -v ComplementaryPins GroundedResponse GroundIndependence ComplementFamilies
```

<details>
<summary>Source digests, axiom reports and kernel replay</summary>

```text
df76e9ef6efbace65b12cd6de925f948d4e33f0bf6ff25a2dfdc469c09d7055c  ComplementaryPins.lean
a1e9728116b35b9958b591a4086ed7f56098d748a8f933381e8736789c3cc5a6  GroundedResponse.lean
c2c6afdf186b475b7b35477dcf8283fa6bae547a897f537033c9e9ffab0e076f  GroundIndependence.lean
09f9d5de1a994316ca7f8ccb8a2ddad01d7cf47318629c868dd6685c8293a22f  ComplementFamilies.lean
39eb02956e4368ae014fa2ab27801f296eb46af706747545fbbd702afc3b6551  principal_complements.py
e6734ec13b3dad4e0afaaa29ba1372876b4bd488cb65c9a6eddf3cbe974de66f  green_matrix.py
29547fbd554f583b4adf6ccd6c5b21207425482e540367dbd301716af57a1cd4  laplacian_cofactors.py
2326ad9041e70531c42d681d784ac7e884a8184a9c71bf0dbec42dc9d3f4e754  characteristic_polynomial.py
dfd3b7df3a3dfd5563da4176b95f504d08b5fbfac1452d765b0ff6324da68967  weighted_quotient.rs
0c054d26f56fae5b4ebf5762caf21caeb87c5d09ea16ebc3503cdb115e36ca85  TripleFamilies.lean

'ChebyshevLocal.Effective.pin_rows_det' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.complementary_pins' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.pin_invertible' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.ground_inverse' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.pin_others' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.principal_response' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.response_independent' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.singleton_response' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.singleton_deletion' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.full_deletion' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.full_response' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.one_block_deletion' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.quotient_complements' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.small_complements' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.large_complements' depends on axioms: [propext, Classical.choice, Quot.sound]
replaying ComplementFamilies
replaying GroundIndependence
replaying GroundedResponse
replaying ComplementaryPins
```

</details>
