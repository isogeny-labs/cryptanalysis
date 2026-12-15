# Response pivots and determinant products

Let $K$ be a finite field, $D\le K^\times$ a subgroup, and $h$ a
three-cycle conjugate to its inverse in $H\le S_4$. Let $L$ be the
weighted Laplacian on the vertices $V$ of either quotient family
$A_D$ or $B_D$. For each nonempty boundary $S$, let $A_S$ be $L$
with the rows on $S$ replaced by the corresponding identity rows.
Write $M_S$ for [harmonic extension](HarmonicMeasure.md) and
$\Lambda_S=LM_S$ for the [response](BoundaryFlux.md). Set

$$
d(S)=\det L[S^c,S^c]=\det A_S.
$$

The second equality is the [pinning identity](ComplementaryPins.lean).
The [positive interior determinant](DirichletEnergy.md) gives
$d(S)>0$, including $d(V)=1$ by the empty determinant convention.

**Multiplying the response pivots along any sequence of vertex
additions gives the initial determinant divided by the final one.**
In particular, the product is independent of insertion order for
fixed endpoints.

## One new vertex

For $j\notin S$ put $T=S\cup\{j\}$, $x=M_T e_j$ and
$c=(\Lambda_T)_{jj}$. This is the positive pivot in the
[single-vertex updates](SinglePivot.md). The rows of the pinned
system give $A_T x=e_j$. Restoring row $j$ of $L$ changes $A_T$
to $A_S$. The determinant after this row replacement is

$$
d(S)=\det A_T\, (Lx)_j=c\,d(T).
$$

Indeed the [row replacement formula](GroundedVoltage.lean) pairs
the new row with column $j$ of the adjugate of $A_T$, which equals
$\det(A_T)x$. Hence $c=d(S)/d(T)$.

The same row replacement changes the right side to $c e_j$, so
$A_S x=c e_j$. Since $x_j=1$, this gives both the whole column
and its diagonal entry.

$$
A_S^{-1}e_j=\frac{M_T e_j}{c},\qquad (A_S^{-1})_{jj}=\frac1c.
$$

## Arbitrary chains

The Lean relation `PivotChain` records the initial and final
boundaries, the ordered list of added vertices and the corresponding
list of pivots. Its empty chain has equal endpoints and product one.
Each further step prepends an addition of exactly one fresh vertex.

For a chain $S_0\subset S_1\subset\cdots\subset S_k$ with pivots
$c_1,\ldots,c_k$, induction using the one-step identity gives

$$
\left(\prod_{t=1}^k c_t\right)d(S_k)=d(S_0).
$$

[pcc:unverified] The endpoint contains $S_0$ and is therefore nonempty. Dividing
by $d(S_k)$ proves the ratio and identifies the products for any
two chains with the same endpoints. If $S_k=V$, the product is
$d(S_0)$.

[pcc:unverified] For example, take the path on vertices $0,1,2$
with successive edge weights $2,3$. Start with $S_0=\{0\}$.
Inserting $1$ then $2$ gives pivots $2,3$. Reversing the order
gives $6/5,5$. Both products equal the initial determinant
$5\cdot3-3^2=6$.

| Lean source | Results |
| --- | --- |
| [PivotDeterminant](PivotDeterminant.lean) | Restoring a pinned row, determinant product and ratio |
| [PivotInverse](PivotInverse.lean) | Inverse column and reciprocal diagonal |
| [PivotChains](PivotChains.lean) | Chain induction, ratio, order independence and full endpoint |
| [PivotFamilies](PivotFamilies.lean) | `small_pivot` and `large_pivot` |

## Exact arithmetic checks

[pcc:unverified] The [verifier](pivot_products.py) computes each principal minor
with [integer determinant elimination](principal_complements.py).
It obtains $m=sM_T e_j$ with a positive integer denominator $s$
by [interior elimination](harmonic_measure.py). For $p=(Lm)_j$
it checks $p>0$ and $s\,d(S)=p\,d(T)$. It then verifies $m_j=s$
and every row of $A_S m=p e_j$. A positive determinant makes the
residual check a certificate for the unique inverse column $m/p$.

