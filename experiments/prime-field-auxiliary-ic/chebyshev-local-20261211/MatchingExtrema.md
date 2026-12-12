# Largest Klein and matching orbits

Let $K$ have order $Q$ and let $t=Q-1$. Write a six-vector in edge
order $01,02,03,12,13,23$. The opposite pairs, in order, are
$(01,23),(02,13),(03,12)$. Let $n_i$ be the number of nonzero
coefficients in pair $i$ and let $d$ count pairs with $n_i=1$.

The Klein subgroup preserves all three pairs. The matching subgroup
preserves the first pair and may exchange the other two. Both actions
also allow arbitrary nonzero diagonal scales $q_{ij}\mapsto u v_i v_j q_{ij}$.

| Action | Largest orbit | Minimum fixing tuples | Exact support condition for either extremum |
| --- | ---: | ---: | --- |
| Klein | $4t^4$ | $t$ | $d\ge 2$ and either $Q=2$ or $n_0+n_1+n_2=4$ |
| Matching | $8t^4$ | $t$ | The Klein condition and $n_1\ne n_2$ |

For example, the support $\{01,02,03,13\}$ gives occupancies $(1,2,1)$.
Every assignment of nonzero values on these four edges attains both
maxima, over every finite field.

| Field | Klein vectors at maximum | Klein orbits | Matching vectors at maximum | Matching orbits |
| --- | ---: | ---: | ---: | ---: |
| $Q=2$ | $32$ | $8$ | $16$ | $2$ |
| $Q>2$ | $12t^4$ | $3$ | $8t^4$ | $1$ |

## Why the minimum is the common kernel

Suppose a permutation and scales fix every vector. Testing the six
coordinate vectors forces each edge to stay in place and all six
edge weights to be one. A vertex is determined by its incident edges,
so the permutation is the identity. Comparing $u v_i v_j=1$ for edges
sharing an endpoint shows that all vertex scales equal a single $v$.
Then $u=(v^2)^{-1}$. Every such choice fixes all vectors. The
[full kernel proof](TupleKernel.lean) therefore restricts to every
vertex subgroup, as the identity belongs to each one.

The kernel has exactly $t$ tuples and is contained in every stabilizer.
As these are finite sets, equality of sizes is equivalent to equality
of the sets. For a vertex subgroup of order $b$, the
[orbit–stabilizer product](MatchingSizes.md) is $bt^5$. The orbit
is therefore at most $bt^4$ and has that size exactly when its
stabilizer is the kernel. This counts distinct tuples even if they
act in the same way.

## Why support suffices

Write $S$ for the support and $c$ for the number of complete pairs.
The Klein orbit size is $2^{\min(d,2)}t^e$ with
$e=|S|-\max(c-1,0)\le 4$. If $c=0$ there are at most three edges.
Otherwise $e=c+d+1\le 4$. Hence the factor from permutations must be
four to reach the bound. For $d\ge 2$ there is at most one complete
pair, so $e=|S|$. When $t>1$ equality requires four edges. When
$t=1$ every power of $t$ is one.

A matching orbit reaches its bound precisely when the Klein orbit
reaches its own bound and the [reflection](MatchingCriterion.md)
doubles its size. If $d\ge 2$ and $n_1=n_2$, these two occupancies
must both be one. Their opposite products are then both zero and
reflection preserves the Klein orbit. Unequal occupancies always
force doubling. This removes coefficient dependence at the maximum.

For $Q>2$ the occupancies must be a permutation of $(2,1,1)$.
There are three choices of the complete pair and four choices of
the occupied edges in the other pairs. The matching condition leaves
two choices of complete pair. Each support has $t^4$ fillings.
For $Q=2$ there are also the permutations of $(0,1,1)$ and the
pattern $(1,1,1)$. The first adds twelve Klein supports, eight of
which meet the matching condition. The second adds eight Klein
supports and no matching supports. Each binary support has one
filling. Dividing each vector count by the corresponding orbit size
gives the class counts above.

## Proof map

All listed results were checked in Lean. The field may have any
characteristic. All counts and size bounds assume a finite field.

| File | Declarations | Result |
| --- | --- | --- |
| [SubgroupKernel](SubgroupKernel.lean) | `subgroup_kernel_iff`, `subgroupKernelEquiv`, `subgroup_kernel_count` | Scalar description and parameterization for every vertex subgroup over any field, then finite cardinality |
| [SubgroupKernel](SubgroupKernel.lean) | `subgroup_fixers_bound`, `subgroup_sharp`, `klein_sharp`, `matching_sharp` | Lower bound for stabilizers, positive orbit size product and its two specializations |
| [SubgroupKernel](SubgroupKernel.lean) | `klein_extreme_kernel`, `matching_extreme_kernel` | Equality exactly at the kernel |
| [MatchingSharp](MatchingSharp.lean) | `peak_mask_facts`, `klein_peak_iff`, `peak_intact` | Support facts, arithmetic for $Q>1$ and reflection on supports with $d\ge 2$ |
| [MatchingSharp](MatchingSharp.lean) | `klein_peak`, `matching_peak_factor`, `matching_peak`, `matching_peak_attained` | Both support criteria and a simultaneous witness |
| [MatchingExtrema](MatchingExtrema.lean) | `peak_mask_counts`, `peak_support_vectors` | Exhaustive support counts and the number of fillings |
| [MatchingExtrema](MatchingExtrema.lean) | `largest_klein_vectors`, `largest_matching_vectors`, `largest_klein_classes`, `largest_matching_classes` | Vector and orbit totals by constant fiber size |

