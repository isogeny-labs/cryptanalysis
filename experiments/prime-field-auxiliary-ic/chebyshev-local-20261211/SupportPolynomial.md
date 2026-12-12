# Support polynomial of a weighted permutation

Let $\sigma$ be a permutation of a finite set $I$, let $K$ be a finite
field of order $Q$ and choose nonzero weights $w_i\in K$. For a vector
$v$ write $M(v)=\{i:v_i\ne0\}$. A cycle $C$ is good if
$\prod_{i\in C}w_i=1$. Let $G$ be the set of good cycles, including
any singleton whose weight is one.

The following identity holds in $\mathbb N[X]$. [pcc:unverified]

$$
\sum_{v:\ \forall i,\ v_i=w_i v_{\sigma(i)}} X^{|M(v)|}
=\prod_{C\in G}\left(1+(Q-1)X^{|C|}\right).
$$

For a specified subset $S$ of good cycles, exactly $(Q-1)^{|S|}$ fixed
vectors have support $\bigcup_{C\in S} C$. Every other support has count
zero. For a specified **size** $n$, add the counts of all selections with
that total length. [pcc:unverified]

$$
[X^n]\prod_{C\in G}\left(1+(Q-1)X^{|C|}\right)
=\sum_{\substack{S\subseteq G\\ \sum_{C\in S}|C|=n}} (Q-1)^{|S|}.
$$

## Two supports of the same size

Over $\mathbb F_5$ take $\sigma=(0\,1)(2\,3)(4)$ and weights
$(2,3,1,1,2)$. Each transposition has product one. The final singleton
has product two and its coordinate must vanish. Thus the polynomial is

$$
(1+4X^2)^2=1+8X^2+16X^4.
$$

The eight vectors of weight two split evenly between the two possible
pairs of positions. No vector has weight five. [pcc:unverified]

## Proof in Lean

1. [CycleSupport.lean](CycleSupport.lean) uses the [seed bijection](WeightedCycles.md).
   All coordinates on a cycle are nonzero multiples of its seed. Bad cycles
   have seed zero. The theorem `fixed_support` identifies the support with
   the union of the selected good cycles. Reading one representative per
   cycle recovers the selection. Disjointness gives `fixed_support_size`.
2. [ExactCycleCounts.lean](ExactCycleCounts.lean) assigns a unit to each
   selected cycle and zero elsewhere. The inverse restricts the seed
   function to the selection. This gives `exact_support_count`.
   The theorem `impossible_support` excludes every other mask.
3. [CycleEnumerator.lean](CycleEnumerator.lean) groups the sum over
   fixed vectors by selection and separately expands the product by
   subsets. Both expansions have the same term for every $S$.
   See `fixed_enumerator_product`, `product_coeff` and `support_distribution`.
4. [EdgeEnumerator.lean](EdgeEnumerator.lean) transports the formulas
   to the earlier [six-coefficient action](JointSizes.md) by identifying
   its fixed vectors with those of the induced edge permutation with
   weights $u v_i v_j$. Theorems `tuple_exact_support`,
   `tuple_enumerator` and `tuple_coefficient` use the original
   coefficient positions. [pcc:unverified]

The empty selection contributes the zero vector. With no good cycles
the polynomial is one, including for an empty index set. Each good
singleton contributes $1+(Q-1)X$. Evaluating at one recovers the
[total count](WeightedCycles.md). The leading possible coefficient at
degree $|I|$ counts the full-support vectors.

## Independent finite checks

[support_poly.rs](support_poly.rs) enumerates the fixed vectors by
testing every coordinate equation. It records the exact support and
its size independently. It checks the first histogram by enumerating
subsets of good cycles and the second by multiplying the binomials
one at a time. Zero counts are included in both comparisons.

For each field in the first table the test takes every length from
zero to the stated maximum, every permutation and every assignment of
nonzero weights. The second table covers every permutation of the four
vertices and every tuple of five nonzero scales. The extensions use
$i^2=i+1$ over $\mathbb F_2$ and $i^2=-1$ over $\mathbb F_3$.

Rust 1.78.0 and 1.100.1 gave identical output. The last two columns
count entries checked across the indicated cases. The worked example
is separate. [pcc:unverified]

```text
example [1, 0, 8, 0, 16, 0]
Q max_length cases masks coefficients
2 4 34 443 153
3 4 443 6565 2141
4 4 2128 32479 10429
5 4 6565 101513 32361
9 3 3209 25105 12689
Q edge_tuples masks coefficients
2 24 1536 168
3 768 49152 5376
4 5832 373248 40824
5 24576 1572864 172032
```

## Reproduction

From the repository root, set `MATHLIB_PROJECT` to the
[pinned Lake project](README.md#reproduction) with Lean v4.35.0 and
Mathlib commit `56a005855ea17e0b0958f73ec801ae140b0a1679`.
Build the local imports in order and replay the four new modules.

```sh
set -eu
study="$PWD/experiments/prime-field-auxiliary-ic/chebyshev-local-20261211"
build=$(mktemp -d)
cd "$study"
sha256sum CycleSupport.lean ExactCycleCounts.lean CycleEnumerator.lean EdgeEnumerator.lean support_poly.rs EdgeFixedCounts.lean WeightedSolutions.lean CyclePositions.lean
rustc -O --edition 2021 -D warnings support_poly.rs -o "$build/support-poly"
"$build/support-poly"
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
    CycleSupport ExactCycleCounts CycleEnumerator EdgeEnumerator
do
  lake env lean -R "$study" -o "$build/$module.olean" "$study/$module.lean"
done
lake env leanchecker -v CycleSupport ExactCycleCounts CycleEnumerator EdgeEnumerator
```

<details>
<summary>SHA-256 and Lean axiom output</summary>

```text
b28dc416fbe513190fa38cfc0d8dfc958b9fe28790ce81c18ccbdc323fb6cbea  CycleSupport.lean
339553964ca9f194d5b6440f4536a304c3de50e45e51770b5ae66c99fadf2e9f  ExactCycleCounts.lean
14754efb846aee16cfd63d8e7ae564646f46faec1431c00a8a413b1ed1e7c256  CycleEnumerator.lean
68f7b773b498232c29857cd1a6735a4e3edf7fbf94de13177937f24863f11a5f  EdgeEnumerator.lean
16994806b8893903e4d678b8b3d93e2608471b88cbbc2f0deef3e099d1dfa330  support_poly.rs
6af7f105157f3eb8cd2fd728bc0eb409582a37c19cea7e3824dbcc1737b13eba  EdgeFixedCounts.lean
b4c97d50171546dd8f7991fb17ad5c65636155ac62ba4be58689ef6a23ae6c21  WeightedSolutions.lean
a8e0983c1688a5caafb86bc197fd7a4e5de6715cef79836bde1ef995ae967746  CyclePositions.lean
```

```text
'ChebyshevLocal.mem_nonzeroSet' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.mask_size' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.occupied_size' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.occupied_out' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.occupied_injective' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.fixed_support' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.fixed_support_size' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.seedParam' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.seedFill_support' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.support_possible' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.selected_count' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.exact_support_count' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.impossible_support' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.selected_expansion' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.cycle_expansion' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.fixed_enumerator_product' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.enumerator_coeff' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.product_coeff' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.support_distribution' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.tuple_exact_support' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.tuple_enumerator' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.tuple_coefficient' depends on axioms: [propext, Classical.choice, Quot.sound]
```

</details>