[pcc:unverified] The [update enumeration](single_flux.py) covers
all 242,512 one-vertex additions to nonempty boundaries through
order 12. On each of the 38 larger matrices the three tests add
the last vertex to the first singleton, vertex 1 to the even
indices, and the last vertex to all other vertices. Indices start
at zero.

[pcc:unverified] On each of the 90 matrices of order $n\ge3$, the
verifier withholds the last $\min(6,n-1)$ vertices, then inserts
them in ascending and descending order. It recomputes each pivot
as $p/s$ from the response, compares every prefix product with
the determinant ratio, and checks both full products directly.
The other 26 matrices have one vertex. The path steps are separate
from the update counts below.

[pcc:unverified] Python 3.12.14 with Rust 1.78.0 and 1.100.1 gave
identical output. Field orders 8 and 19 use direct weight graphs
and the remaining orders use basis-image incidence. Each partition
counts separately.

| Field order | Matrices | Updates | Paths |
| ---: | ---: | ---: | ---: |
| 5 | 24 | 248 | 32 |
| 7 | 48 | 215192 | 80 |
| 8 | 2 | 3 | 2 |
| 9 | 32 | 272 | 48 |
| 19 | 10 | 26911 | 18 |
| **Total** | **116** | **242626** | **180** |

<details>
<summary>Determinant and path checks by partition</summary>

