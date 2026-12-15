# When deletion determinants give equality

Let $K$ be a finite field, $D\le K^\times$ a subgroup and $h$ a
three-cycle conjugate to its inverse in $H\le S_4$. In either
weighted quotient family $A_D$ or $B_D$, let $L$ be the Laplacian,
$d(S)=\det L[S^c,S^c]$ and $\Lambda_S$ the
[boundary response](BoundaryFlux.md).

Take two boundaries $A,B$ with nonempty intersection $C$. Let
$R=A\cup B$, $X=A\setminus B$ and $Y=B\setminus A$.
The [determinant inequality](PivotSquare.md) gives
$d(A)d(B)\ge d(C)d(R)$.

**Equality holds exactly when the response block with rows in $X$
and columns in $Y$ vanishes.** In formulas,

$$
d(A)d(B)=d(C)d(R)
\iff (\Lambda_R)_{ij}=0\quad\text{for every }i\in X,\ j\in Y.
$$

The indices are distinct and all off-diagonal responses are
nonpositive. Thus the inequality is strict exactly when there
exist $i\in X$ and $j\in Y$ with $(\Lambda_R)_{ij}<0$.

For nested boundaries one difference is empty, so equality is
automatic. For incomparable boundaries both differences are
nonempty. Every entry of the block must vanish for equality,
while any single negative entry certifies strictness.

## Equality of two pivots

Write $S+a=S\cup\{a\}$ and $c(S,a)=(\Lambda_{S+a})_{aa}$.
For $S\subseteq T$ and $a\notin T$, the pivot equals the energy
of the coordinate vector $e_a$ for the enlarged boundary.
Apply the [nested energy criterion](NestedFlux.md) to $S+a$
and $T+a$. The added vertices are exactly $T\setminus S$.
Using symmetry gives

$$
c(S,a)=c(T,a)
\iff (\Lambda_{T+a})_{aj}=0\quad\text{for all }j\in T\setminus S.
$$

## Induction on a common set of additions

Fix nonempty $S\subseteq T$ and let $U$ be disjoint from $T$.
We show that

$$
d(S)d(T\cup U)=d(S\cup U)d(T)
\iff (\Lambda_{T\cup U})_{ij}=0
\quad(i\in U,\ j\in T\setminus S).
$$

For empty $U$ the products are identical and the response condition
is vacuous. Now take $a$ outside $T\cup U$ and put
$P=S\cup U$, $Q=T\cup U$. Let
$x=d(S)d(Q+a)$, $y=d(P+a)d(T)$, $c=c(P,a)$ and $e=c(Q,a)$.
By the [pivot determinant formula](PivotDeterminant.md), the
inequality before adding $a$ is $ex\le cy$. Pivot monotonicity
and positivity give

$$
ex\le cy\le ey,\qquad e>0,\quad y>0.
$$

Consequently $x=y$ holds precisely when both $ex=cy$ and $c=e$.
The first equality is the induction hypothesis's determinant
condition. The second forces the new response row at $a$ to
vanish on $Q\setminus P=T\setminus S$.

For each such column $j$, the [rank-one update](SinglePivot.md)
has a factor $(\Lambda_{Q+a})_{aj}=0$. The entire column is
therefore unchanged by adding $a$. This transfers the old zero
conditions in both directions and completes the induction.

Finally choose $S=C$, $T=B$ and $U=X$. Then $S\cup U=A$,
$T\cup U=R$ and $T\setminus S=Y$, giving the stated criterion.

| Lean source | Results |
| --- | --- |
| [PivotEquality](PivotEquality.lean) | Symmetry, signs and equality of nested pivots |
| [EqualityStep](EqualityStep.lean) | Unchanged response columns and the equality step |
| [DeletionEquality](DeletionEquality.lean) | Common additions, general equality and strictness |
| [EqualityFamilies](EqualityFamilies.lean) | Nested and incomparable cases, `small_deletion_equality` and `large_deletion_equality` |

## Independent exact checks

The [verifier](deletion_equality.py) computes the four determinants
by [integer elimination](principal_complements.py). Separately,
it obtains $M_R$ by [harmonic extension](harmonic_measure.py) and
forms $L M_R$ with a common positive denominator. It checks each
entry of the indicated block for symmetry and sign. It compares
the zero and positive determinant differences respectively with
an all-zero block and the existence of a negative entry.

