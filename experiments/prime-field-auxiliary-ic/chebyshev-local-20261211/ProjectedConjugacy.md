# Conjugacy of involutions with nonidentity vertex projection

Let $G=D\rtimes H$ be the [effective group](EffectiveGroup.md)
over a field $K$, with normalized diagonal subgroup $D=(K^\times)^4$
and vertex subgroup $H\le S_4$. Consider full $G$-conjugacy on
elements $x$ with $x^2=1$ and projection $h\ne1$. This excludes
involutions lying in $D$.

For a finite field of order $Q$ put $g=\gcd(2,Q-1)$. Each
$H$-conjugacy class of nonidentity projections of order two
contributes exactly $g^2$ conjugacy classes of lifts.

| Vertex group | Projection class representatives | $Q$ even, including $2$ | $Q$ odd |
| --- | --- | ---: | ---: |
| Klein | $(01)(23),(02)(13),(03)(12)$ | 3 | 12 |
| Preserving the first matching | $(01)(23),(02)(13),(01)$ | 3 | 12 |
| Full | $(01)(23),(01)$ | 2 | 8 |

## Conjugacy test over any field

Given lifts $x$ above $h$ and $y$ above $k$, first find $w\in H$
with $whw^{-1}=k$. If none exists, the projections already rule out
conjugacy. Otherwise conjugate $x$ by the pure vertex map $\sigma(w)$
and compare its [diagonal label](InvolutionNormalForms.md) to that
of $y$ in the fiber above $k$. Equality is necessary and sufficient.
Every choice of $w$ gives the same transported label. If $e$ is the
diagonal witness for the matching labels, $e\sigma(w)$ sends $x$
to $y$ by conjugation.

## Why the choice of vertex element disappears

Write the vertex factors as $v=(1,a,b,c)$ and the common factor as
$u$. A relabeling reading the old vertex $w(i)$ at new index $i$
has common factor $u v_{w(0)}^2$ and new vertex factors
$v_{w(i)}/v_{w(0)}$. In this calculation $w$ is the input relabeling,
the inverse of the projected permutation.

- For $(12)$ a commuting relabeling either fixes or exchanges $0,3$.
  Since $c^2=1$, the common factor stays $u$ and the new last factor
  is $c$ or $1/c=c$. This fixes both parts of the label $(u,c)$.
- For $(03)(12)$ a commuting relabeling sends $0,3$ to the endpoints
  of one of the two pairs. Both pairs have product $c$ since $ab=c$.
  With $z=v_{w(0)}$ the new last factor is $c/z^2$. The common factor
  becomes $uz^2$, preserving both $uc$ and the square class of $c$.

Transport by the full vertex group extends this calculation to every
permutation of these types, including subgroups where the relabeling
used in the proof lies outside $H$. Thus the centralizer in $H$ acts
trivially on the set of diagonal orbits over a fixed nonidentity
projection. It can still move individual lifts inside an orbit.

Any full conjugator between two lifts above the same $h$ projects to
its centralizer. By the split factorization, the two lifts must already
be diagonally conjugate. Conversely a diagonal conjugator belongs to
$G$. For distinct projections, two choices carrying $h$ to $k$ differ
by an element of the centralizer after transport, giving the test above.

## Counting and proof map

Fix a representative $h$ of a vertex conjugacy class. Every full class
above it intersects the fiber over $h$ in one diagonal orbit. The
[diagonal counts](DiagonalConjugacy.md) give $g^2$ orbits for either
type. Summing these counts uses conjugacy inside $H$, so two double
transpositions can contribute separately.

- [CentralizerLabels](CentralizerLabels.lean) and
  [CentralizerOrbits](CentralizerOrbits.lean) give the two label
  calculations and `central_shift` after transport.
- [ProjectedConjugacy](ProjectedConjugacy.lean) gives
  `vertex_central_orbit` and `same_fiber_conj` for actual maps.
- [ConjugacyCriterion](ConjugacyCriterion.lean) gives `projected_iff`,
  `move_independent` and the witness `projectedConjugator`.
- [ProjectionFibers](ProjectionFibers.lean) identifies the fiber of the
  map on `ConjClasses` with the label type in `labelToClass_bijective`.
  The general formula is `projected_total`.
- [VertexTransversals](VertexTransversals.lean) checks membership,
  pairwise nonconjugacy and coverage of the table representatives by
  finite kernel computation. [ProjectionCounts](ProjectionCounts.lean)
  gives the group formulas and parity specializations.

## Independent enumeration

[pcc:unverified] The [Rust checker](projected_conjugacy.rs) computes
three orbit partitions by direct conjugation of basis images. It uses
the full maps, the diagonal maps and the pure vertex maps on the
appropriate sets. For every lift it checks all vertex transports into
each target projection for agreement up to diagonal conjugacy, then
compares this criterion with direct full conjugacy for every ordered
pair. It also checks the contribution over each vertex class.

[pcc:unverified] Rust 1.78.0 and 1.100.1 agreed on all 2,922 lifts,
40,440 transports and 999,670 ordered pairs. The 48 vertex classes
contributed 144 full classes, counting overlapping groups separately.
The extension models use $i^2=i+1$ over the binary field and $i^2=-1$
over the field of order three.

