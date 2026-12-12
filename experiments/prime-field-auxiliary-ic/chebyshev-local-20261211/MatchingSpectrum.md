# Which weight, orbit size and fixing count triples occur?

Let $Q$ be the order of a finite field and $t=Q-1$. The table gives
all orbit sizes $s$ for a six-vector of support weight $n$. For each
entry the fixing count is forced by the [orbit–stabilizer products](MatchingSizes.md).
It is $f=4t^5/s$ for the Klein group and $f=8t^5/s$ for the group
preserving the first matching. Thus each entry specifies one triple
$(n,s,f)$.

| Weight $n$ | Klein sizes | Matching sizes |
| ---: | --- | --- |
| 0 | $1$ | $1$ |
| 1 | $2t$ | $2t,4t$ |
| 2 | $t^2,4t^2$ | $t^2,2t^2,4t^2,8t^2$ |
| 3 | $2t^3,4t^3$ | $4t^3$ |
| 4 | $t^3,4t^4$ | $t^3,2t^3,4t^4,8t^4$ |
| 5 | $2t^4$ | $2t^4,4t^4$ |
| 6 | $t^4$ | $t^4$ and, only for $Q>2$, $2t^4$ |

[pcc:unverified] This gives **10 Klein triples** and **15 matching
triples when $Q=2$, otherwise 16**. For example, the field of order
four has characteristic two and has the full matching table. The
executable Lean functions `kleinSpectrum t` and `matchingSpectrum t`
list the triples directly. For the number of vectors or classes at
a particular triple, use the [joint distributions](MatchingDistributions.md).

## Derivation

Label the opposite pairs $(01,23),(02,13),(03,12)$ in this order.
On a support $S$ let $c$ count complete pairs and $d$ count pairs
with one occupied edge. Write $e=|S|-\max(c-1,0)$.
There are $t^{|S|}$ vectors with this support and their Klein size is
$r=2^{\min(d,2)}t^e$. A matching orbit has size $r$ or $2r$.
The first size occurs on $S$ precisely when the last two pairs have
equal occupancy. Call such a support balanced.

By the [reflection count](MatchingCriterion.md), the number of vectors
on a balanced support with matching size $r$ is $t^e L_c$, where

$$
L_0=L_1=1,\qquad L_2=\gcd(2,t),\qquad L_3=t.
$$

Each of these factors is positive. For an unbalanced support all
vectors give size $2r$. For a balanced support this size occurs exactly
when $L_c<t^{\max(c-1,0)}$, by canceling the positive $t^e$.
This gives the following cases.

* With at most one complete pair, a balanced support never doubles.
* With two complete pairs the condition is $\gcd(2,t)<t$, equivalent
  to $t>2$. Losing this contribution at $t=1,2$ removes no triple.
  A balanced support of this kind has occupancies $(0,2,2)$ or
  $(1,2,2)$. Exchanging the first two occupancies gives an unbalanced
  support with the same weight and Klein size, so doubling still occurs.
* With three complete pairs there is only one support and the test is
  $t<t^2$. Its doubled entry is therefore absent precisely at $Q=2$.

To combine the supports, record each candidate as $(n,a,e)$ with
size $a t^e$. The Lean kernel checks the union of these rows on all
supports for both values of each doubling flag. This also combines
contributions at weight three. The occupancy patterns rearranging
$(2,1,0)$ always double, while $(1,1,1)$ stays intact. Both yield
the same matching size $4t^3$.

No two rows in either list give the same triple. Within a fixed
weight, different coefficients of the same power give different
sizes since $t>0$. The only comparison involving different powers
at one weight is at weight four, where $2t^3<4t^4$. Equal numerical
sizes at different weights retain different first coordinates.

Every summand in the vector count is nonnegative. A positive sum
therefore has a contributing support and conversely. The support
union gives exactly the rows above. The class count has the same
positivity by the vector-to-class product for positive sizes and by
emptiness at size zero. This accounts for all natural queries,
including impossible weights and fixing counts.

## Proof map

The arithmetic occupancy and distinctness theorems hold for every
integer $Q>1$. Their vector and quotient interpretations use any finite
field, with no restriction on the characteristic.

| Module | Checked declarations | Scope |
| --- | --- | --- |
| [SpectrumCodes](SpectrumCodes.lean) | `klein_codes`, `matching_codes`, `complete_bounds` | Support unions and bounds for all masks |
| [SpectrumMass](SpectrumMass.lean) | `label_gap`, `intact_mass_pos`, `double_mass_pos`, `klein_term_pos`, `matching_term_pos` | Exact positivity of each contribution for $t>0$ |
| [SpectrumOccupancy](SpectrumOccupancy.lean) | `klein_occupied`, `matching_occupied` | Table membership iff positive arithmetic vector count |
| [SpectrumOccupancy](SpectrumOccupancy.lean) | `klein_vector_occupied`, `matching_vector_occupied`, `klein_class_occupied`, `matching_class_occupied` | Equivalences for actual vectors and quotient classes |
| [SpectrumCounts](SpectrumCounts.lean) | `klein_no_repeats`, `matching_no_repeats`, `two_pair_gap` | Distinctness and exact two-pair exception |
| [SpectrumCounts](SpectrumCounts.lean) | `klein_triples`, `matching_triples`, `klein_class_triples`, `matching_class_triples` | Cardinalities of the occupied triple sets |

## Independent checks

