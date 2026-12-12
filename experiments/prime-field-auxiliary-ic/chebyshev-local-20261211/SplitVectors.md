# Counting vectors that belong to split orbits

Let $K$ be a finite field of order $Q$, $t=Q-1$ and $h=\gcd(2,t)$.
Index $q\in K^6$ by the edges of the complete graph on four vertices.
Allow vertex permutations and diagonal rescalings
$q_{ij}\mapsto u v_i v_j q_{ij}$ with five nonzero scales.
Call an orbit split if it becomes two orbits upon restricting the
permutations to the alternating group.

Here each **vector** contributes once, including every member of
both even orbits in a split joint orbit. The exponent is the number
of nonzero entries. The resulting polynomial is [pcc:unverified]

$$
V(X)=12t^3X^3+3t^3(t-h)X^4+6t^4(t-h)X^5+t^4(t-1)(t-2)X^6.
$$

For comparison, the [split-orbit polynomial](OrbitSplitting.md)
assigns a single monomial to each split joint orbit.

## Counting on one support

Fix the set $S$ of present edges. Write $m=|S|$ and let $k$ be the
number of complete opposite-edge pairs among $(01,23),(02,13),(03,12)$.
Each diagonal class on this mask contains
$t^{m-\max(k-1,0)}$ vectors by the [diagonal orbit count](OrbitCensus.md).
The [direct criterion](DirectSplit.md) determines which classes to count.
[pcc:unverified]

| Support | Masks | Split diagonal classes per mask | Vectors per class |
|---|---:|---:|---:|
| Three-edge path | 12 | $1$ | $t^3$ |
| Four-cycle | 3 | $t-h$ | $t^3$ |
| Five edges | 6 | $t-h$ | $t^4$ |
| Six edges | 1 | $(t-1)(t-2)$ | $t^4$ |

All other masks contribute zero. A split diagonal class here means a
diagonal class contained in a split joint orbit.

**At most one complete pair.** The direct criterion selects only
paths. Each path has one complete pair, and any assignment of its
three nonzero entries works. The four vertices can be ordered along
the path in $4!$ ways, with reversal giving the same mask.

**Two complete pairs.** Let $a,b$ be their nonzero products. The ratio
$x=a/b$ labels the diagonal class, and splitting requires $x^2\ne1$.
The multiplicative group is cyclic, so exactly $h$ of the $t$ possible
ratios are excluded. For four edges, choose the incomplete pair in
three ways. For five edges, choose one of the six edges to omit.

**Three complete pairs.** Normalize the three products by their middle
entry to get $(x,1,y)$. Each ordered pair of units labels a diagonal
class. The three entries are distinct exactly when $x\ne1$ and
$y\notin\{1,x\}$. There are $t-1$ choices of $x$, then $t-2$ choices
of $y$ when an $x$ exists. At $Q=2$ there is no first choice. Lean
uses natural subtraction, so the product is zero there as well.

Multiplying the entries across each row and summing gives $V$. At
$Q=2$ and $Q=3$, only the path row contributes. Over the field of
order four the four nonzero coefficients are $324,162,972,162$.
[pcc:unverified]

## Complement

Write $U(X)$ for the same sum over vectors in unsplit joint orbits.
Every vector is counted exactly once. Each edge has one zero choice
and $t$ nonzero choices, so [pcc:unverified]

$$
V(X)+U(X)=(1+tX)^6.
$$

Equivalently the unsplit count at degree $m$ is
$\binom{6}{m}t^m-[X^m]V(X)$. The proof establishes the additive
identity directly in $\mathbb N[X]$.

## Lean proof map

The label criteria are valid over any field. The counting statements
use a finite field of arbitrary characteristic. [pcc:unverified]

- [SplitLabelCounts.lean](SplitLabelCounts.lean) uses `marked_split`
  and `whole_split` to read the criterion on representatives.
  `square_complement` counts allowed units. The three cases are
  `sparse_label_count`, `two_label_count` and `full_label_count`.
- [SplitMaskCounts.lean](SplitMaskCounts.lean) combines `label_law`
  with `mask_fiber_size` to give `split_on_mask`. The sums over all
  six Boolean choices are `split_mask_sum` and `all_mask_sum`.
- [SplitVectors.lean](SplitVectors.lean) proves `series_by_mask`
  for an arbitrary predicate on vectors. The main identities are
  `split_vectors`, `all_vectors` and `complementary_vectors`.
  `split_vector_histogram` gives the cardinality at every support
  size, including zero above degree six. [pcc:unverified]

## Independent finite checks

