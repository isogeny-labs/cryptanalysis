# Joint distributions of weight, orbit size and fixing count

For each finite field of order $Q$ and any natural numbers $n,s,f$,
the following functions count vectors or quotient classes with exactly
$n$ nonzero entries, $s$ vectors in the orbit and $f$ permutation-and-scale
tuples fixing a representative. They use only integer arithmetic and
the subsets of the six edges. No field construction or orbit traversal
is needed to evaluate them.

| Action | Vector query in Lean | Class query in Lean |
| --- | --- | --- |
| Preserve all opposite pairs | `kleinVectorBin Q n s f` | `kleinClassBin Q n s f` |
| Preserve the first opposite pair | `matchingVectorBin Q n s f` | `matchingClassBin Q n s f` |

[pcc:unverified] For example, `matchingVectorBin 3 3 32 8` gives 160
and `matchingClassBin 3 3 32 8` gives 5. All weight-three supports
contribute here. A support with one edge in each pair already has
Klein width four and remains intact under reflection. A support with
a complete pair and a single edge has Klein width two and doubles.
Both give the same matching size. The query adds their contributions.

## Formula

Take $t=Q-1$. For each support $S$ in edge order $01,02,03,12,13,23$,
write $n_0,n_1,n_2$ for its occupancies in $(01,23),(02,13),(03,12)$.
Let $c$ count complete pairs and $d$ count pairs of occupancy one. Put

$$
w=|S|,\qquad e=w-\max(c-1,0),\qquad r=2^{\min(d,2)}t^e.
$$

There are $t^w$ vectors on this support. By the
[orbit sizes](MatchingSizes.md), $r$ is their common Klein orbit size.
For the matching action the [reflection count](MatchingCriterion.md)
gives the number $a$ of vectors whose Klein class is fixed by reflection,

$$
a=[n_1=n_2]\,t^e
\begin{cases}
1 & c\le 1,\\
\gcd(2,t)& c=2,\\
t & c=3.
\end{cases}
$$

Here brackets denote indicators. For the requested triple $(n,s,f)$
and subgroup order $b$, define

$$
I_b(w,x)=[w=n]\,[x=s]\,[bt^5/x=f].
$$

The candidate size $x$ is positive and the quotient gives the actual
fixing count whenever the contribution is nonempty. A zero coefficient
discards an unused candidate. Sum over all supports to get

$$
V_K=\sum_S t^w I_4(w,r),\qquad
V_M=\sum_S \big(a I_8(w,r)+(t^w-a) I_8(w,2r)\big).
$$

Indeed the two parts of a matching support consist of vectors whose
Klein orbit stays intact or doubles. The support itself need not be
invariant under the group. These sums partition **vectors** by their
own support, so an orbit crossing several supports is accounted for
before dividing.

## From vectors to classes

A quotient class qualifies if it contains a representative with the
requested data. Weight descends to the quotient, orbit size is the
cardinality of its fiber, and the orbit–stabilizer product determines
the fixing count because the fiber has positive size. Consequently all
representatives agree. The selected fibers have exactly $s$ elements
each. For either action the vector count is therefore the class count
times $s$, proving divisibility. For $s>0$ use $V/s$ to recover the
class count. For $s=0$ a qualifying class would have a representative
in an empty fiber. Both counts are zero and Lean's natural division
by zero returns the correct answer.

## Proof map

The distribution identities quantify over every finite field and all
natural $n,s,f$, including impossible triples. No characteristic
assumption is used. The arithmetic functions accept a natural $Q$.
Their interpretation here requires a field of that order.

| Module | Checked declarations | Result |
| --- | --- | --- |
| [DistributionMasks](DistributionMasks.lean) | `sum_by_flag`, `direct_on_flag`, `klein_contribution`, `matching_contribution` | Two-part counting and exact contributions of each support |
| [VectorDistributions](VectorDistributions.lean) | `bin_sum`, `klein_vector_bin`, `matching_vector_bin` | Vector cardinalities by summing the support fibers |
| [VectorDistributions](VectorDistributions.lean) | `bin_transport`, `bin_product`, `klein_bin_iff`, `matching_bin_iff` | Representative independence and fiber product |
| [ClassDistributions](ClassDistributions.lean) | `klein_bin_product`, `matching_bin_product`, `vector_bin_divisibility` | Both exact products and divisibility |
| [ClassDistributions](ClassDistributions.lean) | `empty_class_bin`, `empty_size_bins`, `klein_class_bin`, `matching_class_bin` | Empty size-zero case and both class cardinalities |
| [ClassDistributions](ClassDistributions.lean) | `distribution_examples` | Concrete queries by kernel reduction |