[pcc:unverified] Through order 9 the test enumerates unordered
overlapping pairs, including identical sets. Each vertex has four
membership patterns, of which three avoid simultaneous membership.
Thus $4^n-3^n$ ordered pairs overlap. Of these $2^n-1$ are fixed
by exchange, so the unordered count is $(4^n-3^n+2^n-1)/2$.
The nested count is $3^n-2^n$, obtained by specifying the smaller
nonempty set first. The 69 small matrices contribute 1,095,973 pairs.

[pcc:unverified] On each of the 47 larger matrices the test uses
five pairs. With indices starting at zero these are the full set
paired with itself, the even indices paired with the full set,
the two sets each omitting a different endpoint, the complements
of $\{1,2,n-1\}$ and $\{3,4,n-1\}$, and the even indices paired
with the odd indices augmented by zero.

[pcc:unverified] Python 3.12.14 with Rust 1.78.0 and 1.100.1 gave
identical output. Field orders 8 and 19 use direct weight graphs
and the rest use basis-image incidence. Counts distinguish quotient
partitions. The three outcome columns are disjoint.

| Field order | Matrices | Pairs | Nested | Incomparable equality | Strict |
| ---: | ---: | ---: | ---: | ---: | ---: |
| 5 | 24 | 808 | 544 | 8 | 256 |
| 7 | 48 | 972912 | 154080 | 224 | 818608 |
| 8 | 2 | 6 | 3 | 1 | 2 |
| 9 | 32 | 848 | 560 | 8 | 280 |
| 19 | 10 | 121634 | 19268 | 31 | 102335 |
| **Total** | **116** | **1096208** | **174455** | **272** | **921481** |

<details>
<summary>Equality checks by partition</summary>

