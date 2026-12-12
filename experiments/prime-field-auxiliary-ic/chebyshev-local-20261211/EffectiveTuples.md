# Canonical parameters for distinct transformations

For a field $K$ and any subgroup $H$ of the permutations of four
vertices, a tuple $p=(s,u,v)$ acts on six edge coefficients by

$$
A_p(q)_{ij}=u v_i v_j q_{s(i)s(j)}.
$$

Edges are unordered. The common scale $u$ and the four vertex scales
$v_i$ lie in $K^\times$. To give each distinct function a unique
parameter tuple, set $a=v_0$ and use

$$
N(p)=(s,u a^2, i\mapsto v_i/a).
$$

The new scale at vertex zero is one. Two tuples represent the same
function on all six-vectors exactly when their normalizations agree.
This works in every characteristic and requires no choice of roots.

## Derivation

For $c\in K^\times$ write $D_c(p)=(s,u/c^2,i\mapsto cv_i)$.
The factors cancel on every edge. These shifts compose by
multiplication and $N(p)=D_{1/a}(p)$. The mutually inverse maps

$$
p\longmapsto (N(p),v_0),\qquad (z,a)\longmapsto D_a(z)
$$

give coordinates on the full tuple space. For a normalized $z$,
the scale at vertex zero of $D_a(z)$ recovers $a$.

To see why normalization distinguishes functions, fix $p$. Composing
the function of a variable tuple $h$ on the left by $A_p$ permutes
the space of raw tuples by [`postSubgroup`](SubgroupStabilizers.lean).
Write an arbitrary $r$ in this form, so $A_r=A_p\circ A_h$.
If $A_p=A_r$, injectivity of $A_p$ implies that $A_h$ fixes every
vector. The [common kernel](SubgroupKernel.lean) consists of the tuples
with identity permutation, constant vertex scale $c$ and common scale
$c^{-2}$. Composing with one of these shifts $p$ to $D_c(p)$.
Consequently $N(r)=N(p)$. Conversely, equality after normalization
implies equality of the original functions since shifts preserve
the action.

The bijection restricts for every source $q$ and target $r$. Raw
tuples sending $q$ to $r$ correspond to a **distinct map** sending
$q$ to $r$ together with an arbitrary nonzero scalar. This also covers
an empty fiber. Taking $q=r$ gives the same statement for stabilizers.

## Finite fields

Let $Q=|K|$ and $t=Q-1$. There are $|H|t^5$ raw tuples and
$|H|t^4$ distinct maps. Write $F_H(q)$ for the number of distinct
maps fixing $q$. The raw fixing count is $t F_H(q)$. Canceling $t$
in the [raw orbit products](MatchingSizes.md) gives

$$
|\mathcal O_{\mathrm{Klein}}(q)| F_{\mathrm{Klein}}(q)=4t^4,
\qquad
|\mathcal O_{\mathrm{matching}}(q)| F_{\mathrm{matching}}(q)=8t^4.
$$

Thus an orbit of maximum size has only the identity map in its
stabilizer. To test the converse directly, write $n_0,n_1,n_2$ for
the numbers of nonzero coefficients on $(01,23),(02,13),(03,12)$.
Let $d$ count the $n_i$ equal to one. By the
[maximum orbit classification](MatchingExtrema.md), the following
are necessary and sufficient conditions for the identity to be the
only fixing map.

| Action | Condition |
| --- | --- |
| Klein | $d\ge2$ and either $Q=2$ or $n_0+n_1+n_2=4$ |
| Matching | The Klein condition and $n_1\ne n_2$ |

For example, over the field of order nine, a vector supported on
$\{01,02,03,13\}$ has occupancies $(1,2,1)$. In each action exactly
eight tuples fix it, all representing the identity. At the zero vector
every map fixes it.

## Proof map

All declarations below were built and checked. In Lean `TransformMaps`
is the range of the function taking a raw tuple to its action. Equality
therefore means equality of functions. `NormalTuples` is the subtype
with unit vertex-zero scale.

| File | Declarations | Scope |
| --- | --- | --- |
| [NormalizeTuples](NormalizeTuples.lean) | `shift_action`, `normal_action`, `normal_fixed`, `normalize_shift`, `tupleCoordinates` | Action preservation and inverse coordinates over every field and vertex subgroup |
| [NormalizeTuples](NormalizeTuples.lean) | `action_eq_shift`, `action_eq_normal`, `normal_faithful` | Function equality and faithfulness over every field |
| [TransformFibers](TransformFibers.lean) | `normal_to_map_bijective`, `normalMapEquiv`, `transportCoordinates`, `normalTransportEquiv`, `rawMapCoordinates` | Bijections for all maps and for every source and target |
| [TransformFibers](TransformFibers.lean) | `normal_tuple_count`, `distinct_map_count`, `transport_count`, `effective_factor` | Exact finite counts for every subgroup |
| [EffectiveStabilizers](EffectiveStabilizers.lean) | `only_identity_kernel`, `effective_one`, `effective_product` | Kernel test over any field, then finite cardinality and cancellation |
| [EffectiveStabilizers](EffectiveStabilizers.lean) | `klein_effective_product`, `matching_effective_product`, `klein_effective_count`, `matching_effective_count` | Products and exact quotients over finite fields |
| [EffectiveStabilizers](EffectiveStabilizers.lean) | `klein_only_identity`, `matching_only_identity` | Support criteria including the binary field |

## Independent checks