```text
Q=19 d=1 g=1 N=324 updates=3 paths=2
Q=19 d=1 g=3 N=108 updates=3 paths=2
Q=19 d=2 g=1 N=81 updates=3 paths=2
Q=19 d=2 g=3 N=27 updates=3 paths=2
Q=19 d=3 g=1 N=36 updates=3 paths=2
Q=19 d=3 g=3 N=12 updates=24564 paths=2
Q=19 d=6 g=1 N=9 updates=2295 paths=2
Q=19 d=6 g=3 N=3 updates=9 paths=2
Q=19 d=9 g=1 N=4 updates=28 paths=2
Q=19 d=18 g=1 N=1 updates=0 paths=0
Q=8 d=1 g=1 N=49 updates=3 paths=2
Q=8 d=7 g=1 N=1 updates=0 paths=0
Q=5 d=1 g=1 N=16 updates=3 paths=2
Q=5 d=2 g=1 N=4 updates=28 paths=2
Q=5 d=4 g=1 N=1 updates=0 paths=0
Q=5 d=1 g=1 N=16 updates=3 paths=2
Q=5 d=2 g=1 N=4 updates=28 paths=2
Q=5 d=4 g=1 N=1 updates=0 paths=0
Q=5 d=1 g=1 N=16 updates=3 paths=2
Q=5 d=2 g=1 N=4 updates=28 paths=2
Q=5 d=4 g=1 N=1 updates=0 paths=0
Q=5 d=1 g=1 N=16 updates=3 paths=2
Q=5 d=2 g=1 N=4 updates=28 paths=2
Q=5 d=4 g=1 N=1 updates=0 paths=0
Q=5 d=1 g=1 N=16 updates=3 paths=2
Q=5 d=2 g=1 N=4 updates=28 paths=2
Q=5 d=4 g=1 N=1 updates=0 paths=0
Q=5 d=1 g=1 N=16 updates=3 paths=2
Q=5 d=2 g=1 N=4 updates=28 paths=2
Q=5 d=4 g=1 N=1 updates=0 paths=0
Q=5 d=1 g=1 N=16 updates=3 paths=2
Q=5 d=2 g=1 N=4 updates=28 paths=2
Q=5 d=4 g=1 N=1 updates=0 paths=0
Q=5 d=1 g=1 N=16 updates=3 paths=2
Q=5 d=2 g=1 N=4 updates=28 paths=2
Q=5 d=4 g=1 N=1 updates=0 paths=0
Q=7 d=1 g=1 N=36 updates=3 paths=2
Q=7 d=1 g=3 N=12 updates=24564 paths=2
Q=7 d=2 g=1 N=9 updates=2295 paths=2
Q=7 d=2 g=3 N=3 updates=9 paths=2
Q=7 d=3 g=1 N=4 updates=28 paths=2
Q=7 d=6 g=1 N=1 updates=0 paths=0
Q=7 d=1 g=1 N=36 updates=3 paths=2
Q=7 d=1 g=3 N=12 updates=24564 paths=2
Q=7 d=2 g=1 N=9 updates=2295 paths=2
Q=7 d=2 g=3 N=3 updates=9 paths=2
Q=7 d=3 g=1 N=4 updates=28 paths=2
Q=7 d=6 g=1 N=1 updates=0 paths=0
Q=7 d=1 g=1 N=36 updates=3 paths=2
Q=7 d=1 g=3 N=12 updates=24564 paths=2
Q=7 d=2 g=1 N=9 updates=2295 paths=2
Q=7 d=2 g=3 N=3 updates=9 paths=2
Q=7 d=3 g=1 N=4 updates=28 paths=2
Q=7 d=6 g=1 N=1 updates=0 paths=0
Q=7 d=1 g=1 N=36 updates=3 paths=2
Q=7 d=1 g=3 N=12 updates=24564 paths=2
Q=7 d=2 g=1 N=9 updates=2295 paths=2
Q=7 d=2 g=3 N=3 updates=9 paths=2
Q=7 d=3 g=1 N=4 updates=28 paths=2
Q=7 d=6 g=1 N=1 updates=0 paths=0
Q=7 d=1 g=1 N=36 updates=3 paths=2
Q=7 d=1 g=3 N=12 updates=24564 paths=2
Q=7 d=2 g=1 N=9 updates=2295 paths=2
Q=7 d=2 g=3 N=3 updates=9 paths=2
Q=7 d=3 g=1 N=4 updates=28 paths=2
Q=7 d=6 g=1 N=1 updates=0 paths=0
Q=7 d=1 g=1 N=36 updates=3 paths=2
Q=7 d=1 g=3 N=12 updates=24564 paths=2
Q=7 d=2 g=1 N=9 updates=2295 paths=2
Q=7 d=2 g=3 N=3 updates=9 paths=2
Q=7 d=3 g=1 N=4 updates=28 paths=2
Q=7 d=6 g=1 N=1 updates=0 paths=0
Q=7 d=1 g=1 N=36 updates=3 paths=2
Q=7 d=1 g=3 N=12 updates=24564 paths=2
Q=7 d=2 g=1 N=9 updates=2295 paths=2
Q=7 d=2 g=3 N=3 updates=9 paths=2
Q=7 d=3 g=1 N=4 updates=28 paths=2
Q=7 d=6 g=1 N=1 updates=0 paths=0
Q=7 d=1 g=1 N=36 updates=3 paths=2
Q=7 d=1 g=3 N=12 updates=24564 paths=2
Q=7 d=2 g=1 N=9 updates=2295 paths=2
Q=7 d=2 g=3 N=3 updates=9 paths=2
Q=7 d=3 g=1 N=4 updates=28 paths=2
Q=7 d=6 g=1 N=1 updates=0 paths=0
Q=9 d=1 g=1 N=64 updates=3 paths=2
Q=9 d=2 g=1 N=16 updates=3 paths=2
Q=9 d=4 g=1 N=4 updates=28 paths=2
Q=9 d=8 g=1 N=1 updates=0 paths=0
Q=9 d=1 g=1 N=64 updates=3 paths=2
Q=9 d=2 g=1 N=16 updates=3 paths=2
Q=9 d=4 g=1 N=4 updates=28 paths=2
Q=9 d=8 g=1 N=1 updates=0 paths=0
Q=9 d=1 g=1 N=64 updates=3 paths=2
Q=9 d=2 g=1 N=16 updates=3 paths=2
Q=9 d=4 g=1 N=4 updates=28 paths=2
Q=9 d=8 g=1 N=1 updates=0 paths=0
Q=9 d=1 g=1 N=64 updates=3 paths=2
Q=9 d=2 g=1 N=16 updates=3 paths=2
Q=9 d=4 g=1 N=4 updates=28 paths=2
Q=9 d=8 g=1 N=1 updates=0 paths=0
Q=9 d=1 g=1 N=64 updates=3 paths=2
Q=9 d=2 g=1 N=16 updates=3 paths=2
Q=9 d=4 g=1 N=4 updates=28 paths=2
Q=9 d=8 g=1 N=1 updates=0 paths=0
Q=9 d=1 g=1 N=64 updates=3 paths=2
Q=9 d=2 g=1 N=16 updates=3 paths=2
Q=9 d=4 g=1 N=4 updates=28 paths=2
Q=9 d=8 g=1 N=1 updates=0 paths=0
Q=9 d=1 g=1 N=64 updates=3 paths=2
Q=9 d=2 g=1 N=16 updates=3 paths=2
Q=9 d=4 g=1 N=4 updates=28 paths=2
Q=9 d=8 g=1 N=1 updates=0 paths=0
Q=9 d=1 g=1 N=64 updates=3 paths=2
Q=9 d=2 g=1 N=16 updates=3 paths=2
Q=9 d=4 g=1 N=4 updates=28 paths=2
Q=9 d=8 g=1 N=1 updates=0 paths=0
matrices=116 updates=242626 paths=180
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
sha256sum PivotDeterminant.lean PivotInverse.lean PivotChains.lean PivotFamilies.lean pivot_products.py single_flux.py boundary_flux.py harmonic_measure.py principal_complements.py green_matrix.py laplacian_cofactors.py characteristic_polynomial.py weighted_quotient.rs SingleFamilies.lean
python3 -B pivot_products.py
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
    PivotDeterminant PivotInverse PivotChains PivotFamilies
do
  lake env lean -R "$study" -o "$build/$module.olean" "$study/$module.lean"
done
lake env leanchecker -v PivotDeterminant PivotInverse PivotChains PivotFamilies
```

