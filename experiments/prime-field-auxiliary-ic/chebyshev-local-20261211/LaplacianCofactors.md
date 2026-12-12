# Signed cofactors of the quotient Laplacian

Let $K$ be a field of order $Q\ge5$. Fix a three-cycle $h$ conjugate
to its inverse in $H\le S_4$. Let $D\le K^\times$ have order $d$ and
index $\ell=(Q-1)/d$. Put $g=1$ for $A_D$ and $g=\gcd(\ell,3)$ for
$B_D$. To reserve $L$ for the Laplacian, write

$$
n=Q-1,\quad k=3(n-1),\quad q=\ell/g,\quad N=gq^2,\quad
r=3(q-1),\quad s=N-1-r.
$$

Let $W$ be the [weighted quotient](WeightedQuotient.md), $J$ the
all-ones matrix and $L=kI-W$. The rational kernel of $L$ consists
exactly of constant vectors. Its determinant is zero and

$$
\operatorname{adj}(L)=\tau J,\qquad
\tau=\frac{(2n)^r(3n)^s}{N}>0.
$$

Thus **every signed cofactor has the same positive value**. For the
cofactor at row $a$ and column $b$, replace row $a$ by the coordinate
row at $b$ and take the determinant. Expansion along that row includes
the cofactor sign. In Lean this is `Matrix.adjugate_apply` with the
indices reversed. When $N=1$ we have $q=g=1$, $r=s=0$ and $\tau=1$,
as required for the empty minor of the zero matrix of order one.

## Proof

The row sums of $W$ equal $k$, so constants lie in the kernel.
Conversely $Lv=0$ implies $Wv=kv$. The
[constant projector](QuotientSpectrum.md) fixes every such $v$.
Its rows are identical, so its image consists of constant vectors.

By the [characteristic polynomial formula](CharacteristicPolynomial.md),

$$
\chi_W(X)=(X-k)p(X),\qquad p(X)=(X-(n-3))^r(X+3)^s.
$$

Evaluation at $k$ gives $\det L=0$. From $L\operatorname{adj}(L)=0$
each adjugate column lies in the kernel. Hence
$J\operatorname{adj}(L)=N\operatorname{adj}(L)$.

To compute the column sums, symmetry gives $JW=kJ$. Work over
$\mathbb Q[X]$ and let $M=XI-W$. Multiplying $JM=(X-k)J$ on the
right by $\operatorname{adj}(M)$ gives

$$
(X-k)J\operatorname{adj}(M)=(X-k)p(X)J.
$$

Cancel $X-k$ entry by entry in the polynomial ring. Only now evaluate
at $k$. The adjugate commutes with evaluation since its entries are
signed determinants. Thus $N\operatorname{adj}(L)=p(k)J$.
The two differences $k-(n-3)=2n$ and $k+3=3n$ give the claimed
formula. Positivity follows from $n,N>0$.

| Lean source | Main results |
| --- | --- |
| [AdjugateSpecialization](AdjugateSpecialization.lean) | Polynomial cancellation and specialization for any rational matrices with $JA=kJ$ and the given linear factor |
| [LaplacianKernel](LaplacianKernel.lean) | Kernel, determinant and constant adjugate columns |
| [LaplacianAdjugate](LaplacianAdjugate.lean) | Column sums and the full adjugate formula |
| [CofactorFamilies](CofactorFamilies.lean) | Signed cofactors, positivity, the singleton case and both family laws |

## Independent integer certificates

The [Python verifier](laplacian_cofactors.py) uses the
[matrix exporter](characteristic_polynomial.py) to obtain the rows of
$W$ from the [graph calculation](weighted_quotient.rs). The certificate
routine accepts only this matrix and builds $L$ from the observed row
sums. It checks both the row and column sums of $L$ are zero. This
gives right and left null vectors of ones and bounds the rank by $N-1$.

Deleting the first row and column gives a principal minor. The verifier
computes its determinant by fraction-free Bareiss elimination with
row swaps and exact division checks. A nonzero result gives the opposite
rank bound. Each nullspace therefore has dimension one. The adjugate
identities on both sides force all rows and columns of the adjugate
to be constant, and the computed principal minor fixes the common value.

Only after constructing this certificate does the verifier compare the
valency, size and every adjugate entry with the parameter formulas.
For matrices of order at most twelve it also deletes each row and
column in turn and checks every signed minor directly. The last column
counts this additional check, including its repeated principal minor.

[pcc:unverified] Python 3.12.14 with Rust 1.78.0 and 1.100.1 produced
identical output. All 116 rank certificates and 177,391 entry checks
passed, including 26 one-block matrices. Orders 8 and 19 use direct
weight graphs and the other orders use basis-image incidence.
Partitions are counted separately.

