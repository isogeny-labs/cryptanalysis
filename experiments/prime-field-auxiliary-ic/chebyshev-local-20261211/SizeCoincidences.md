# Equal orbit sizes across support weights

How much of the support weight can one recover from an orbit size?
For each action the table gives the number of distinct sizes after
forgetting the weight. The same column also counts distinct numbers of
fixing tuples. Both interpretations hold for vectors and quotient classes.

| Field order $Q$ | Klein | Matching |
| ---: | ---: | ---: |
| 2 | 3 | 4 |
| 3 | 6 | 7 |
| 5 | 8 | 10 |
| 9 | 10 | 13 |
| All other finite fields | 10 | 14 |

Here the Klein action preserves all three pairs of opposite edges,
while the matching action preserves the first pair. Both include the
diagonal scales. Write $t=Q-1$. In Lean, `sizeTable (kleinSpectrum t)`
and `sizeTable (matchingSpectrum t)` return lists of sizes with their
possible support weights. Use `weightsAt (matchingSpectrum t) s` to
query one size. An absent size returns an empty list.

## Criterion and proof

Each row of the [occupied triple tables](MatchingSpectrum.md) gives
a weight $n$ and a size $a t^e$. Compare two rows $(n,a,e)$ and
$(m,b,d)$. Their sizes agree exactly when

$$
a t^{\max(e-d,0)}=b t^{\max(d-e,0)}.
$$

Indeed, cancel the positive common power $t^{\min(e,d)}$. Their
fixing counts agree under exactly the same condition. For a given
action the product of size and fixing count is constant and positive,
so either factor determines the other by cancellation.

Two different weights may carry the same coefficient and exponent.
There are no such Klein rows. In the matching table the following
pairs exhaust these coincidences.

* Weights four and five share $4t^4$ at every order.
* Weights five and six share $2t^4$ whenever the doubled full-support
  entry is present, namely $Q>2$. At $Q=2$ the doubled weight-six entry is absent
  and the weight-five entry remains.

[pcc:unverified] Removing repeated coefficient and exponent pairs
leaves 10 Klein pairs and 14 matching pairs even in the binary case.
For $t>8$ each coefficient lies strictly between zero and $t$, so if
$e<d$ then $a t^e<t^{e+1}\le t^d\le b t^d$. Equal exponents require
equal coefficients. This gives an injective evaluation on both sets
for every larger $t$. For $1\le t\le8$ Lean computes the finite image
sizes by kernel reduction. An extra coincidence is equivalent to a
strict drop in image cardinality. This leaves exactly the exceptional
orders in the first four rows of the table for matching and only the
first three for Klein.

## Lookup examples and exceptional groups

[pcc:unverified] The following lists every size shared by multiple
weights at the exceptional orders. Each entry has the form
`size → weights`. Singleton groups are omitted. The weight labels
refer to the number of nonzero coefficients of the six-vector.

| $Q$ | Klein | Matching |
| ---: | --- | --- |
| 2 | 1 → 0,2,4,6 · 2 → 1,3,5 · 4 → 2,3,4 | 1 → 0,2,4,6 · 2 → 1,2,4,5 · 4 → 1,2,3,4,5 · 8 → 2,4 |
| 3 | 4 → 1,2 · 16 → 2,3,6 · 32 → 3,5 | 4 → 1,2 · 8 → 1,2,4 · 16 → 2,4,6 · 32 → 2,3,5,6 · 64 → 4,5 |
| 5 | 64 → 2,4 · 256 → 3,6 | 16 → 1,2 · 64 → 2,4 · 128 → 2,4 · 256 → 3,6 · 512 → 5,6 · 1024 → 4,5 |
| 9 | None | 512 → 2,4 · 8192 → 5,6 · 16384 → 4,5 |

For example, at order nine the extra matching coincidence is
$8t^2=t^3$ at $t=8$. It joins a weight-two row with a weight-four
row. This equality is independent of the two repeated pairs above.

## Proof map

Arithmetic results apply to all natural $t>0$. The actual spectra
use finite fields of any characteristic. The projection law takes
a count function $G(n,s,f)$ and identifies the weights at size $s$
with those admitting a positive count for some $f$. It also counts
the subtypes of sizes and fixing counts for which a positive entry
exists. Applying this law separately to vector and class cardinalities
connects the formulas to both notions of occupancy.

| Module | Checked declarations | Scope |
| --- | --- | --- |
| [SizeCoincidences](SizeCoincidences.lean) | `power_criterion`, `exponent_separation`, `large_power_injective` | Cancellation and distinctness beyond the coefficient bound |
| [SizeCoincidences](SizeCoincidences.lean) | `klein_persistent`, `matching_persistent`, `extra_iff_drop` | Repeated pairs and exact test for additional collisions |
| [SizeCounts](SizeCounts.lean) | `projected_sizes`, `klein_sizes_count`, `matching_sizes_count`, `klein_exceptional`, `matching_exceptional` | Projected size sets, counts and exceptional orders |
| [SizeFixers](SizeFixers.lean) | `size_iff_fix`, `fixing_criterion`, `fixers_count` | Equal fixing counts and the bijection for a positive constant product |
| [SizeFixers](SizeFixers.lean) | `klein_mass_table`, `matching_mass_table`, `klein_fixers_count`, `matching_fixers_count` | Constant products from actual representatives and both fixing counts |
| [SizeProjections](SizeProjections.lean) | `weights_at`, `size_table_mem`, `project_counts` | Lookup correctness and projection of occupied triples |
| [SizeProjections](SizeProjections.lean) | `klein_vector_projections`, `klein_class_projections`, `matching_vector_projections`, `matching_class_projections` | All four applications to actual vector and class counts |