[The new table driver](CheckSpectrum.lean) generates the triples
first, rejects duplicates and checks positive multiplicities, exact
division and total mass. The [earlier arithmetic driver](CheckDistributions.lean)
searches a larger candidate set with the support sums. The independent
[Rust traversal](matching_distributions.rs) generates the orbits and
enumerates all fixing tuples on each representative. The quadratic
extensions use $i^2=i+1$ over the binary field and $i^2=-1$ over the
ternary field.

[pcc:unverified] All three paths agreed on all 155 occupied triples
with their multiplicities and all 12 totals. Rust 1.78.0 and 1.100.1
gave identical outputs. Each traversal checked 669,604 vectors per
group and 44,347,160 tuple applications on 643 representatives.
The columns below give field order, action, occupied triples, vectors
and classes. The digest covers all sorted bin and total lines.
These checks concern finite group actions and imply no cryptographic
performance result.

```text
total 2 klein 10 64 28
total 2 matching 15 64 19
total 3 klein 10 729 37
total 3 matching 16 729 25
total 4 klein 10 4096 48
total 4 matching 16 4096 30
total 5 klein 10 15625 61
total 5 matching 16 15625 38
total 7 klein 10 117649 93
total 7 matching 16 117649 55
total 9 klein 10 531441 133
total 9 matching 16 531441 76
7de8d395e4869af2bffcbb582fa2d7ee86b73588a8505fd2700fe4bc4495901e  actual
```

## Reproduction

[pcc:unverified] From the repository root, use `MATHLIB_PROJECT`
for the [pinned Lake project](README.md#reproduction) with Lean
4.35.0 and Mathlib `56a005855ea17e0b0958f73ec801ae140b0a1679`.
The local run built all four proof modules in a fresh directory
using cached imports. The commands below also rebuild the imports.

```sh
set -eu
study="$PWD/experiments/prime-field-auxiliary-ic/chebyshev-local-20261211"
build=$(mktemp -d)
cd "$study"
sha256sum SpectrumCodes.lean SpectrumMass.lean SpectrumOccupancy.lean SpectrumCounts.lean CheckSpectrum.lean ClassDistributions.lean DistributionMasks.lean MatchingMaskCounts.lean CheckDistributions.lean matching_distributions.rs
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
    SpectrumCodes SpectrumMass SpectrumOccupancy SpectrumCounts
do
  lake env lean -R "$study" -o "$build/$module.olean" "$study/$module.lean"
done
lake env leanchecker -v SpectrumCodes SpectrumMass SpectrumOccupancy SpectrumCounts
lake env lean --run "$study/CheckDistributions.lean" > "$build/lean.out"
lake env lean --run "$study/CheckSpectrum.lean" > "$build/table.out"
export LC_ALL=C
sort "$build/table.out" > "$build/planned"
sort "$build/lean.out" > "$build/expected"
sort "$build/rust.out" > "$build/actual"
diff -u "$build/expected" "$build/planned"
diff -u "$build/actual" "$build/planned"
grep -c '^bin ' "$build/actual"
grep '^total ' "$build/lean.out"
sha256sum "$build/actual"
```

<details>
<summary>Source hashes, axiom reports and kernel replay</summary>

```text
2b4c5a26d4d476aa00bf4361764c48874466d72ee53ec401238cf82467b63961  SpectrumCodes.lean
688a3d5e7082d45a02b4fe0955bb4fe0377f37b4326fa44cc2813edee00ec52f  SpectrumMass.lean
2650ae21d1e8b7ff32c83cc4956a79e6852bcaeae555465998589986c34beaa0  SpectrumOccupancy.lean
803f5d62d9cdb1af9cb1da74dc27c373ea4f41174255e4c32323e679f39c681c  SpectrumCounts.lean
26a319bf96ca75f4cd8f5ecbe05c9abee121892b8d54e41db1474dc8b2e97659  CheckSpectrum.lean
306be9d61e9c6a54f40cbcbb5fce8a7782f6f1d0866b0f5fcf07c1ee74f8130d  ClassDistributions.lean
e5b70a24fa384da6b5a338a66dad7ad0a66c2334ab6c799e00b7e09c7f871b73  DistributionMasks.lean
17acd0fa4ce30c851b6317607ea33c140602c0ccebebd6ccd3bbb1165b321f84  MatchingMaskCounts.lean
96d40e6160574c56884344f93c07b6b7f6ec14beb00e5fe52b6d2389ad523a56  CheckDistributions.lean
28af7c59e495434a82555fb3a222c331954a013c502fa1a0d669e23bc0b3f3f6  matching_distributions.rs

'ChebyshevLocal.klein_codes' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.matching_codes' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.complete_bounds' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.realization' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.label_positive' depends on axioms: [propext, Quot.sound]
'ChebyshevLocal.label_gap' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.intact_mass_pos' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.double_mass_pos' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.hit_pos' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.positive_factors' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.klein_term_pos' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.matching_term_pos' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.positive_patterns' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.spectrum_image' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.klein_occupied' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.matching_occupied' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.klein_vector_occupied' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.matching_vector_occupied' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.klein_class_occupied' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.matching_class_occupied' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.klein_no_repeats' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.matching_no_repeats' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.klein_spectrum_count' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.matching_spectrum_count' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.occupied_count' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.klein_triples' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.matching_triples' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.two_pair_gap' depends on axioms: [propext, Quot.sound]
'ChebyshevLocal.klein_class_triples' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.matching_class_triples' depends on axioms: [propext, Classical.choice, Quot.sound]
replaying SpectrumCounts
replaying SpectrumOccupancy
replaying SpectrumMass
replaying SpectrumCodes
```

</details>