| Field order | Matrices | Entries certified | Direct signed minors |
| ---: | ---: | ---: | ---: |
| 5 | 24 | 2184 | 136 |
| 7 | 48 | 12376 | 2008 |
| 8 | 2 | 2402 | 1 |
| 9 | 32 | 34952 | 136 |
| 19 | 10 | 125477 | 251 |
| **Total** | **116** | **177391** | **2532** |

<details>
<summary>Ranks, direct checks and common cofactors</summary>

```text
Q=19 d=1 g=1 N=324 rank=323 direct=0 tau=118028041516366743438505090853614455397868664100534182372666188693935896351016907923691316574137362405078073071849998242679127573916002875772670860462199514270922060258046882237451766275586244931633466808622798590931002960913499245453561651296617618198938837579376061028201779761110239984233966886401629321194369394259933208293479927890541222857374945261778354666140229995945221555181898701492710668578453229627592375225935242402475064865683138062707649376841464051341224295575852219353292547868984922216359094883460528072043708155614425405586407424
Q=19 d=1 g=3 N=108 rank=107 direct=0 tau=4912919631425165651845781911130024888585162926131563542894611645922507764128401873259098385133439346432695607762582090014481891349350916699886713761139393111705995583884442627735552
Q=19 d=2 g=1 N=81 rank=80 direct=0 tau=2863027698352192129635498615740511175467835211969142535413197924964400015456502332573342987073910720914752352562684997131816514093056
Q=19 d=2 g=3 N=27 rank=26 direct=0 tau=3583657010249445792892350751924162834464768
Q=19 d=3 g=1 N=36 rank=35 direct=0 tau=272967038006549210935069360652938809752413760093857775616
Q=19 d=3 g=3 N=12 rank=11 direct=144 tau=281110025686560768
Q=19 d=6 g=1 N=9 rank=8 direct=81 tau=705277476864
Q=19 d=6 g=3 N=3 rank=2 direct=9 tau=972
Q=19 d=9 g=1 N=4 rank=3 direct=16 tau=11664
Q=19 d=18 g=1 N=1 rank=0 direct=1 tau=1
Q=8 d=1 g=1 N=49 rank=48 direct=0 tau=40428479147155002931942947129951127121516889486756203986944
Q=8 d=7 g=1 N=1 rank=0 direct=1 tau=1
Q=5 d=1 g=1 N=16 rank=15 direct=0 tau=25048249270272
Q=5 d=2 g=1 N=4 rank=3 direct=16 tau=128
Q=5 d=4 g=1 N=1 rank=0 direct=1 tau=1
Q=5 d=1 g=1 N=16 rank=15 direct=0 tau=25048249270272
Q=5 d=2 g=1 N=4 rank=3 direct=16 tau=128
Q=5 d=4 g=1 N=1 rank=0 direct=1 tau=1
Q=5 d=1 g=1 N=16 rank=15 direct=0 tau=25048249270272
Q=5 d=2 g=1 N=4 rank=3 direct=16 tau=128
Q=5 d=4 g=1 N=1 rank=0 direct=1 tau=1
Q=5 d=1 g=1 N=16 rank=15 direct=0 tau=25048249270272
Q=5 d=2 g=1 N=4 rank=3 direct=16 tau=128
Q=5 d=4 g=1 N=1 rank=0 direct=1 tau=1
Q=5 d=1 g=1 N=16 rank=15 direct=0 tau=25048249270272
Q=5 d=2 g=1 N=4 rank=3 direct=16 tau=128
Q=5 d=4 g=1 N=1 rank=0 direct=1 tau=1
Q=5 d=1 g=1 N=16 rank=15 direct=0 tau=25048249270272
Q=5 d=2 g=1 N=4 rank=3 direct=16 tau=128
Q=5 d=4 g=1 N=1 rank=0 direct=1 tau=1
Q=5 d=1 g=1 N=16 rank=15 direct=0 tau=25048249270272
Q=5 d=2 g=1 N=4 rank=3 direct=16 tau=128
Q=5 d=4 g=1 N=1 rank=0 direct=1 tau=1
Q=5 d=1 g=1 N=16 rank=15 direct=0 tau=25048249270272
Q=5 d=2 g=1 N=4 rank=3 direct=16 tau=128
Q=5 d=4 g=1 N=1 rank=0 direct=1 tau=1
Q=7 d=1 g=1 N=36 rank=35 direct=0 tau=5455898622887157409341192303081619980288
Q=7 d=1 g=3 N=12 rank=11 direct=144 tau=1586874322944
Q=7 d=2 g=1 N=9 rank=8 direct=81 tau=107495424
Q=7 d=2 g=3 N=3 rank=2 direct=9 tau=108
Q=7 d=3 g=1 N=4 rank=3 direct=16 tau=432
Q=7 d=6 g=1 N=1 rank=0 direct=1 tau=1
Q=7 d=1 g=1 N=36 rank=35 direct=0 tau=5455898622887157409341192303081619980288
Q=7 d=1 g=3 N=12 rank=11 direct=144 tau=1586874322944
Q=7 d=2 g=1 N=9 rank=8 direct=81 tau=107495424
Q=7 d=2 g=3 N=3 rank=2 direct=9 tau=108
Q=7 d=3 g=1 N=4 rank=3 direct=16 tau=432
Q=7 d=6 g=1 N=1 rank=0 direct=1 tau=1
Q=7 d=1 g=1 N=36 rank=35 direct=0 tau=5455898622887157409341192303081619980288
Q=7 d=1 g=3 N=12 rank=11 direct=144 tau=1586874322944
Q=7 d=2 g=1 N=9 rank=8 direct=81 tau=107495424
Q=7 d=2 g=3 N=3 rank=2 direct=9 tau=108
Q=7 d=3 g=1 N=4 rank=3 direct=16 tau=432
Q=7 d=6 g=1 N=1 rank=0 direct=1 tau=1
Q=7 d=1 g=1 N=36 rank=35 direct=0 tau=5455898622887157409341192303081619980288
Q=7 d=1 g=3 N=12 rank=11 direct=144 tau=1586874322944
Q=7 d=2 g=1 N=9 rank=8 direct=81 tau=107495424
Q=7 d=2 g=3 N=3 rank=2 direct=9 tau=108
Q=7 d=3 g=1 N=4 rank=3 direct=16 tau=432
Q=7 d=6 g=1 N=1 rank=0 direct=1 tau=1
Q=7 d=1 g=1 N=36 rank=35 direct=0 tau=5455898622887157409341192303081619980288
Q=7 d=1 g=3 N=12 rank=11 direct=144 tau=1586874322944
Q=7 d=2 g=1 N=9 rank=8 direct=81 tau=107495424
Q=7 d=2 g=3 N=3 rank=2 direct=9 tau=108
Q=7 d=3 g=1 N=4 rank=3 direct=16 tau=432
Q=7 d=6 g=1 N=1 rank=0 direct=1 tau=1
Q=7 d=1 g=1 N=36 rank=35 direct=0 tau=5455898622887157409341192303081619980288
Q=7 d=1 g=3 N=12 rank=11 direct=144 tau=1586874322944
Q=7 d=2 g=1 N=9 rank=8 direct=81 tau=107495424
Q=7 d=2 g=3 N=3 rank=2 direct=9 tau=108
Q=7 d=3 g=1 N=4 rank=3 direct=16 tau=432
Q=7 d=6 g=1 N=1 rank=0 direct=1 tau=1
Q=7 d=1 g=1 N=36 rank=35 direct=0 tau=5455898622887157409341192303081619980288
Q=7 d=1 g=3 N=12 rank=11 direct=144 tau=1586874322944
Q=7 d=2 g=1 N=9 rank=8 direct=81 tau=107495424
Q=7 d=2 g=3 N=3 rank=2 direct=9 tau=108
Q=7 d=3 g=1 N=4 rank=3 direct=16 tau=432
Q=7 d=6 g=1 N=1 rank=0 direct=1 tau=1
Q=7 d=1 g=1 N=36 rank=35 direct=0 tau=5455898622887157409341192303081619980288
Q=7 d=1 g=3 N=12 rank=11 direct=144 tau=1586874322944
Q=7 d=2 g=1 N=9 rank=8 direct=81 tau=107495424
Q=7 d=2 g=3 N=3 rank=2 direct=9 tau=108
Q=7 d=3 g=1 N=4 rank=3 direct=16 tau=432
Q=7 d=6 g=1 N=1 rank=0 direct=1 tau=1
Q=9 d=1 g=1 N=64 rank=63 direct=0 tau=2813272582396610934621267017040112974291528089473019634423966676932002180543545344
Q=9 d=2 g=1 N=16 rank=15 direct=0 tau=820781032088272896
Q=9 d=4 g=1 N=4 rank=3 direct=16 tau=1024
Q=9 d=8 g=1 N=1 rank=0 direct=1 tau=1
Q=9 d=1 g=1 N=64 rank=63 direct=0 tau=2813272582396610934621267017040112974291528089473019634423966676932002180543545344
Q=9 d=2 g=1 N=16 rank=15 direct=0 tau=820781032088272896
Q=9 d=4 g=1 N=4 rank=3 direct=16 tau=1024
Q=9 d=8 g=1 N=1 rank=0 direct=1 tau=1
Q=9 d=1 g=1 N=64 rank=63 direct=0 tau=2813272582396610934621267017040112974291528089473019634423966676932002180543545344
Q=9 d=2 g=1 N=16 rank=15 direct=0 tau=820781032088272896
Q=9 d=4 g=1 N=4 rank=3 direct=16 tau=1024
Q=9 d=8 g=1 N=1 rank=0 direct=1 tau=1
Q=9 d=1 g=1 N=64 rank=63 direct=0 tau=2813272582396610934621267017040112974291528089473019634423966676932002180543545344
Q=9 d=2 g=1 N=16 rank=15 direct=0 tau=820781032088272896
Q=9 d=4 g=1 N=4 rank=3 direct=16 tau=1024
Q=9 d=8 g=1 N=1 rank=0 direct=1 tau=1
Q=9 d=1 g=1 N=64 rank=63 direct=0 tau=2813272582396610934621267017040112974291528089473019634423966676932002180543545344
Q=9 d=2 g=1 N=16 rank=15 direct=0 tau=820781032088272896
Q=9 d=4 g=1 N=4 rank=3 direct=16 tau=1024
Q=9 d=8 g=1 N=1 rank=0 direct=1 tau=1
Q=9 d=1 g=1 N=64 rank=63 direct=0 tau=2813272582396610934621267017040112974291528089473019634423966676932002180543545344
Q=9 d=2 g=1 N=16 rank=15 direct=0 tau=820781032088272896
Q=9 d=4 g=1 N=4 rank=3 direct=16 tau=1024
Q=9 d=8 g=1 N=1 rank=0 direct=1 tau=1
Q=9 d=1 g=1 N=64 rank=63 direct=0 tau=2813272582396610934621267017040112974291528089473019634423966676932002180543545344
Q=9 d=2 g=1 N=16 rank=15 direct=0 tau=820781032088272896
Q=9 d=4 g=1 N=4 rank=3 direct=16 tau=1024
Q=9 d=8 g=1 N=1 rank=0 direct=1 tau=1
Q=9 d=1 g=1 N=64 rank=63 direct=0 tau=2813272582396610934621267017040112974291528089473019634423966676932002180543545344
Q=9 d=2 g=1 N=16 rank=15 direct=0 tau=820781032088272896
Q=9 d=4 g=1 N=4 rank=3 direct=16 tau=1024
Q=9 d=8 g=1 N=1 rank=0 direct=1 tau=1
matrices=116 entries=177391 direct=2532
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
sha256sum AdjugateSpecialization.lean LaplacianKernel.lean LaplacianAdjugate.lean CofactorFamilies.lean laplacian_cofactors.py characteristic_polynomial.py weighted_quotient.rs CharpolyFamilies.lean
python3 -B laplacian_cofactors.py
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
    AdjugateSpecialization LaplacianKernel LaplacianAdjugate CofactorFamilies
do
  lake env lean -R "$study" -o "$build/$module.olean" "$study/$module.lean"
done
lake env leanchecker -v AdjugateSpecialization LaplacianKernel LaplacianAdjugate CofactorFamilies
```