```text
Q=19 d=1 g=1 N=324 pairs=5 nested=2 other_equal=0 strict=3
Q=19 d=1 g=3 N=108 pairs=5 nested=2 other_equal=1 strict=2
Q=19 d=2 g=1 N=81 pairs=5 nested=2 other_equal=1 strict=2
Q=19 d=2 g=3 N=27 pairs=5 nested=2 other_equal=1 strict=2
Q=19 d=3 g=1 N=36 pairs=5 nested=2 other_equal=1 strict=2
Q=19 d=3 g=3 N=12 pairs=5 nested=2 other_equal=0 strict=3
Q=19 d=6 g=1 N=9 pairs=121486 nested=19171 other_equal=27 strict=102288
Q=19 d=6 g=3 N=3 pairs=22 nested=19 other_equal=0 strict=3
Q=19 d=9 g=1 N=4 pairs=95 nested=65 other_equal=0 strict=30
Q=19 d=18 g=1 N=1 pairs=1 nested=1 other_equal=0 strict=0
Q=8 d=1 g=1 N=49 pairs=5 nested=2 other_equal=1 strict=2
Q=8 d=7 g=1 N=1 pairs=1 nested=1 other_equal=0 strict=0
Q=5 d=1 g=1 N=16 pairs=5 nested=2 other_equal=1 strict=2
Q=5 d=2 g=1 N=4 pairs=95 nested=65 other_equal=0 strict=30
Q=5 d=4 g=1 N=1 pairs=1 nested=1 other_equal=0 strict=0
Q=5 d=1 g=1 N=16 pairs=5 nested=2 other_equal=1 strict=2
Q=5 d=2 g=1 N=4 pairs=95 nested=65 other_equal=0 strict=30
Q=5 d=4 g=1 N=1 pairs=1 nested=1 other_equal=0 strict=0
Q=5 d=1 g=1 N=16 pairs=5 nested=2 other_equal=1 strict=2
Q=5 d=2 g=1 N=4 pairs=95 nested=65 other_equal=0 strict=30
Q=5 d=4 g=1 N=1 pairs=1 nested=1 other_equal=0 strict=0
Q=5 d=1 g=1 N=16 pairs=5 nested=2 other_equal=1 strict=2
Q=5 d=2 g=1 N=4 pairs=95 nested=65 other_equal=0 strict=30
Q=5 d=4 g=1 N=1 pairs=1 nested=1 other_equal=0 strict=0
Q=5 d=1 g=1 N=16 pairs=5 nested=2 other_equal=1 strict=2
Q=5 d=2 g=1 N=4 pairs=95 nested=65 other_equal=0 strict=30
Q=5 d=4 g=1 N=1 pairs=1 nested=1 other_equal=0 strict=0
Q=5 d=1 g=1 N=16 pairs=5 nested=2 other_equal=1 strict=2
Q=5 d=2 g=1 N=4 pairs=95 nested=65 other_equal=0 strict=30
Q=5 d=4 g=1 N=1 pairs=1 nested=1 other_equal=0 strict=0
Q=5 d=1 g=1 N=16 pairs=5 nested=2 other_equal=1 strict=2
Q=5 d=2 g=1 N=4 pairs=95 nested=65 other_equal=0 strict=30
Q=5 d=4 g=1 N=1 pairs=1 nested=1 other_equal=0 strict=0
Q=5 d=1 g=1 N=16 pairs=5 nested=2 other_equal=1 strict=2
Q=5 d=2 g=1 N=4 pairs=95 nested=65 other_equal=0 strict=30
Q=5 d=4 g=1 N=1 pairs=1 nested=1 other_equal=0 strict=0
Q=7 d=1 g=1 N=36 pairs=5 nested=2 other_equal=1 strict=2
Q=7 d=1 g=3 N=12 pairs=5 nested=2 other_equal=0 strict=3
Q=7 d=2 g=1 N=9 pairs=121486 nested=19171 other_equal=27 strict=102288
Q=7 d=2 g=3 N=3 pairs=22 nested=19 other_equal=0 strict=3
Q=7 d=3 g=1 N=4 pairs=95 nested=65 other_equal=0 strict=30
Q=7 d=6 g=1 N=1 pairs=1 nested=1 other_equal=0 strict=0
Q=7 d=1 g=1 N=36 pairs=5 nested=2 other_equal=1 strict=2
Q=7 d=1 g=3 N=12 pairs=5 nested=2 other_equal=0 strict=3
Q=7 d=2 g=1 N=9 pairs=121486 nested=19171 other_equal=27 strict=102288
Q=7 d=2 g=3 N=3 pairs=22 nested=19 other_equal=0 strict=3
Q=7 d=3 g=1 N=4 pairs=95 nested=65 other_equal=0 strict=30
Q=7 d=6 g=1 N=1 pairs=1 nested=1 other_equal=0 strict=0
Q=7 d=1 g=1 N=36 pairs=5 nested=2 other_equal=1 strict=2
Q=7 d=1 g=3 N=12 pairs=5 nested=2 other_equal=0 strict=3
Q=7 d=2 g=1 N=9 pairs=121486 nested=19171 other_equal=27 strict=102288
Q=7 d=2 g=3 N=3 pairs=22 nested=19 other_equal=0 strict=3
Q=7 d=3 g=1 N=4 pairs=95 nested=65 other_equal=0 strict=30
Q=7 d=6 g=1 N=1 pairs=1 nested=1 other_equal=0 strict=0
Q=7 d=1 g=1 N=36 pairs=5 nested=2 other_equal=1 strict=2
Q=7 d=1 g=3 N=12 pairs=5 nested=2 other_equal=0 strict=3
Q=7 d=2 g=1 N=9 pairs=121486 nested=19171 other_equal=27 strict=102288
Q=7 d=2 g=3 N=3 pairs=22 nested=19 other_equal=0 strict=3
Q=7 d=3 g=1 N=4 pairs=95 nested=65 other_equal=0 strict=30
Q=7 d=6 g=1 N=1 pairs=1 nested=1 other_equal=0 strict=0
Q=7 d=1 g=1 N=36 pairs=5 nested=2 other_equal=1 strict=2
Q=7 d=1 g=3 N=12 pairs=5 nested=2 other_equal=0 strict=3
Q=7 d=2 g=1 N=9 pairs=121486 nested=19171 other_equal=27 strict=102288
Q=7 d=2 g=3 N=3 pairs=22 nested=19 other_equal=0 strict=3
Q=7 d=3 g=1 N=4 pairs=95 nested=65 other_equal=0 strict=30
Q=7 d=6 g=1 N=1 pairs=1 nested=1 other_equal=0 strict=0
Q=7 d=1 g=1 N=36 pairs=5 nested=2 other_equal=1 strict=2
Q=7 d=1 g=3 N=12 pairs=5 nested=2 other_equal=0 strict=3
Q=7 d=2 g=1 N=9 pairs=121486 nested=19171 other_equal=27 strict=102288
Q=7 d=2 g=3 N=3 pairs=22 nested=19 other_equal=0 strict=3
Q=7 d=3 g=1 N=4 pairs=95 nested=65 other_equal=0 strict=30
Q=7 d=6 g=1 N=1 pairs=1 nested=1 other_equal=0 strict=0
Q=7 d=1 g=1 N=36 pairs=5 nested=2 other_equal=1 strict=2
Q=7 d=1 g=3 N=12 pairs=5 nested=2 other_equal=0 strict=3
Q=7 d=2 g=1 N=9 pairs=121486 nested=19171 other_equal=27 strict=102288
Q=7 d=2 g=3 N=3 pairs=22 nested=19 other_equal=0 strict=3
Q=7 d=3 g=1 N=4 pairs=95 nested=65 other_equal=0 strict=30
Q=7 d=6 g=1 N=1 pairs=1 nested=1 other_equal=0 strict=0
Q=7 d=1 g=1 N=36 pairs=5 nested=2 other_equal=1 strict=2
Q=7 d=1 g=3 N=12 pairs=5 nested=2 other_equal=0 strict=3
Q=7 d=2 g=1 N=9 pairs=121486 nested=19171 other_equal=27 strict=102288
Q=7 d=2 g=3 N=3 pairs=22 nested=19 other_equal=0 strict=3
Q=7 d=3 g=1 N=4 pairs=95 nested=65 other_equal=0 strict=30
Q=7 d=6 g=1 N=1 pairs=1 nested=1 other_equal=0 strict=0
Q=9 d=1 g=1 N=64 pairs=5 nested=2 other_equal=0 strict=3
Q=9 d=2 g=1 N=16 pairs=5 nested=2 other_equal=1 strict=2
Q=9 d=4 g=1 N=4 pairs=95 nested=65 other_equal=0 strict=30
Q=9 d=8 g=1 N=1 pairs=1 nested=1 other_equal=0 strict=0
Q=9 d=1 g=1 N=64 pairs=5 nested=2 other_equal=0 strict=3
Q=9 d=2 g=1 N=16 pairs=5 nested=2 other_equal=1 strict=2
Q=9 d=4 g=1 N=4 pairs=95 nested=65 other_equal=0 strict=30
Q=9 d=8 g=1 N=1 pairs=1 nested=1 other_equal=0 strict=0
Q=9 d=1 g=1 N=64 pairs=5 nested=2 other_equal=0 strict=3
Q=9 d=2 g=1 N=16 pairs=5 nested=2 other_equal=1 strict=2
Q=9 d=4 g=1 N=4 pairs=95 nested=65 other_equal=0 strict=30
Q=9 d=8 g=1 N=1 pairs=1 nested=1 other_equal=0 strict=0
Q=9 d=1 g=1 N=64 pairs=5 nested=2 other_equal=0 strict=3
Q=9 d=2 g=1 N=16 pairs=5 nested=2 other_equal=1 strict=2
Q=9 d=4 g=1 N=4 pairs=95 nested=65 other_equal=0 strict=30
Q=9 d=8 g=1 N=1 pairs=1 nested=1 other_equal=0 strict=0
Q=9 d=1 g=1 N=64 pairs=5 nested=2 other_equal=0 strict=3
Q=9 d=2 g=1 N=16 pairs=5 nested=2 other_equal=1 strict=2
Q=9 d=4 g=1 N=4 pairs=95 nested=65 other_equal=0 strict=30
Q=9 d=8 g=1 N=1 pairs=1 nested=1 other_equal=0 strict=0
Q=9 d=1 g=1 N=64 pairs=5 nested=2 other_equal=0 strict=3
Q=9 d=2 g=1 N=16 pairs=5 nested=2 other_equal=1 strict=2
Q=9 d=4 g=1 N=4 pairs=95 nested=65 other_equal=0 strict=30
Q=9 d=8 g=1 N=1 pairs=1 nested=1 other_equal=0 strict=0
Q=9 d=1 g=1 N=64 pairs=5 nested=2 other_equal=0 strict=3
Q=9 d=2 g=1 N=16 pairs=5 nested=2 other_equal=1 strict=2
Q=9 d=4 g=1 N=4 pairs=95 nested=65 other_equal=0 strict=30
Q=9 d=8 g=1 N=1 pairs=1 nested=1 other_equal=0 strict=0
Q=9 d=1 g=1 N=64 pairs=5 nested=2 other_equal=0 strict=3
Q=9 d=2 g=1 N=16 pairs=5 nested=2 other_equal=1 strict=2
Q=9 d=4 g=1 N=4 pairs=95 nested=65 other_equal=0 strict=30
Q=9 d=8 g=1 N=1 pairs=1 nested=1 other_equal=0 strict=0
matrices=116 pairs=1096208 nested=174455 other_equal=272 strict=921481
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
sha256sum PivotEquality.lean EqualityStep.lean DeletionEquality.lean EqualityFamilies.lean deletion_equality.py boundary_flux.py harmonic_measure.py principal_complements.py green_matrix.py laplacian_cofactors.py characteristic_polynomial.py weighted_quotient.rs InequalityFamilies.lean
python3 -B deletion_equality.py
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
    PivotMonotone PivotSquare DeletionInequality InequalityFamilies \
    PivotEquality EqualityStep DeletionEquality EqualityFamilies
do
  lake env lean -R "$study" -o "$build/$module.olean" "$study/$module.lean"
done
lake env leanchecker -v PivotEquality EqualityStep DeletionEquality EqualityFamilies
```

