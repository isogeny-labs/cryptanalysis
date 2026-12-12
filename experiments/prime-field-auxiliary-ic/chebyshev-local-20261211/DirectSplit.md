# A direct splitting test for six coefficients

Let $q$ be a vector over any field $K$ in edge order
$(01,02,03,12,13,23)$. Its joint orbit allows all vertex permutations
and rescalings $q_{ij}\mapsto u v_i v_j q_{ij}$ by five nonzero scales.
The orbit **splits** if it becomes two orbits when we allow only even
permutations. The [parity theorem](OrbitSplitting.md) characterizes
this by the absence of an odd stabilizer of the diagonal class.

The following test needs only the six entries of $q$. Form

$$
A=q_{01}q_{23},\qquad B=q_{02}q_{13},\qquad C=q_{03}q_{12}.
$$

Write $k$ for the number of nonzero products, equivalently the number
of complete opposite-edge pairs. Let $m$ count the nonzero entries
of $q$. The test makes no search over relabellings, scales or quotient
classes. [pcc:unverified]

| $k$ | The orbit splits exactly when |
|---|---|
| 0 | Never |
| 1 | $m=3$, so the support is a three-edge path |
| 2 | The two nonzero products have unequal squares |
| 3 | $A,B,C$ are pairwise distinct |

For example, over the field of order five, products $(1,4,0)$ give
a single even orbit because $1^2=4^2$. Products $(1,4,2)$ give a split
orbit because the three products are distinct. The extra nonzero
product changes which comparison applies. [pcc:unverified]

## Proof

A vertex permutation $s$ induces a permutation $p$ of the three
opposite pairs. Write $P=(A,B,C)$ and $S$ for the edge support.
By the [diagonal classification](DiagonalOrbits.md), the diagonal
class is fixed by $s$ exactly when $S$ is stable and a unit $c$
satisfies

$$
P_{p(i)}=cP_i\quad\text{for all three indices }i.
$$

Every odd vertex permutation induces a transposition of the three
pairs. Conversely, any desired transposition of two pairs lifts to a
transposition of vertices that leaves each edge of the third pair in
place. One can fix vertex zero and exchange the two other endpoints
of the edges at zero in the selected pairs. When both selected pairs
are complete, this preserves the support even if just one edge of
the remaining pair is present.

**At most one complete pair.** Every support symmetry fixes all
products because the sole nonzero product, if present, has to stay
in place. Thus $c=1$ works. The empty graph, a single edge and either
two-edge graph all have an odd symmetry. For three edges the star
and triangle admit a transposition, while the path has only the
identity and reversal, both even. A graph with four edges and only
one complete pair is a triangle with a pendant edge. Its two
degree-two vertices can be exchanged. Larger supports contain at
least two complete pairs. Exactly the path splits.

**Two complete pairs.** Call the two nonzero products $a,b$.
An odd support symmetry must exchange them because it permutes the
pairs by a transposition and preserves the unique incomplete pair.
The equations are $b=ca$ and $a=cb$, implying $a^2=b^2$. Conversely,
if the squares agree, take the lift above and $c=b/a$. This fixes the
diagonal class. Splitting is therefore equivalent to unequal squares.

**Three complete pairs.** The fixed pair of a transposition has
nonzero product, forcing $c=1$. An odd stabilizer exists exactly when
some two products agree. This gives the last row. Neither calculation
uses division by two or three, so both characteristics are included.

## Lean proof map

All statements hold over arbitrary fields. The Boolean test takes
decidable equality on the field. The only finite enumeration in the
proof concerns the vertex permutations, masks and pair indices.
[pcc:unverified]

- [OddMatchings.lean](OddMatchings.lean) proves `sparse_symmetry` and
  `path_shape` on the graph side. The declarations `odd_matching`,
  `odd_lift`, `odd_lift_live` and `odd_two_swap` establish the action
  on opposite pairs and the support-preserving lift.
- [SplitProducts.lean](SplitProducts.lean) connects nonzero products
  to complete pairs in `product_live` and gives the proportionality
  criterion in `fixed_products`. The three main equivalences are
  `split_sparse`, `split_two_products` and `split_three_products`.
- [DirectSplit.lean](DirectSplit.lean) defines `directSplit` and
  proves its correctness in `direct_split_iff` for any choice of
  decidable equality. The declaration `path_relabelling` shows that
  the numerical path condition is equivalent to relabelling the
  support as $0$–$1$–$2$–$3$. [pcc:unverified]