```text
Q=2 Klein lifts=3 transports=12 pairs=9 base=3 classes=3
Q=2 matching lifts=5 transports=40 pairs=25 base=3 classes=3
Q=2 full lifts=9 transports=216 pairs=81 base=2 classes=2
Q=3 Klein lifts=24 transports=96 pairs=576 base=3 classes=12
Q=3 matching lifts=40 transports=320 pairs=1600 base=3 classes=12
Q=3 full lifts=72 transports=1728 pairs=5184 base=2 classes=8
Q=4 Klein lifts=27 transports=108 pairs=729 base=3 classes=3
Q=4 matching lifts=33 transports=264 pairs=1089 base=3 classes=3
Q=4 full lifts=45 transports=1080 pairs=2025 base=2 classes=2
Q=5 Klein lifts=96 transports=384 pairs=9216 base=3 classes=12
Q=5 matching lifts=128 transports=1024 pairs=16384 base=3 classes=12
Q=5 full lifts=192 transports=4608 pairs=36864 base=2 classes=8
Q=7 Klein lifts=216 transports=864 pairs=46656 base=3 classes=12
Q=7 matching lifts=264 transports=2112 pairs=69696 base=3 classes=12
Q=7 full lifts=360 transports=8640 pairs=129600 base=2 classes=8
Q=9 Klein lifts=384 transports=1536 pairs=147456 base=3 classes=12
Q=9 matching lifts=448 transports=3584 pairs=200704 base=3 classes=12
Q=9 full lifts=576 transports=13824 pairs=331776 base=2 classes=8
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
sha256sum CentralizerLabels.lean CentralizerOrbits.lean ProjectedConjugacy.lean ConjugacyCriterion.lean ProjectionFibers.lean VertexTransversals.lean ProjectionCounts.lean projected_conjugacy.rs DoubleForms.lean FiberForms.lean DiagonalOrbitCounts.lean
rustc -O --edition 2021 -D warnings projected_conjugacy.rs -o "$build/projected_conjugacy"
"$build/projected_conjugacy"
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
    CentralizerLabels CentralizerOrbits ProjectedConjugacy ConjugacyCriterion ProjectionFibers VertexTransversals ProjectionCounts
do
  lake env lean -R "$study" -o "$build/$module.olean" "$study/$module.lean"
done
lake env leanchecker -v CentralizerLabels CentralizerOrbits ProjectedConjugacy ConjugacyCriterion ProjectionFibers VertexTransversals ProjectionCounts
```

<details>
<summary>Source digests, axiom reports and kernel replay</summary>

```text
605968cd02346d0c3dd1c847a42f1102cb49ed531478f6968b3d06fab04e71ef  CentralizerLabels.lean
c53b1ce5f4d980556d1e8e88ecd5d03ab1fd84392f6de54e5ade110bc7ed56a5  CentralizerOrbits.lean
fe5c0a891882f5e7da56ac2a0c0485ed003278c873f7d2dd309b350bf5746b79  ProjectedConjugacy.lean
59b52ad85520e92319502429a76eff97a890155c28ad3c61af54be9df2da88fe  ConjugacyCriterion.lean
e3962e4faeaef5217d9a47ea8ce9406812514f57378558e7441a113b20479dbf  ProjectionFibers.lean
e800e8b848ec04154a8fda6244610f0ea9f6df960624591b97f6e5f14aff3699  VertexTransversals.lean
18b1c2b4880deaec7d8ec4dc914ad336446ddf1b574d1cf615122d72764672c8  ProjectionCounts.lean
59cc9a80b51a18635f99e05ca29ed4f0121bd8edb231a3f6c46eb4e8f65cad78  projected_conjugacy.rs
a6fb2ad6b8f10c0859732bae1a95c7fdb7cd790b5a700fad03a9653046d050c7  DoubleForms.lean
2bffc85a3219202df1cfc4de656ab63e9a51a2c152fb6777459cb70e0533cba9  FiberForms.lean
df75798100d05beed4f2a26e114b4180bd99d46554c10eafce04e8c3c9f3825c  DiagonalOrbitCounts.lean

'ChebyshevLocal.Effective.single_endpoints' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.central_single' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.double_pair' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.central_double' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.projected_rows' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.central_representative' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.central_transport' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.central_shift' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.vertex_conj_projection' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.vertex_conj_square' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.vertex_conj_diagonal' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.vertex_central_orbit' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.conjugate_projection' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.same_fiber_conj' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.projectedConjugator' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.move_isConj' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.projected_criterion' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.move_independent' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.projected_iff' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.labelToClass_bijective' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.projection_class_count' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.projected_total' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.transversal_count' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.klein_vertex_twos' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.matching_vertex_twos' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.full_vertex_twos' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.klein_projected_count' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.matching_projected_count' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.full_projected_count' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.projected_even' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.projected_char_two' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.projected_binary' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.projected_odd' depends on axioms: [propext, Classical.choice, Quot.sound]
replaying ProjectionCounts
replaying VertexTransversals
replaying ProjectionFibers
replaying ConjugacyCriterion
replaying ProjectedConjugacy
replaying CentralizerOrbits
replaying CentralizerLabels
```

</details>
