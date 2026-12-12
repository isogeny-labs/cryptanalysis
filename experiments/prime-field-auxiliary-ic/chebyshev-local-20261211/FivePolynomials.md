# Five support polynomials for the vertex permutations

Let $K$ be any finite field of order $Q$. Put $t=Q-1$,
$h=\gcd(2,t)$ and $d=\gcd(3,t)$. Assign a coefficient to each edge
of the complete graph on four labelled vertices. A diagonal class
identifies vectors related by $q_{ij}\mapsto u v_i v_j q_{ij}$ with
all five scales nonzero. For a vertex permutation $s$, the coefficient
of $X^j$ in $P_s$ counts the diagonal classes fixed by $s$ that have
exactly $j$ nonzero entries.

Each row gives the entire polynomial in ascending degree. Higher
coefficients vanish. The multiplicity counts permutations of that type.
The formulas include characteristics two and three. [pcc:unverified]

| Row | Vertex cycles | Multiplicity | $1$ | $X$ | $X^2$ | $X^3$ | $X^4$ | $X^5$ | $X^6$ |
|---|---|---:|---:|---:|---:|---:|---:|---:|---:|
| 0 | Identity | 1 | 1 | 6 | 15 | 20 | $12+3t$ | $6t$ | $t^2$ |
| 1 | Transposition | 6 | 1 | 2 | 3 | 4 | $2+h$ | $2h$ | $t$ |
| 2 | Two transpositions | 3 | 1 | 2 | 3 | 4 | $3t$ | $2t$ | $t^2$ |
| 3 | Three-cycle | 8 | 1 | 0 | 0 | 2 | 0 | 0 | $d$ |
| 4 | Four-cycle | 6 | 1 | 0 | 1 | 0 | $h$ | 0 | $t$ |

## Deriving the coefficients

A fixed class has support equal to a union of cycles of the induced
edge permutation. An opposite pair consists of two edges with no
common vertex. By the [mask formula](FixedMasks.md), a stable support
with at most one complete opposite pair contributes one. With two
complete pairs it contributes $t$ when each is fixed and $h$ when
they are exchanged. For a full support use the [three-product
classification](FixedFull.md).

**Identity.** Through degree three all supports contribute one. Three
of the fifteen four-edge masks are unions of two complete pairs.
Each contributes $t$ and the other twelve contribute one. Each
five-edge mask contributes $t$. The full mask contributes $t^2$.

**Single and double transpositions.** Both act on edges by fixing two
opposite edges and exchanging the others in two cycles of length two.
The stable masks therefore have size enumerator $(1+X)^2(1+X^2)^2$.
Its first four coefficients give the first four entries of each row.
The difference appears at degree four.

* For a single transposition, the two length-two cycles each consist
  of adjacent edges. Taking both cycles gives two exchanged opposite
  pairs. Taking one cycle and both fixed edges gives only one complete
  pair. This yields $h+2$. Both five-edge masks contain the two
  exchanged pairs, giving $2h$. The full mask contributes $t$.
* For a double transposition, each length-two cycle is an opposite
  pair. Each of the three stable four-edge masks contains two
  individually fixed pairs, as does each of the two five-edge masks.
  The contributions are $3t$ and $2t$. The full mask contributes $t^2$.

**Three-cycle.** The two edge cycles are a triangle and a star.
The two proper nonempty stable masks have size three. The three
opposite pairs rotate, giving $d$ on the full support.

**Four-cycle.** The edges split into the four sides of a square and
its two diagonals. The diagonal mask contributes one. The side mask
has two exchanged opposite pairs, giving $h$. The full mask gives $t$.

## Two consequences

Write $T_{s,g}q$ for relabelling by $s$ followed by rescaling by $g$.
By the [fixed-permutation identity](PermutationBurnside.md), the
polynomial for fixed vectors summed over all five scales is [pcc:unverified]

$$
\sum_{g\in(K^\times)^5}\ \sum_{q:\ T_{s,g}q=q} X^{|\mathrm{supp}(q)|}
=t^5 P_s(X).
$$

