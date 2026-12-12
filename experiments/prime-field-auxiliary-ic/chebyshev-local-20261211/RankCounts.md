# How often each middle rank occurs

[Rank theorem](RankCounts.lean) · [Matrix criterion](MiddleRank.lean) · [Enumeration](rank_counts.rs)

Let $K$ have odd order $Q$ and set $t=Q-1$. Choose all six coefficients of a
square-free quadratic form in four variables independently and uniformly.
The middle map multiplies linear forms by that quadratic in the algebra
$K[Y_0,Y_1,Y_2,Y_3]/(Y_i^2)_{0\le i<4}$, giving square-free cubics.
The following counts sum to $Q^6$. [pcc:unverified]

| Rank | Number of coefficient vectors | Local dimension for nonzero quadratic part |
| ---: | --- | ---: |
| 0 | $1$ | depends on higher terms |
| 1 | $0$ | impossible |
| 2 | $N_2=6t+12t^2+7t^3$ | 12 |
| 3 | $N_3=t^3 Q(Q+3)$ | 11 |
| 4 | $N_4=Q^6-1-N_2-N_3$ | 10 |

The last column assumes the constant and linear parts vanish at an interior
point of the [four-coordinate fiber](Spectrum.md). With cubic and quartic
coefficients fixed arbitrarily, conditioning on a nonzero quadratic gives
probabilities $N_4/(Q^6-1)$, $N_3/(Q^6-1)$ and $N_2/(Q^6-1)$ for dimensions
10, 11 and 12. Allowing all higher coefficients multiplies each count by $Q^5$.
These are local dimensions at a fixed admissible point. The calculation
makes no claim about the existence of points or algorithmic performance.

## Count singular matrices

Label the upper triangular entries in row order by $(a,b,c,d,e,f)$.
The opposite pairs are $(a,f),(b,e),(c,d)$ and their products are $A,B,C$.
The [pair counts](PairCounts.lean) give $z=1+2t$ ways to make product zero
and $t$ ways to make each prescribed nonzero product. The first count includes
the all-zero pair and the two choices of a single nonzero entry.
The second follows by choosing the first entry and dividing.

By [the determinant formula](SingularCounts.lean), singularity is equivalent to
$(A-B-C)^2=4BC$. The following cases are disjoint.

| Products | Condition for singularity | Count including lifts |
| --- | --- | ---: |
| All zero | automatic | $z^3$ |
| Exactly two zero | impossible | $0$ |
| Exactly one zero | the other two agree | $3zt^3$ |
| None zero | one ratio and one scale as below | $t^4(Q-2)$ |

For the last row take $B\ne0$ and set $r=(A-B-C)/(2B)$.
Squaring gives $C=Br^2$, then the defining equation for $r$ gives
$A=B(r+1)^2$. Precisely $0,-1$ are excluded for $r$. Conversely every
allowed $(B,r)$ produces a singular triple and the inverse formula recovers
$r$ uniquely. There is no square-root choice. The $t(Q-2)$ triples each
have $t^3$ lifts. This argument works in characteristic three, where
$2$ remains invertible and the two excluded values are distinct.

## Separate the low ranks

The [triangle calculation](TriangleCounts.lean) uses the graph of nonzero
off-diagonal entries. Among singular matrices, those without a triangle
have rank zero or two by `middle_criterion` and the zero map calculation.

* With all products zero, a triangle must use one entry from each pair.
  The four supports $abd,ace,bcf,def$ are disjoint events because the
  opposite entries must vanish. This removes $4t^3$ from $z^3$.
* With one product zero, both entries of that pair must vanish to avoid a
  triangle. Either surviving entry would close a triangle using the other
  four edges. This contributes $3t^3$.
* With no zero products all edges occur, so every such matrix has a triangle.

Thus the low ranks account for $z^3-t^3$. Removing the unique zero vector
gives $N_2$. Subtracting the low ranks from the singular total gives $N_3$.
All remaining matrices are invertible.

