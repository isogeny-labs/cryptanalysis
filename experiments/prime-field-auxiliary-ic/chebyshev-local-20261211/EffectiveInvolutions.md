# Involutions of the effective six-vector groups

For a finite field of order $Q$, put $t=Q-1$ and $g=\gcd(2,t)$.
The number of elements of order exactly two is

$$
g^4 + k t g^2 + 3 t^2 g - 1,
$$

where $k$ is the number of transpositions in the vertex subgroup.
This formula covers the following three groups, each containing all
three double transpositions. For a general vertex subgroup, use the
fiber table below with its own multiplicities.

| Vertex subgroup | $k$ | Odd characteristic | Characteristic two | $Q=2$ |
| --- | ---: | ---: | ---: | ---: |
| Klein | 0 | $15+6t^2$ | $3t^2$ | 3 |
| Preserving the first matching | 2 | $15+8t+6t^2$ | $2t+3t^2$ | 5 |
| Full | 6 | $15+24t+6t^2$ | $6t+3t^2$ | 9 |

## Why the count depends only on cycle type

Use the [split coordinates](EffectiveGroup.md) over any field $K$.
Write a map as $(d,h)$ with $d=(u,a,b,c)$ in $(K^\times)^4$
and $h$ in the vertex subgroup $H$. The common scale is $u$ and
the vertex scales are $v=(1,a,b,c)$. The projection $h$ is the
inverse of the permutation used to read the input labels.

For $z=v_{h^{-1}(0)}$, the normalized action $\alpha_h$ replaces $u$
by $uz^2$ and $v_i$ by $v_{h^{-1}(i)}/z$. The group law gives

$$
(d,h)^2=1 \quad\Longleftrightarrow\quad h^2=1
\quad\text{and}\quad d\,\alpha_h(d)=1.
$$

If $h'=w^{-1}hw$, the relabeling $d\mapsto\alpha_{w^{-1}}(d)$
identifies the two solution sets since it respects multiplication
and intertwines the two actions. This calculation takes place in
the full permutation group. The change of labels $w$ can lie
outside $H$, so even when a cycle type splits into several
conjugacy classes in $H$, its fiber count stays the same.

| Vertex representative | Necessary and sufficient conditions | Lifts squaring to one |
| --- | --- | ---: |
| Identity | $u^2=a^2=b^2=c^2=1$ | $g^4$ |
| $(12)$ | $u^2=c^2=1$, $b=a^{-1}$ | $tg^2$ |
| $(03)(12)$ | $c=ab$, $(uc)^2=1$ | $t^2g$ |
| Three-cycle or four-cycle | Impossible by projection | $0$ |

For $(12)$ the action exchanges $a$ and $b$. For $(03)(12)$
the transported tuple is $(uc^2,b/c,a/c,1/c)$. Multiplication
by the original tuple reduces the two middle conditions to $ab=c$
and cancels the last coordinate. Thus $a,b$ are arbitrary units and
$u=\epsilon/(ab)$ for a unique sign $\epsilon$ with $\epsilon^2=1$.
The [sign count](EffectiveCenter.md) gives $g$ choices over a finite
field. It includes just one choice in characteristic two.

Sum the rows over the actual projections and remove the unique
identity map. In particular, the identity *projection* can contribute
nonidentity maps. Over the binary field each admissible projection
has a single lift.

## Lean results

- [SquareFibers](SquareFibers.lean) gives `square_iff`, the equivalence
  `squareEquiv` for each projection, and transport by arbitrary vertex
  relabelings in `squareTransport` and `square_row`.
- [SquareParameters](SquareParameters.lean) gives both directions of
  the conditions and explicit bijections `identityLifts`, `singleLifts`
  and `doubleLifts`.
- [SquareCounts](SquareCounts.lean) gives `square_fiber_count`,
  `square_total` and `involution_total` for arbitrary $H$.
- [InvolutionCounts](InvolutionCounts.lean) counts the permutation
  types in each subgroup and specializes to `klein_involutions`,
  `matching_involutions` and `full_involutions`. See also
  `characteristic_two_count` and `binary_involutions`.

## Independent finite checks

[pcc:unverified] The [Rust checker](effective_involutions.rs) enumerates
the normalized maps and records the six basis images of each. It checks
uniqueness within each group, composes each map with itself, and compares
the resulting identity tests to the representative conditions, per-permutation
counts and exact-order totals. The field models for orders four and nine
use $i^2=i+1$ and $i^2=-1$, respectively. There were 206,856 map checks
across 216 fibers, counting overlapping groups separately. Rust 1.78.0
and 1.100.1 produced identical output.