[split_vectors.rs](split_vectors.rs) builds the even and full partitions
in separate traversals. Both use changes of one scale at a time.
The even traversal also uses $(012)$ and $(013)$, while the full
traversal uses the three adjacent transpositions. The program classifies
each vector by how many even orbits map to its joint orbit. Only after
these counts are recorded does it compare them with the per-mask
formula. It checks the two distributions together on every mask and
at every degree. The extension fields use $i^2=i+1$ over the field
of order two and $i^2=-1$ over the field of order three.

Rust 1.78.0 and 1.100.1 returned identical output. All 384 mask and
field combinations passed, covering 669,604 vectors per run. The
arrays list counts in degrees zero through six. These results concern
finite-field counting only. No cryptographic performance claim is made.
[pcc:unverified]

```text
Q vectors split_by_support unsplit_by_support
2 64 [0, 0, 0, 12, 0, 0, 0] [1, 6, 15, 8, 15, 6, 1]
3 729 [0, 0, 0, 96, 0, 0, 0] [1, 12, 60, 64, 240, 192, 64]
4 4096 [0, 0, 0, 324, 162, 972, 162] [1, 18, 135, 216, 1053, 486, 567]
5 15625 [0, 0, 0, 768, 384, 3072, 1536] [1, 24, 240, 512, 3456, 3072, 2560]
7 117649 [0, 0, 0, 2592, 2592, 31104, 25920] [1, 36, 540, 1728, 16848, 15552, 20736]
9 531441 [0, 0, 0, 6144, 9216, 147456, 172032] [1, 48, 960, 4096, 52224, 49152, 90112]
```

## Reproduction

Use Lean 4.35.0 and Mathlib `56a005855ea17e0b0958f73ec801ae140b0a1679`.
From the repository root set `MATHLIB_PROJECT` to the absolute path
of the [pinned Lake project](README.md#reproduction). The commands
rebuild the dependencies. Local replay used cached imports and a
fresh output directory for the three new modules.

```sh
set -eu
study="$PWD/experiments/prime-field-auxiliary-ic/chebyshev-local-20261211"
build=$(mktemp -d)
cd "$study"
sha256sum SplitLabelCounts.lean SplitMaskCounts.lean SplitVectors.lean split_vectors.rs DirectSplit.lean SplitProducts.lean MaskRatios.lean OrbitSizes.lean
rustc -O --edition 2021 -D warnings split_vectors.rs -o "$build/split_vectors"
"$build/split_vectors"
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
    SplitLabelCounts SplitMaskCounts SplitVectors
do
  lake env lean -R "$study" -o "$build/$module.olean" "$study/$module.lean"
done
lake env leanchecker -v SplitLabelCounts SplitMaskCounts SplitVectors
```

<details>
<summary>SHA-256, theorem audits and kernel replay</summary>

```text
fd199101d452a92586eb6265f802e3476c7cc3b4a555a1ae70c30b22989c4b9e  SplitLabelCounts.lean
351474771558cd06603c9bd2b980dda120dd4f1b0d1c3fcc9ee3627b2a214a26  SplitMaskCounts.lean
1416d61594598a7118f3ae7f73dce8c7761935cd874900d0e04ef08f1705cec1  SplitVectors.lean
2dea9129df37d3386bb81da56c87cadcac31064b01c8d4f9396bc7ce612a13d8  split_vectors.rs
786038c03b1d5b35c5a8d4e56661b64fdf8810957af53bcda375388a14eb17c9  DirectSplit.lean
3e61a9c0159a21a32a7f81290046ae6dcf50e8bb3406ef1d031a33dfbbf5abda  SplitProducts.lean
249ef89cf1885ff4cd81fa8365f463a809d83ff33f7cf038d698e05b7a5959a6  MaskRatios.lean
a5f46691565c77ba904350b5b711dfac3cfea2a0157784b29417eb46827b606f  OrbitSizes.lean

'ChebyshevLocal.whole_bijective' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.whole_split' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.marked_split' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.square_complement' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.two_label_count' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.full_label_count' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.sparse_label_count' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.label_law' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.mask_fiber_size' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.split_on_mask' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.split_mask_sum' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.all_mask_sum' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.series_indicator' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.series_coeff' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.series_by_mask' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.split_vectors' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.all_vectors' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.complementary_vectors' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.split_vector_expansion' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.split_vector_histogram' depends on axioms: [propext, Classical.choice, Quot.sound]
replaying SplitVectors
replaying SplitMaskCounts
replaying SplitLabelCounts
```

</details>