<details>
<summary>Source digests, axiom reports and kernel replay</summary>

```text
0962b9da9b820ab6c3f4b958b1917ef1da595bae4751a6e89ae998bbae8cbc92  PivotDeterminant.lean
fed1ea9ee43d3a31369a4df063e98a4c5cc57031188cabf53f364be0241e8d18  PivotInverse.lean
8c0d8a2c14134d0e8a45d919e8be32bb634f38dd8abf17a2806c7cd3d7da45d7  PivotChains.lean
17ff6ff7e3c1ffdf5f3592b25a86bfa741b0dc516c390ac32bf4ac908e296eb7  PivotFamilies.lean
4bc3d87e6531197544081872fd45b9c15755a8ffa4543e64e5d00ac146739c83  pivot_products.py
ea0fb6010d441b4ddff2f72de3151b4e4f520dccafaf66f79fba27a55c8d02d2  single_flux.py
5bd97cb38138b36ad62e8dd75c9495c4240bf3217dcc2ba00fcf4554dddf2bec  boundary_flux.py
0e9e6d6a40096b85658dba60db948a605f77507558c116932f84976549fdb1f0  harmonic_measure.py
39eb02956e4368ae014fa2ab27801f296eb46af706747545fbbd702afc3b6551  principal_complements.py
e6734ec13b3dad4e0afaaa29ba1372876b4bd488cb65c9a6eddf3cbe974de66f  green_matrix.py
29547fbd554f583b4adf6ccd6c5b21207425482e540367dbd301716af57a1cd4  laplacian_cofactors.py
2326ad9041e70531c42d681d784ac7e884a8184a9c71bf0dbec42dc9d3f4e754  characteristic_polynomial.py
dfd3b7df3a3dfd5563da4176b95f504d08b5fbfac1452d765b0ff6324da68967  weighted_quotient.rs
38fbd86adafcbf85e595f87f227301eca884c43c738c599a5f71a398d7bed3a6  SingleFamilies.lean

'ChebyshevLocal.Effective.unpin_added_row' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.pinned_measure_column' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.pivot_determinant' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.pivot_ratio' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.unpinned_measure_column' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.pivot_inverse_column' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.pivot_inverse_diagonal' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.pivot_chain_subset' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.pivot_chain_telescope' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.pivot_chain_ratio' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.pivot_chain_independent' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.pivot_chain_full' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.quotient_pivot' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.small_pivot' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.large_pivot' depends on axioms: [propext, Classical.choice, Quot.sound]
replaying PivotFamilies
replaying PivotChains
replaying PivotInverse
replaying PivotDeterminant
```

</details>