[pcc:unverified] [The Rust check](effective_tuples.rs) groups raw tuples by the images
of the six coordinate basis vectors. These images determine a linear
map. Within each group it checks that normalization preserves these
images, that all normalized parameters agree and that every possible
original vertex-zero scale occurs once. It compares generator
traversal with the targets reached by the distinct maps from each
representative. It counts raw and distinct fixers separately, checks
the products and support tests, and verifies that every target in
an orbit receives exactly as many distinct maps as the representative
has fixing maps. Extension arithmetic uses $i^2=i+1$ over the binary
field and $i^2=-1$ over the ternary field.

[pcc:unverified] Rust 1.78.0 and 1.100.1 agreed. Each run grouped
502,128 raw tuples into 68,952 maps summed over the field and action
cases. It tested 44,347,160 raw tuple applications and 5,902,904
distinct map applications across 643 representatives. No check failed.
`copies` gives the multiplicity of each function, `trivial` counts
representatives with only the identity fixing them, and `targets`
counts vectors checked for that action. These are verification counts
for finite group actions. No cryptographic performance claim follows.

```text
Q=2 klein raw=4 maps=4 copies=1 reps=28 trivial=8 targets=64
Q=2 matching raw=8 maps=8 copies=1 reps=19 trivial=2 targets=64
Q=3 klein raw=128 maps=64 copies=2 reps=37 trivial=3 targets=729
Q=3 matching raw=256 maps=128 copies=2 reps=25 trivial=1 targets=729
Q=4 klein raw=972 maps=324 copies=3 reps=48 trivial=3 targets=4096
Q=4 matching raw=1944 maps=648 copies=3 reps=30 trivial=1 targets=4096
Q=5 klein raw=4096 maps=1024 copies=4 reps=61 trivial=3 targets=15625
Q=5 matching raw=8192 maps=2048 copies=4 reps=38 trivial=1 targets=15625
Q=7 klein raw=31104 maps=5184 copies=6 reps=93 trivial=3 targets=117649
Q=7 matching raw=62208 maps=10368 copies=6 reps=55 trivial=1 targets=117649
Q=9 klein raw=131072 maps=16384 copies=8 reps=133 trivial=3 targets=531441
Q=9 matching raw=262144 maps=32768 copies=8 reps=76 trivial=1 targets=531441
```

## Reproduction

[pcc:unverified] Start at the repository root with `MATHLIB_PROJECT`
set to the [pinned Lake project](README.md#reproduction) using Lean
4.35.0 and Mathlib `56a005855ea17e0b0958f73ec801ae140b0a1679`.
The local run built the three proof modules in a fresh directory
using cached imports. The commands below rebuild the imports too.

```sh
set -eu
study="$PWD/experiments/prime-field-auxiliary-ic/chebyshev-local-20261211"
build=$(mktemp -d)
cd "$study"
sha256sum NormalizeTuples.lean TransformFibers.lean EffectiveStabilizers.lean effective_tuples.rs SizeProjections.lean SubgroupKernel.lean SubgroupStabilizers.lean MatchingSharp.lean
rustc -O --edition 2021 -D warnings effective_tuples.rs -o "$build/effective_tuples"
"$build/effective_tuples"
cd "$MATHLIB_PROJECT"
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
    NormalizeTuples TransformFibers EffectiveStabilizers
do
  lake env lean -R "$study" -o "$build/$module.olean" "$study/$module.lean"
done
lake env leanchecker -v NormalizeTuples TransformFibers EffectiveStabilizers
```

<details>
<summary>Source hashes, axiom reports and kernel replay</summary>

```text
0b9c115d8d1eeaaedfe26b5b27cd87ca8433340449d68dede5b6122d6ab90862  NormalizeTuples.lean
a438f7acd221248d5f09d8e4b9d2ab9bb44c4c34f1b66a562e0fe3668f18e0d2  TransformFibers.lean
b3f181a2d13bc39c0266eadd5efe829f111c610a4817fbb98bfa46882cba1cfe  EffectiveStabilizers.lean
263bf506d07d5a6005bf8245d6f3e1648081eb055c91246ce7db5ec0976f30e1  effective_tuples.rs
563d78f82982ba9f8193ccc8ba0b042bbc67e2e05a573084e9e10bdff82a195c  SizeProjections.lean
d6677536d124011db152807da718b1f9fb661d16f7d368c8c7d205e06710b9da  SubgroupKernel.lean
986a981893ef0de6ae222a9eb2de0a1a81a726f31d4d6f23a72d478a1b9c5497  SubgroupStabilizers.lean
3d6a14bf534fba49cb226dd4747f3081b0df76afe9093504a752473a139c6a99  MatchingSharp.lean

'ChebyshevLocal.post_scalar' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.shift_action' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.shift_one' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.shift_mul' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.normal_action' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.normal_fixed' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.normalize_shift' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.action_eq_shift' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.action_eq_normal' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.normal_faithful' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.normal_to_map_bijective' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.normal_tuple_count' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.distinct_map_count' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.transport_count' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.effective_factor' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.only_identity_kernel' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.effective_one' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.effective_product' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.klein_effective_product' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.matching_effective_product' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.klein_only_identity' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.matching_only_identity' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.klein_effective_count' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.matching_effective_count' depends on axioms: [propext, Classical.choice, Quot.sound]
replaying EffectiveStabilizers
replaying TransformFibers
replaying NormalizeTuples
```

</details>