<details>
<summary>Source digests, axiom reports and kernel replay</summary>

```text
0f8566b8329e0a4eac16fd6f322dfa3742a2ecd8ace0c8993c4abed509c4ae39  PivotEquality.lean
479595b5729f471ac52f5709e1ec3c23417bffd0e5f842a4ddf682cfeb924c2a  EqualityStep.lean
eeb33c250560923c229c9eb090d67a559a6869f0540d73487fd7d634ac2fbaca  DeletionEquality.lean
c684ba4a01cc4168131657747b83635efd078f519dc14f02686b310c2c481f68  EqualityFamilies.lean
7c50d01603415802837d7f177e271a18b45e110fdc3868fc450827475fd7eab5  deletion_equality.py
5bd97cb38138b36ad62e8dd75c9495c4240bf3217dcc2ba00fcf4554dddf2bec  boundary_flux.py
0e9e6d6a40096b85658dba60db948a605f77507558c116932f84976549fdb1f0  harmonic_measure.py
39eb02956e4368ae014fa2ab27801f296eb46af706747545fbbd702afc3b6551  principal_complements.py
e6734ec13b3dad4e0afaaa29ba1372876b4bd488cb65c9a6eddf3cbe974de66f  green_matrix.py
29547fbd554f583b4adf6ccd6c5b21207425482e540367dbd301716af57a1cd4  laplacian_cofactors.py
2326ad9041e70531c42d681d784ac7e884a8184a9c71bf0dbec42dc9d3f4e754  characteristic_polynomial.py
dfd3b7df3a3dfd5563da4176b95f504d08b5fbfac1452d765b0ff6324da68967  weighted_quotient.rs
3c88002e8acc33bc32d9a718e1d2fcefb658ea40661d59c9428b64e3059ea771  InequalityFamilies.lean

'ChebyshevLocal.Effective.set_flux_symmetric' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.set_flux_nonpos' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.insert_pivot_equality' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.set_flux_unchanged' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.product_step_iff' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.common_equality_step' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.common_equality' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.determinant_equality' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.determinant_strict' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.determinant_nested' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.determinant_incomparable' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.quotient_deletion_equality' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.small_deletion_equality' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.large_deletion_equality' depends on axioms: [propext, Classical.choice, Quot.sound]
replaying EqualityFamilies
replaying DeletionEquality
replaying EqualityStep
replaying PivotEquality
```

</details>
