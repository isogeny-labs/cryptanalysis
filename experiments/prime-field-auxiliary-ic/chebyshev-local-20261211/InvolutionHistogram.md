# Class-size distributions of involutions

For each finite field of order $Q$ put $t=Q-1$, $g=\gcd(2,t)$ and
$d=t^2/g$. Write $\delta_s(n)=1$ if $n=s$ and zero otherwise.
The histogram $A_H(n)$ counts full conjugacy classes of **elements
of exact order two** that contain $n$ elements. Here the conjugating
group is the [effective group](EffectiveGroup.md) with vertex group $H$.

Add the two columns in each row. The diagonal column vanishes when
$Q$ is even. The formula applies to every $n$, including zero.

| Vertex subgroup | Diagonal contribution for odd $Q$ | Nonidentity projection, all $Q$ |
| --- | --- | --- |
| Klein | $7\delta_1+2\delta_4$ | $3g^2\delta_d$ |
| Preserving the first matching | $3\delta_1+2\delta_2+2\delta_4$ | $g^2(\delta_d+\delta_{2d}+\delta_{2t})$ |
| Full | $\delta_1+2\delta_3+2\delta_4$ | $g^2(\delta_{3d}+\delta_{6t})$ |

## Why these multiplicities occur

The [classification](AllInvolutionClasses.md) splits the classes into
diagonal and projected parts. The [class-size formulas](InvolutionCentralizers.md)
determine the contribution of each representative.

In odd characteristic the two common signs give two copies of every
vertex pattern orbit. Remove one size-one class for the identity.
The empty pattern therefore contributes one size-one class. The
singleton orbit contributes two size-four classes. The three pair
partitions have orbit sizes $1,1,1$ for Klein, $1,2$ for matching and
$3$ for the full group. Each orbit contributes twice at its size.
In characteristic two there is no diagonal involution.

Over each vertex conjugacy class of order two there are $g^2$ full
classes of lifts, all of the same size. The three Klein representatives
have size $d$ after lifting. In the matching group the two double
transposition representatives give $d$ and $2d$, while transpositions
give $2t$. In the full group the lifted sizes are $3d$ for double
transpositions and $6t$ for transpositions.

## When distinct size expressions coincide

After collecting terms with identical expressions, the remaining
terms have distinct sizes except in the following bins. Class counts
add even when different projection types produce the same size.

| Group | $Q$ | Size | Contributions | Classes |
| --- | ---: | ---: | --- | ---: |
| Matching | 2 | 2 | $2d,2t$ | 2 |
| Matching | 3 | 2 | Diagonal and $d$ | 6 |
| Matching | 3 | 4 | Diagonal, $2d,2t$ | 10 |
| Matching | 5 | 8 | $d,2t$ | 8 |
| Full | 5 | 24 | $3d,6t$ | 8 |

For $Q\ge 6$ we have $t\ge 5$ and $g\le 2$, hence
$d\ge t^2/2>2t>4$. This separates all sizes in the matching row
and gives $3d>6t>4$ in the full row. The Klein row also has distinct
sizes. Direct evaluation for $2\le Q\le 5$ gives the table.

## Lean proof map

- [InvolutionHistogram](InvolutionHistogram.lean) defines the count as
  a subtype of `AllTwos` using the cardinality of the conjugacy class
  carrier. `histogram_split` transports it through the disjoint union.
- [KernelHistogram](KernelHistogram.lean) counts sign representatives
  and removes the identity at size one via `kernel_add_one`.
- [ProjectionHistogram](ProjectionHistogram.lean) sums over fibers of
  the map on actual conjugacy classes. [ProjectionRows](ProjectionRows.lean)
  evaluates the vertex representative sums.
- [HistogramFormulas](HistogramFormulas.lean) gives `klein_distribution`,
  `matching_distribution` and `full_distribution`.
- [HistogramCollisions](HistogramCollisions.lean) identifies the
  positive bins with membership in each size list. `size_collisions`
  characterizes repeated entries for all integer orders at least two,
  and `exceptional_bins` evaluates the merged multiplicities.

## Independent enumeration

[pcc:unverified] The [Rust checker](involution_histogram.rs) selects
involutions by squaring basis images and excluding the identity. It
constructs each conjugacy orbit by direct composition with all maps
and their inverses, then removes that orbit from the unseen set.
It compares the diagonal, projected and combined histograms separately
and checks that the weighted sum gives the observed involution count.

[pcc:unverified] Rust 1.78.0 and 1.100.1 agreed on all 228 classes
across 18 cases, counting overlapping groups separately. Output
entries give size followed by multiplicity. The field models of
orders four and nine use $i^2=i+1$ and $i^2=-1$ respectively.