## Direct checks

[direct_split.rs](direct_split.rs) constructs the even and joint
partitions separately using changes of one scale at a time. It uses
$(012),(013)$ to generate the even permutations and three adjacent
transpositions for all permutations. It counts even orbits within
each joint orbit and compares the test with that count on every
vector. An independent degree-sequence check recognizes the path by
its sorted degrees $(1,1,2,2)$. The extension fields use $i^2=i+1$
over the field of order two and $i^2=-1$ over the field of order three.

Both Rust 1.78.0 and 1.100.1 returned the same results. There were
no mismatches on 669,604 vectors. The first two counts after the field
order refer to joint orbits and the subset that split. The two arrays
count **vectors**, first all vectors and then those in split orbits,
grouped by $k=0,1,2,3$. This is a finite-field algebra check only.
No cryptographic performance claim is made. [pcc:unverified]

```text
Q joint_orbits split_orbits vectors_by_k split_vectors_by_k
2 11 1 [27, 27, 9, 1] [0, 12, 0, 0]
3 14 1 [125, 300, 240, 64] [0, 96, 0, 0]
4 16 4 [343, 1323, 1701, 729] [0, 324, 1134, 162]
5 19 4 [729, 3888, 6912, 4096] [0, 768, 3456, 1536]
7 26 9 [2197, 18252, 50544, 46656] [0, 2592, 33696, 25920]
9 33 14 [4913, 55488, 208896, 262144] [0, 6144, 156672, 172032]
```

## Reproduction

Use Lean 4.35.0 and Mathlib `56a005855ea17e0b0958f73ec801ae140b0a1679`.
From the repository root set `MATHLIB_PROJECT` to the absolute path of
the [pinned Lake project](README.md#reproduction). These commands
rebuild the imports. Local replay used cached imports and a fresh
output directory for the three new modules.

```sh
set -eu
study="$PWD/experiments/prime-field-auxiliary-ic/chebyshev-local-20261211"
build=$(mktemp -d)
cd "$study"
sha256sum OddMatchings.lean SplitProducts.lean DirectSplit.lean direct_split.rs SplitPolynomial.lean OrbitSplitting.lean VertexCycleTable.lean DiagonalAction.lean
rustc -O --edition 2021 -D warnings direct_split.rs -o "$build/direct_split"
"$build/direct_split"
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
    OddMatchings SplitProducts DirectSplit
do
  lake env lean -R "$study" -o "$build/$module.olean" "$study/$module.lean"
done
lake env leanchecker -v OddMatchings SplitProducts DirectSplit
```

<details>
<summary>SHA-256, theorem audits and kernel replay</summary>

```text
15e139bf38ac288b71f9198080984f680b4d4fc2a97184ac6c1350ae7482ca9c  OddMatchings.lean
3e61a9c0159a21a32a7f81290046ae6dcf50e8bb3406ef1d031a33dfbbf5abda  SplitProducts.lean
786038c03b1d5b35c5a8d4e56661b64fdf8810957af53bcda375388a14eb17c9  DirectSplit.lean
08347ec614f39423694fb8284b744926b0dc74fef2bd2fbcc7aad800c69a767f  direct_split.rs
e67bb48bd90b478601af2a24a24de929a43c2330cd3b98aef8c2ca4bd589ce6a  SplitPolynomial.lean
8f2b6abd54e9810b5019daeb540d9b788b83fc88211af677c58140301c2a4f31  OrbitSplitting.lean
128943a16ba486a590bc916c015b22f5579a10981f3c22710cf21259a97f9ff6  VertexCycleTable.lean
11e440f5f586d411f08d707bd9828c6d34df853a5b7adae6b5c884105227316e  DiagonalAction.lean

'ChebyshevLocal.odd_row' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.path_shape' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.sparse_symmetry' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.odd_matching' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.odd_lift' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.odd_lift_live' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.odd_two_swap' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.product_live' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.split_no_odd' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.fixed_products' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.sparse_fixed' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.split_sparse' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.split_two_products' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.split_three_products' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.distinct_test' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.squares_test' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.split_check' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.direct_split_iff' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.path_relabelling' depends on axioms: [propext, Classical.choice, Quot.sound]
replaying DirectSplit
replaying SplitProducts
replaying OddMatchings
```

</details>