Write $R_i$ for row $i$, $I=(t+h)/2$ and $F=(t^2+3t+2d)/6$.
The multiplicities sum to 24. Weighting each row gives the
[joint orbit polynomial](WeightedBurnside.md) with a factor of 24.
All arithmetic is in natural counts. [pcc:unverified]

$$
R_0+6R_1+3R_2+8R_3+6R_4
=24\left(1+X+2X^2+3X^3+(1+I)X^4+IX^5+FX^6\right).
$$

## Lean proof map

The enumeration and polynomial expansions are independent of the
field. The fixed-class statements assume a finite field with no
restriction on its characteristic. [pcc:unverified]

- [MaskTerms.lean](MaskTerms.lean) encodes contributions as a factor
  and a degree. It proves agreement with each mask in `mask_terms_value`
  and sums over the six Boolean choices in `collect_value` and
  `collected_polynomial`. The five factors stand for $1,t,h,d,t^2$.
- [CycleRows.lean](CycleRows.lean) uses `rep_realizes` to check the
  action on the three opposite pairs. Each `_terms` theorem lists all
  stable masks by their contributions using kernel reduction. The
  four nonidentity `_row` theorems evaluate these lists symbolically.
  `representative_row` includes the [identity result](ScalePolynomials.lean).
- [FivePolynomials.lean](FivePolynomials.lean) enumerates every
  permutation exactly once in `vertex_bijective`. `row_signature`
  checks fixed vertices of $s$ and $s^2$. `row_conjugate` gives an
  explicit existence proof for conjugation to the matching representative.
  `five_polynomials` and `five_scale_polynomials` then apply to arbitrary
  permutations. `row_multiplicities` and `weighted_rows` prove the
  weighted identity. `row_expansion`, `row_coefficient` and
  `fixed_class_entry` connect the table directly to the counts. [pcc:unverified]

## Independent finite checks

[five_polynomials.rs](five_polynomials.rs) assigns all $Q^6$ vectors to
classes by applying all $t^5$ rescalings to each new representative.
It looks up each permuted representative and counts fixed classes
by support size. It identifies the row from sorted vertex cycle lengths.
Separately it computes the sum over all $24t^5$ tuples using weighted
edge cycles. Finally it counts joint orbits by the least label among
all 24 images and compares with the weighted sum. The extension fields
use $i^2=i+1$ over the field of order two and $i^2=-1$ over the field
of order three.

All 144 field and permutation cases passed on both Rust 1.78.0 and
1.100.1, with identical output. Each run covered 1,004,256 tuples.
The indented lines give the five rows in table order. These are
finite-field counts only. No cryptographic performance claim is made.
[pcc:unverified]

```text
Q vectors classes tuples joint_coefficients
2 64 64 24 [1, 1, 2, 3, 2, 1, 1]
  0 [1, 6, 15, 20, 15, 6, 1]
  1 [1, 2, 3, 4, 3, 2, 1]
  2 [1, 2, 3, 4, 3, 2, 1]
  3 [1, 0, 0, 2, 0, 0, 1]
  4 [1, 0, 1, 0, 1, 0, 1]
3 729 76 768 [1, 1, 2, 3, 3, 2, 2]
  0 [1, 6, 15, 20, 18, 12, 4]
  1 [1, 2, 3, 4, 4, 4, 2]
  2 [1, 2, 3, 4, 6, 4, 4]
  3 [1, 0, 0, 2, 0, 0, 1]
  4 [1, 0, 1, 0, 2, 0, 2]
4 4096 90 5832 [1, 1, 2, 3, 3, 2, 4]
  0 [1, 6, 15, 20, 21, 18, 9]
  1 [1, 2, 3, 4, 3, 2, 3]
  2 [1, 2, 3, 4, 9, 6, 9]
  3 [1, 0, 0, 2, 0, 0, 3]
  4 [1, 0, 1, 0, 1, 0, 3]
5 15625 106 24576 [1, 1, 2, 3, 4, 3, 5]
  0 [1, 6, 15, 20, 24, 24, 16]
  1 [1, 2, 3, 4, 4, 4, 4]
  2 [1, 2, 3, 4, 12, 8, 16]
  3 [1, 0, 0, 2, 0, 0, 1]
  4 [1, 0, 1, 0, 2, 0, 4]
7 117649 144 186624 [1, 1, 2, 3, 5, 4, 10]
  0 [1, 6, 15, 20, 30, 36, 36]
  1 [1, 2, 3, 4, 4, 4, 6]
  2 [1, 2, 3, 4, 18, 12, 36]
  3 [1, 0, 0, 2, 0, 0, 3]
  4 [1, 0, 1, 0, 2, 0, 6]
9 531441 190 786432 [1, 1, 2, 3, 6, 5, 15]
  0 [1, 6, 15, 20, 36, 48, 64]
  1 [1, 2, 3, 4, 4, 4, 8]
  2 [1, 2, 3, 4, 24, 16, 64]
  3 [1, 0, 0, 2, 0, 0, 1]
  4 [1, 0, 1, 0, 2, 0, 8]
```