## Independent checks

[The grouped lookup driver](CheckSizeTable.lean) checks the predicted
number of sizes, rejects repeated weights or fixing counts and expands
each group into triples. The [arithmetic driver](CheckDistributions.lean)
enumerates occupied bins from support sums. The [Rust traversal](matching_distributions.rs)
forms orbits by generators and counts fixing tuples by enumerating
permutations and scales on each representative. The extension fields
use $i^2=i+1$ over the binary field and $i^2=-1$ over the ternary field.

[pcc:unverified] Both Rust 1.78.0 and 1.100.1 runs matched the two
Lean paths on all 155 triples. Each Rust run covered 669,604 vectors
per action and 44,347,160 tuple applications on 643 representatives.
No differences occurred. Columns are field order, action, distinct
sizes and distinct fixing counts. The digest covers the expanded
triples sorted in the C locale. No cryptographic performance conclusion
follows from these finite group counts.

```text
2 klein 3 3
2 matching 4 4
3 klein 6 6
3 matching 7 7
4 klein 10 10
4 matching 14 14
5 klein 8 8
5 matching 10 10
7 klein 10 10
7 matching 14 14
9 klein 10 10
9 matching 13 13
e60f91b11750742572da6b0b8d314736a29060617eb73484c5ed1bb5f68fabc2  planned
```

## Reproduction

[pcc:unverified] At the repository root, set `MATHLIB_PROJECT` to
the [pinned Lake project](README.md#reproduction) with Lean 4.35.0
and Mathlib `56a005855ea17e0b0958f73ec801ae140b0a1679`. The local
run built all four proof modules in a fresh directory using cached
imports. The commands below rebuild the imports too.

```sh
set -eu
study="$PWD/experiments/prime-field-auxiliary-ic/chebyshev-local-20261211"
build=$(mktemp -d)
cd "$study"
sha256sum SizeCoincidences.lean SizeCounts.lean SizeFixers.lean SizeProjections.lean CheckSizeTable.lean SpectrumCodes.lean SpectrumCounts.lean SpectrumOccupancy.lean CheckDistributions.lean matching_distributions.rs
rustc -O --edition 2021 -D warnings matching_distributions.rs -o "$build/matching_distributions"
"$build/matching_distributions" > "$build/rust.out"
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
    SizeCoincidences SizeCounts SizeFixers SizeProjections
do
  lake env lean -R "$study" -o "$build/$module.olean" "$study/$module.lean"
done
lake env leanchecker -v SizeCoincidences SizeCounts SizeFixers SizeProjections
lake env lean --run "$study/CheckDistributions.lean" > "$build/lean.out"
lake env lean --run "$study/CheckSizeTable.lean" > "$build/table.out"
export LC_ALL=C
sort "$build/table.out" > "$build/planned"
for file in lean rust
do
  grep '^bin ' "$build/$file.out" | cut -d' ' -f1-6 | sort > "$build/$file.triples"
  diff -u "$build/$file.triples" "$build/planned"
done
wc -l "$build/planned"
sha256sum "$build/planned"
```

<details>
<summary>Source hashes, axiom reports and kernel replay</summary>

```text
ab50701ca00ca46a042f9efe1e0919ed0e6abe36ee454791fbabbb42b03c6064  SizeCoincidences.lean
23d7ea04b7ec21fae23c54ccbd7d31d4bae25c17cf497159446c9fe0cafc40b1  SizeCounts.lean
f2f7745b62bfc91029042f4d8af708db13e5d20396b851202bb1df242f9e069e  SizeFixers.lean
563d78f82982ba9f8193ccc8ba0b042bbc67e2e05a573084e9e10bdff82a195c  SizeProjections.lean
f39ec44b41465f608f6ecd67a06ccdf53065ea04a2e113e12c074583e684c5c8  CheckSizeTable.lean
2b4c5a26d4d476aa00bf4361764c48874466d72ee53ec401238cf82467b63961  SpectrumCodes.lean
803f5d62d9cdb1af9cb1da74dc27c373ea4f41174255e4c32323e679f39c681c  SpectrumCounts.lean
2650ae21d1e8b7ff32c83cc4956a79e6852bcaeae555465998589986c34beaa0  SpectrumOccupancy.lean
96d40e6160574c56884344f93c07b6b7f6ec14beb00e5fe52b6d2389ad523a56  CheckDistributions.lean
28af7c59e495434a82555fb3a222c331954a013c502fa1a0d669e23bc0b3f3f6  matching_distributions.rs

'ChebyshevLocal.power_criterion' depends on axioms: [propext, Quot.sound]
'ChebyshevLocal.exponent_separation' depends on axioms: [propext, Quot.sound]
'ChebyshevLocal.large_power_injective' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.klein_persistent' does not depend on any axioms
'ChebyshevLocal.matching_persistent' does not depend on any axioms
'ChebyshevLocal.extra_iff_drop' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.projected_sizes' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.klein_sizes_count' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.matching_sizes_count' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.klein_exceptional' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.matching_exceptional' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.size_iff_fix' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.fixing_criterion' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.fixers_count' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.klein_mass_table' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.matching_mass_table' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.klein_fixers_count' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.matching_fixers_count' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.weights_at' depends on axioms: [propext, Quot.sound]
'ChebyshevLocal.size_table_mem' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.project_counts' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.klein_vector_projections' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.klein_class_projections' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.matching_vector_projections' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.matching_class_projections' depends on axioms: [propext, Classical.choice, Quot.sound]
replaying SizeProjections
replaying SizeFixers
replaying SizeCounts
replaying SizeCoincidences
```

</details>