## Independent check

[The Lean driver](CheckDistributions.lean) tries all weights and every
distinct candidate size from the width factors and exponents zero
through four, using `peak_mask_facts` for the exponent bound. Only
the fixing count forced by the product can occur. It checks each
division and the sum of all vector counts. The [Rust program](matching_distributions.rs)
instead traverses by generators, checks every member's weight and
enumerates all fixing tuples on each representative. It groups the
observed triples without using the support formula. The extensions
use $i^2=i+1$ over the binary field and $i^2=-1$ over the ternary field.

[pcc:unverified] Lean and Rust 1.78.0 and 1.100.1 agreed on all 155
occupied bins and all 12 totals. Each Rust run checked 669,604 vectors
per group and 44,347,160 tuple applications on 643 representatives.
There were no differences. Each `bin` line gives field order, group,
weight, orbit size, fixing count, vector count and class count.
Each `total` line gives field order, group, occupied bins, vectors
and classes. The digest covers both types of line sorted in the C locale.
The checks concern finite group actions only and imply no cryptographic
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

[pcc:unverified] Start at the repository root and set `MATHLIB_PROJECT`
to the [pinned Lake project](README.md#reproduction), Lean 4.35.0
with Mathlib `56a005855ea17e0b0958f73ec801ae140b0a1679`.
The local run built the three proof modules in a fresh directory with
cached imports. These commands rebuild the imports as well.

```sh
set -eu
study="$PWD/experiments/prime-field-auxiliary-ic/chebyshev-local-20261211"
build=$(mktemp -d)
cd "$study"
sha256sum DistributionMasks.lean VectorDistributions.lean ClassDistributions.lean CheckDistributions.lean matching_distributions.rs MatchingExtrema.lean MatchingMaskCounts.lean SubgroupStabilizers.lean MatchingSizes.lean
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
    DistributionMasks VectorDistributions ClassDistributions
do
  lake env lean -R "$study" -o "$build/$module.olean" "$study/$module.lean"
done
lake env leanchecker -v DistributionMasks VectorDistributions ClassDistributions
lake env lean --run "$study/CheckDistributions.lean" > "$build/lean.out"
export LC_ALL=C
sort "$build/lean.out" > "$build/expected"
sort "$build/rust.out" > "$build/actual"
diff -u "$build/expected" "$build/actual"
grep -c '^bin ' "$build/actual"
grep '^total ' "$build/lean.out"
sha256sum "$build/actual"
```

<details>
<summary>Source hashes, axiom reports and kernel replay</summary>

```text
e5b70a24fa384da6b5a338a66dad7ad0a66c2334ab6c799e00b7e09c7f871b73  DistributionMasks.lean
bd0622975a8693e5393fbb48314e7c3416d941bad4ce88d7f53c0050a535ccc1  VectorDistributions.lean
306be9d61e9c6a54f40cbcbb5fce8a7782f6f1d0866b0f5fcf07c1ee74f8130d  ClassDistributions.lean
96d40e6160574c56884344f93c07b6b7f6ec14beb00e5fe52b6d2389ad523a56  CheckDistributions.lean
28af7c59e495434a82555fb3a222c331954a013c502fa1a0d669e23bc0b3f3f6  matching_distributions.rs
f78fb4cc13842e549e036eb223954faccc0ebfa97c006ed3c5b2d7001cfe6920  MatchingExtrema.lean
17acd0fa4ce30c851b6317607ea33c140602c0ccebebd6ccd3bbb1165b321f84  MatchingMaskCounts.lean
986a981893ef0de6ae222a9eb2de0a1a81a726f31d4d6f23a72d478a1b9c5497  SubgroupStabilizers.lean
05b7cac7ea5754bab7963e9a4200a8fe9ce228763d8ccb9a879166811667e235  MatchingSizes.lean

'ChebyshevLocal.sum_by_flag' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.direct_on_flag' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.klein_contribution' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.matching_contribution' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.bin_sum' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.klein_vector_bin' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.matching_vector_bin' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.bin_transport' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.bin_product' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.klein_bin_iff' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.matching_bin_iff' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.empty_class_bin' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.klein_bin_product' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.matching_bin_product' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.vector_bin_divisibility' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.empty_size_bins' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.klein_class_bin' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.matching_class_bin' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.distribution_examples' depends on axioms: [propext, Classical.choice, Quot.sound]
replaying ClassDistributions
replaying VectorDistributions
replaying DistributionMasks
```

</details>