In Lean, `packEdges` is a bijection to the six coefficients.
`conic_pack` and `triangle_pack` identify the two tests in
`middle_criterion`. The five identities in `rank_partition` count
`Module.finrank K (plane q)`, the dimension of the image of the actual map.
`rank_distribution` sums those identities, and `quadratic_frequencies`
applies [the higher-degree dimension formula](Higher.md).
`tally_card` identifies each indicator sum with the cardinality of a filter.

## Independent checks

Rust builds each matrix by multiplying square-free monomials encoded as bit
masks. It uses row elimination without the discriminant or triangle test.
For order nine it uses $\mathbb F_3[i]/(i^2+1)$ and encodes $a+bi$ as
$a+3b$. The polynomial has no root in $\mathbb F_3$. The program checks
that every nonzero element has a multiplicative inverse.

All five histograms matched, with 2,437,005 matrices per run and zero
discrepancies on both Rust 1.78.0 and 1.100.1. [pcc:unverified]
Entries are in rank order from zero through four.

```text
F3 vectors=729 ranks=[1, 0, 116, 144, 468]
F5 vectors=15625 ranks=[1, 0, 664, 2560, 12400]
F7 vectors=117649 ranks=[1, 0, 1980, 15120, 100548]
F9 vectors=531441 ranks=[1, 0, 4400, 55296, 471744]
F11 vectors=1771561 ranks=[1, 0, 8260, 154000, 1609300]
```

## Reproduction

Use the [pinned Lake project](README.md#reproduction), Lean v4.35.0 and Mathlib
`56a005855ea17e0b0958f73ec801ae140b0a1679`. Set `MATHLIB_PROJECT` to that
project and run from the repository root.

```bash
set -eu
study="$PWD/experiments/prime-field-auxiliary-ic/chebyshev-local-20261211"
build=$(mktemp -d)
cd "$study"
sha256sum PairCounts.lean SingularCounts.lean TriangleCounts.lean RankCounts.lean rank_counts.rs MiddleRank.lean Higher.lean
rustc -O --edition 2021 -D warnings rank_counts.rs -o "$build/rank_counts"
"$build/rank_counts"
cd "$MATHLIB_PROJECT"
export LEAN_PATH="$build"
for module in LocalDimension Sharpness DualModel Sparse Layers Higher MiddleRank PairCounts SingularCounts TriangleCounts RankCounts
do
  lake env lean -R "$study" -o "$build/$module.olean" "$study/$module.lean"
done
lake env leanchecker -v PairCounts SingularCounts TriangleCounts RankCounts
```

All four new modules compiled and replayed against their imports with exit code zero.

```text
c9a92808c3b3797faca0438cf0c794034d5b116a36f37e574a79668a36674e72  PairCounts.lean
aadc26394a9d1283e3e0aeee5e2b418802438386f6c8ef2945682646c0e2d33b  SingularCounts.lean
8123c928d15c2c442c6f545888754dfbd1050615509ad3ec7017ebe2463b3278  TriangleCounts.lean
96be18f45913d06671f1058dac4c217c66d8adf971f18453dafe08280d8535ed  RankCounts.lean
7fff5db3d9b43a3eb28b781f5a45d14791920959ab55cdccfe74fc84b6cd2f81  rank_counts.rs
f4d66d1de38db88649c5293e2878b6d82e48f0ec6f6a5d3e1c87e8d4474cd9c5  MiddleRank.lean
8651101ff0022b8fae8b10225d6dbf0bec23d78719812084799e885c4b0dfb62  Higher.lean
```

<details>
<summary>Lean axiom reports for all 29 new theorems</summary>

```text
'ChebyshevLocal.tick_mul' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.tally_card' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.sum_box' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.count_ne' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.count_ratio' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.pair_counts' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.zero_product_count' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.product_count' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.sum_lines' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.eval_lines' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.conic_pack' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.conic_ratio' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.eval_dense' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.sum_dense' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.conic_boundary' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.singular_count' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.triangle_pack' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.corner_identity' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.line_identity' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.dense_triangle' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.low_identity' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.low_count' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.midRank_zero' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.rank_partition' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.singular_split' depends on axioms: [propext, Quot.sound]
'ChebyshevLocal.sum_rank' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.rank_distribution' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.odd_two' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.quadratic_frequencies' depends on axioms: [propext, Classical.choice, Quot.sound]
```

</details>