<details>
<summary>Source digests, axiom reports and kernel replay</summary>

```text
426702989957b494bb66a9b36c74bd49298bad6aaacc11eb7124974edd413b11  AdjugateSpecialization.lean
89fe26ea4851bc10723ce73f73eb845073529813b3b20f340cf4923c0cdc9210  LaplacianKernel.lean
7caf48802daeb2f2c3695a3bf5bfd5aa424da48c62fbd3aafb08090e4c53d946  LaplacianAdjugate.lean
37243692a799c29f3b3c35a480dfffad2dfc868636a85000143aefad090b478f  CofactorFamilies.lean
29547fbd554f583b4adf6ccd6c5b21207425482e540367dbd301716af57a1cd4  laplacian_cofactors.py
2326ad9041e70531c42d681d784ac7e884a8184a9c71bf0dbec42dc9d3f4e754  characteristic_polynomial.py
dfd3b7df3a3dfd5563da4176b95f504d08b5fbfac1452d765b0ff6324da68967  weighted_quotient.rs
8a63251c7ef5f66d6e790751f3263a6d61a5a8f6412e23f5a39b850bc6b05062  CharpolyFamilies.lean

'ChebyshevLocal.Effective.constant_charmatrix' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.adjugate_polynomial' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.adjugate_specialize' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.laplacian_kernel' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.quotient_factor' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.laplacian_singular' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.adjugate_column' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.residual_value' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.laplacian_column_sums' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.laplacian_adjugate' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.lap_cofactor_positive' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.one_block_cofactor' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.laplacian_signed_cofactor' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.laplacian_law' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.small_laplacian_law' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.large_laplacian_law' depends on axioms: [propext, Classical.choice, Quot.sound]
replaying CofactorFamilies
replaying LaplacianAdjugate
replaying LaplacianKernel
replaying AdjugateSpecialization
```

</details>