```text
Q=2 Klein classes=3 collision=false sizes={1: 3}
Q=2 matching classes=3 collision=true sizes={1: 1, 2: 2}
Q=2 full classes=2 collision=false sizes={3: 1, 6: 1}
Q=3 Klein classes=21 collision=false sizes={1: 7, 2: 12, 4: 2}
Q=3 matching classes=19 collision=true sizes={1: 3, 2: 6, 4: 10}
Q=3 full classes=13 collision=false sizes={1: 1, 3: 2, 4: 2, 6: 4, 12: 4}
Q=4 Klein classes=3 collision=false sizes={9: 3}
Q=4 matching classes=3 collision=false sizes={6: 1, 9: 1, 18: 1}
Q=4 full classes=2 collision=false sizes={18: 1, 27: 1}
Q=5 Klein classes=21 collision=false sizes={1: 7, 4: 2, 8: 12}
Q=5 matching classes=19 collision=true sizes={1: 3, 2: 2, 4: 2, 8: 8, 16: 4}
Q=5 full classes=13 collision=true sizes={1: 1, 3: 2, 4: 2, 24: 8}
Q=7 Klein classes=21 collision=false sizes={1: 7, 4: 2, 18: 12}
Q=7 matching classes=19 collision=false sizes={1: 3, 2: 2, 4: 2, 12: 4, 18: 4, 36: 4}
Q=7 full classes=13 collision=false sizes={1: 1, 3: 2, 4: 2, 36: 4, 54: 4}
Q=9 Klein classes=21 collision=false sizes={1: 7, 4: 2, 32: 12}
Q=9 matching classes=19 collision=false sizes={1: 3, 2: 2, 4: 2, 16: 4, 32: 4, 64: 4}
Q=9 full classes=13 collision=false sizes={1: 1, 3: 2, 4: 2, 48: 4, 96: 4}
```

## Reproduction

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
sha256sum InvolutionHistogram.lean KernelHistogram.lean ProjectionHistogram.lean ProjectionRows.lean HistogramFormulas.lean HistogramCollisions.lean involution_histogram.rs InvolutionCentralizers.lean WordClassSizes.lean ProjectionFibers.lean
rustc -O --edition 2021 -D warnings involution_histogram.rs -o "$build/involution_histogram"
"$build/involution_histogram"
cd "$MATHLIB_PROJECT"
lake build Mathlib.GroupTheory.SemidirectProduct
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
    InvolutionHistogram KernelHistogram ProjectionHistogram ProjectionRows HistogramFormulas HistogramCollisions
do
  lake env lean -R "$study" -o "$build/$module.olean" "$study/$module.lean"
done
lake env leanchecker -v InvolutionHistogram KernelHistogram ProjectionHistogram ProjectionRows HistogramFormulas HistogramCollisions
```

<details>
<summary>Source digests, axiom reports and kernel replay</summary>

```text
2ec37fb7dca189884739280d9e4769dbac272319c75eaaacf3913aa5cd7f0e51  InvolutionHistogram.lean
706c8147729823d899b02b70fcb486a7b30997a09a46ea454ae47fd370a42f8c  KernelHistogram.lean
8927da0acc4887dc9053885b6c56cefe655b7dfc852280c13b266df3a87a681d  ProjectionHistogram.lean
203bebfc6a007d15d1728d9dbb68a8df24bf4734259e351269c437c5ddf85145  ProjectionRows.lean
3a2414df5ed9219e8f2f3e7060def016481aff27894c5770c9fc776867ece5aa  HistogramFormulas.lean
ff09fabad6f92757ad3e1a8de18b6a4b8a3c55b793d9bf17f0c870730bb13eed  HistogramCollisions.lean
584c449bd2c3ed8b33079fefcea72add0c890c745ceb8efe9190a917b9f745ab  involution_histogram.rs
901a60dfd583f4317f197c3e6a1d3bd3a01b1ca8e34b91812841cd6e9a79dbaa  InvolutionCentralizers.lean
5424e6756b6a331eaaf5ddee2d58c3ea1f4b90d9669b1a35490475322320b758  WordClassSizes.lean
e3962e4faeaef5217d9a47ea8ce9406812514f57378558e7441a113b20479dbf  ProjectionFibers.lean

'ChebyshevLocal.Effective.carrier_size' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.tally_sum' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.tally_bijective' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.histogram_split' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.sign_bijective' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.one_carrier_size' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.kernel_add_one' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.kernel_hist_rows' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.kernel_hist_two' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.klein_kernel_hist' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.matching_kernel_hist' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.full_kernel_hist' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.vertex_entry_bijective' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.projected_carrier_size' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.projected_hist_rows' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.klein_projected_hist' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.matching_projected_hist' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.full_projected_hist' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.klein_distribution' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.matching_distribution' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.full_distribution' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.sizeHit_pos' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.klein_support' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.matching_support' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.full_support' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.large_double_size' depends on axioms: [propext, Quot.sound]
'ChebyshevLocal.Effective.large_sizes_distinct' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.size_collisions' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.exceptional_bins' depends on axioms: [propext]
replaying HistogramCollisions
replaying HistogramFormulas
replaying ProjectionRows
replaying ProjectionHistogram
replaying KernelHistogram
replaying InvolutionHistogram
```

</details>