```text
Q=2 Klein maps=4 square_one=4 order_two=3
Q=2 matching maps=8 square_one=6 order_two=5
Q=2 full maps=24 square_one=10 order_two=9
Q=3 Klein maps=64 square_one=40 order_two=39
Q=3 matching maps=128 square_one=56 order_two=55
Q=3 full maps=384 square_one=88 order_two=87
Q=4 Klein maps=324 square_one=28 order_two=27
Q=4 matching maps=648 square_one=34 order_two=33
Q=4 full maps=1944 square_one=46 order_two=45
Q=5 Klein maps=1024 square_one=112 order_two=111
Q=5 matching maps=2048 square_one=144 order_two=143
Q=5 full maps=6144 square_one=208 order_two=207
Q=7 Klein maps=5184 square_one=232 order_two=231
Q=7 matching maps=10368 square_one=280 order_two=279
Q=7 full maps=31104 square_one=376 order_two=375
Q=9 Klein maps=16384 square_one=400 order_two=399
Q=9 matching maps=32768 square_one=464 order_two=463
Q=9 full maps=98304 square_one=592 order_two=591
```

## Reproduction

[pcc:unverified] Use the [pinned Lake project](README.md#reproduction)
with Lean 4.35.0 and Mathlib `56a005855ea17e0b0958f73ec801ae140b0a1679`.
Set `MATHLIB_PROJECT` to its absolute path. From the repository root,
the following commands build the entire local import chain in a temporary
directory. The recorded run rebuilt the four new modules in a fresh
directory with cached dependencies and replayed them with `leanchecker`.

```sh
set -eu
study="$PWD/experiments/prime-field-auxiliary-ic/chebyshev-local-20261211"
build=$(mktemp -d)
cd "$study"
sha256sum SquareFibers.lean SquareParameters.lean SquareCounts.lean InvolutionCounts.lean effective_involutions.rs CenterOrders.lean EffectiveSplit.lean EffectiveConjugation.lean
rustc -O --edition 2021 -D warnings effective_involutions.rs -o "$build/effective_involutions"
"$build/effective_involutions"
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
    SquareFibers SquareParameters SquareCounts InvolutionCounts
do
  lake env lean -R "$study" -o "$build/$module.olean" "$study/$module.lean"
done
lake env leanchecker -v SquareFibers SquareParameters SquareCounts InvolutionCounts
```

<details>
<summary>Source digests, theorem axiom reports and kernel replay</summary>

```text
821226186b2c6a606617a436a5de7ed9cd0e41629d93684998f26859c522e7b8  SquareFibers.lean
90b12637547ec8aae0640f5e448ff35e6fee4b3f0ec7592bcec2b7b5f7926071  SquareParameters.lean
19c581ab403381a4f9b1ce925565538494b34552c78321675c7748810eb7adca  SquareCounts.lean
26902f224e5a421ee2d01f54b42c33cb67688d6314af39c5a82c65c76511270d  InvolutionCounts.lean
4ea5a822609ea01e113c2d2bac81282e66e27d6e3c63c11f24e5dacf93640120  effective_involutions.rs
7b400fd19bc49372d966e683cb2e963cca8e80783b0e22c5f489c4290adc8474  CenterOrders.lean
3f0f9a33296893d7e21b04fca444404bd1cb8fa494efecbc815d5409d7528f67  EffectiveSplit.lean
38025adb42a300dbcc0edac2de3abd49efb4e96dd1d4077b93b95f9d4bb7a6f1  EffectiveConjugation.lean

'ChebyshevLocal.Effective.relabel_mul' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.relabel_one' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.square_iff' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.square_conjugate' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.squareEquiv' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.squareTransport' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.square_row' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.identityLifts' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.singleLifts' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.doubleLifts' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.square_identity' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.square_single' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.square_double' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.no_square_params' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.parameter_counts' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.square_fiber_count' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.square_total' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.order_two_iff' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.involution_total' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.characteristic_two_count' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.vertex_multiplicity' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.klein_multiplicity' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.matching_multiplicity_row' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.full_multiplicity' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.klein_involutions' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.matching_involutions' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.full_involutions' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.binary_involutions' depends on axioms: [propext, Classical.choice, Quot.sound]
replaying InvolutionCounts
replaying SquareCounts
replaying SquareParameters
replaying SquareFibers
```

</details>