## Reproduction

Use Lean 4.35.0 and Mathlib `56a005855ea17e0b0958f73ec801ae140b0a1679`.
From the repository root set `MATHLIB_PROJECT` to the absolute path of
the [pinned Lake project](README.md#reproduction). These commands
rebuild the dependency chain. The local replay used cached imports
and a fresh output directory for the three new modules.

```sh
set -eu
study="$PWD/experiments/prime-field-auxiliary-ic/chebyshev-local-20261211"
build=$(mktemp -d)
cd "$study"
sha256sum MaskTerms.lean CycleRows.lean FivePolynomials.lean five_polynomials.rs MaskPolynomial.lean VertexCycleTable.lean ScalePolynomials.lean
rustc -O --edition 2021 -D warnings five_polynomials.rs -o "$build/five_polynomials"
"$build/five_polynomials"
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
    MaskTerms CycleRows FivePolynomials
do
  lake env lean -R "$study" -o "$build/$module.olean" "$study/$module.lean"
done
lake env leanchecker -v MaskTerms CycleRows FivePolynomials
```

<details>
<summary>SHA-256, theorem audits and kernel replay</summary>

```text
8c606fd2556ed66fd1b76572fc613d75bbce59dcdf0872110ab0f00becb859be  MaskTerms.lean
cadfe4d458edad981a36e18fd8426011abdabbddbcb30e73213ed61c682e9e70  CycleRows.lean
9a9fa197292a5f46807d94be57afeaf4bec71630dd677a7215f5a85072961ced  FivePolynomials.lean
f5272cabf87a1787966c677959f29f23141082cbc9c6cee2cc25d7d795172453  five_polynomials.rs
028b729d735dc44b6010983f593ce9cd72a8918624e09e1efc10a8a834fee38b  MaskPolynomial.lean
128943a16ba486a590bc916c015b22f5579a10981f3c22710cf21259a97f9ff6  VertexCycleTable.lean
30d3074030c8513316f0c330490b611adb1ff3f7e9d6049d833c30ac37252ffc  ScalePolynomials.lean

'ChebyshevLocal.mask_terms_value' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.collect_value' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.collected_polynomial' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.rep_realizes' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.transposition_terms' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.transposition_row' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.doubleSwap_terms' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.doubleSwap_row' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.threeCycle_terms' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.threeCycle_row' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.fourCycle_terms' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.fourCycle_row' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.representative_row' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.vertex_bijective' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.row_conjugate' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.row_signature' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.row_multiplicities' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.five_polynomials' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.five_scale_polynomials' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.weighted_rows' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.row_expansion' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.row_coefficient' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.fixed_class_entry' depends on axioms: [propext, Classical.choice, Quot.sound]
replaying FivePolynomials
replaying CycleRows
replaying MaskTerms
```

</details>