## Checks and reproduction

[pcc:unverified] The [Rust program](matching_extrema.rs) traverses the
two actions separately by generators and checks every vector's support
against the observed maxima. It enumerates the permitted permutations
and all scale tuples for each orbit representative. Testing the six
basis vectors determines kernel membership independently of the
scalar formula. The checks also compare the actual fixing tuples with
the kernel for every representative. The extensions use $i^2=i+1$
over the binary field and $i^2=-1$ over the ternary field.

[pcc:unverified] Rust 1.78.0 and 1.100.1 returned identical results.
Each run covered 669,604 vectors per action, 643 representatives in
total and 44,347,160 tuple applications to representatives. There were
no mismatches. The work counts describe these finite checks only.
No cryptographic performance inference follows.

```text
Q=2 klein max=4 orbits=8 vectors=32 kernel=1 reps=28 tuples=112
Q=2 matching max=8 orbits=2 vectors=16 kernel=1 reps=19 tuples=152
Q=3 klein max=64 orbits=3 vectors=192 kernel=2 reps=37 tuples=4736
Q=3 matching max=128 orbits=1 vectors=128 kernel=2 reps=25 tuples=6400
Q=4 klein max=324 orbits=3 vectors=972 kernel=3 reps=48 tuples=46656
Q=4 matching max=648 orbits=1 vectors=648 kernel=3 reps=30 tuples=58320
Q=5 klein max=1024 orbits=3 vectors=3072 kernel=4 reps=61 tuples=249856
Q=5 matching max=2048 orbits=1 vectors=2048 kernel=4 reps=38 tuples=311296
Q=7 klein max=5184 orbits=3 vectors=15552 kernel=6 reps=93 tuples=2892672
Q=7 matching max=10368 orbits=1 vectors=10368 kernel=6 reps=55 tuples=3421440
Q=9 klein max=16384 orbits=3 vectors=49152 kernel=8 reps=133 tuples=17432576
Q=9 matching max=32768 orbits=1 vectors=32768 kernel=8 reps=76 tuples=19922944
```

[pcc:unverified] Run from the repository root with `MATHLIB_PROJECT`
pointing to the [pinned Lake project](README.md#reproduction), Lean
4.35.0 and Mathlib `56a005855ea17e0b0958f73ec801ae140b0a1679`.
The local run rebuilt the three new modules in a fresh directory
with cached imports. The recipe below also rebuilds all imports.

```sh
set -eu
study="$PWD/experiments/prime-field-auxiliary-ic/chebyshev-local-20261211"
build=$(mktemp -d)
cd "$study"
sha256sum SubgroupKernel.lean MatchingSharp.lean MatchingExtrema.lean matching_extrema.rs SubgroupStabilizers.lean MatchingSizes.lean TupleKernel.lean OrbitSizes.lean
rustc -O --edition 2021 -D warnings matching_extrema.rs -o "$build/matching_extrema"
"$build/matching_extrema"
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
    SubgroupKernel MatchingSharp MatchingExtrema
do
  lake env lean -R "$study" -o "$build/$module.olean" "$study/$module.lean"
done
lake env leanchecker -v SubgroupKernel MatchingSharp MatchingExtrema
```

<details>
<summary>Source hashes, axiom reports and kernel replay</summary>

```text
d6677536d124011db152807da718b1f9fb661d16f7d368c8c7d205e06710b9da  SubgroupKernel.lean
3d6a14bf534fba49cb226dd4747f3081b0df76afe9093504a752473a139c6a99  MatchingSharp.lean
f78fb4cc13842e549e036eb223954faccc0ebfa97c006ed3c5b2d7001cfe6920  MatchingExtrema.lean
abc2045bff92c86d1da27b7189fe142d6082b2f1964772c1c166d2ddea5c2d96  matching_extrema.rs
986a981893ef0de6ae222a9eb2de0a1a81a726f31d4d6f23a72d478a1b9c5497  SubgroupStabilizers.lean
05b7cac7ea5754bab7963e9a4200a8fe9ce228763d8ccb9a879166811667e235  MatchingSizes.lean
6a2c58d4aa5d410bcd18e5138dfdbb54089ea7e8b5f046d0ad50e295b15e8a4b  TupleKernel.lean
a5f46691565c77ba904350b5b711dfac3cfea2a0157784b29417eb46827b606f  OrbitSizes.lean

'ChebyshevLocal.subgroup_kernel_iff' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.subgroup_kernel_count' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.subgroup_fixers_bound' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.subgroup_sharp' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.klein_sharp' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.matching_sharp' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.klein_extreme_kernel' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.matching_extreme_kernel' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.peak_mask_facts' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.klein_peak_iff' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.peak_intact' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.klein_peak' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.matching_peak_factor' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.matching_peak' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.matching_peak_attained' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.mask_card_filter' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.peak_mask_counts' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.peak_support_vectors' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.largest_klein_vectors' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.largest_matching_vectors' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.largest_klein_classes' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.largest_matching_classes' depends on axioms: [propext, Classical.choice, Quot.sound]
replaying MatchingExtrema
replaying MatchingSharp
replaying SubgroupKernel
```

</details>
