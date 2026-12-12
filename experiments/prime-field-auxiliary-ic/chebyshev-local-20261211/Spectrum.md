# Exactly nine local dimensions

[Rank criterion](MiddleRank.lean) · [Spectrum theorem](Spectrum.lean) · [Independent checks](spectrum.rs)

Let $K$ be a field with $2\ne0$, set $P_0(T)=T$ and $P_{s+1}=2P_s^2-1$.
Fix any four $x_i$ in $K$ such that $P_s(x_i)=1$ and $x_i^2\ne1$.
The coordinates may repeat. In the centered variables $Y_i$ consider all
polynomials $g$ with $g(0)=0$. Define

$$
A_g=K[Y_0,Y_1,Y_2,Y_3]_{(Y_0,Y_1,Y_2,Y_3)}
  /(P_s(x_i+Y_i)-1\ (0\le i<4),\ g).
$$

For **each** such field, depth and point the set of attainable $K$-dimensions
is exactly $\{6,7,8,10,11,12,14,15,16\}$. [pcc:unverified]
There is no degree restriction on $g$. The statement is conditional on the point
existing. It makes no assertion for endpoints or characteristic two. The dimension
counts multiplicity at one point and implies no cryptographic performance result.

## From the coefficients to the dimension

Use the [linear classification](Sparse.md) if any linear coefficient is nonzero.
It gives 6, 7 or 8. When the linear part vanishes, use the
[higher-degree classification](Higher.md). With no square-free quadratic term
the result is 14, 15 or 16. Otherwise it is $14-\operatorname{rank}M$.
For pair coefficients $q_{ij}=[Y_iY_j]g$, set
$(a,b,c,d,e,f)=(q_{23},q_{13},q_{12},q_{03},q_{02},q_{01})$.
The matrix for multiplication from linear forms to square-free cubics is

$$
M=\begin{pmatrix}
0&a&b&c\\
a&0&d&e\\
b&d&0&f\\
c&e&f&0
\end{pmatrix},\qquad
\det M=(af-be-cd)^2-4(bd)(ce).
$$

Cubic rows are indexed by the missing variable. An edge $ij$ in this matrix
therefore corresponds to the coefficient on the complementary pair of variables.
A triangle means three indices whose three mutual matrix entries are nonzero.

| Test, in order, for nonzero quadratic part | Rank | Local dimension |
| --- | ---: | ---: |
| Determinant nonzero | 4 | 10 |
| Determinant zero and a triangle exists | 3 | 11 |
| Determinant zero and no triangle exists | 2 | 12 |

A nonzero edge gives an invertible two-by-two principal minor. A triangle
gives a three-by-three principal minor with determinant twice the product
of its edge weights, which is nonzero even in characteristic three.
Singularity gives the matching upper bound of three in the triangle case.

For the remaining singular matrices, simultaneously permute rows and columns
so $a\ne0$. Absence of triangles forces $bd=ce=0$. The determinant formula
then yields $af=be+cd$. These identities give

$$
aM=\begin{pmatrix}a&0\\0&a\\d&b\\e&c\end{pmatrix}
\begin{pmatrix}0&a&b&c\\a&0&d&e\end{pmatrix}.
$$

Thus the rank is at most two and the pivot minor gives equality. This explains
both gaps. Dimension nine would require a rank greater than four in the
quadratic case, and thirteen would require rank one. Neither value occurs
in the other cases.

## Witnesses at every admissible point

The variables in the table are centered at the chosen point. The last witness
is a nonzero polynomial whose image vanishes in the square-zero algebra.

| Dimension | Coupling | Lean declaration |
| ---: | --- | --- |
| 6 | $Y_0+Y_1+Y_2$ | realize_six |
| 7 | $Y_0+Y_1+Y_2Y_3$ | realize_seven |
| 8 | $Y_0$ | realize_eight |
| 10 | $Y_0Y_1+Y_2Y_3$ | realize_ten |
| 11 | $Y_0Y_3+Y_1Y_3+Y_2Y_3$ | realize_eleven |
| 12 | $Y_2Y_3$ | realize_twelve |
| 14 | $Y_1Y_2Y_3$ | realize_fourteen |
| 15 | $Y_0Y_1Y_2Y_3$ | realize_fifteen |
| 16 | $Y_0^2$ | realize_sixteen |

## Proof map

All names belong to `ChebyshevLocal`. The proof uses the local quotient
constructed in [the original lower bound](README.md), with its genuine
localization and unit factors.

| Step | Checked declarations |
| --- | --- |
| Identify the matrix and compute its determinant | `mid_rank`, `hollow_det` |
| Rank bounds from the determinant and principal minors | `singular_upper`, `edge_lower`, `triangle_lower` |
| Factor through two columns after a pivot permutation | `pivot_upper`, `by_edge` |
| Apply to the six coefficients | `matrix_symm`, `matrix_diag`, `matrix_edge`, `middle_criterion` |
| Exclude all dimensions outside the list | `higher_allowed`, `necessary` |
| Check witness exponents and transfer their dimensions | `bits_ext`, `realize_from_layers` and the nine rows above |
| Equivalence, explicit gaps and characteristic three | `spectrum`, `gaps`, `spectrum_three` |

## Finite-field checks

The Rust program constructs the four-by-four matrix by multiplying variable
masks by quadratic masks and identifying the missing variable. It compares
modular elimination against the determinant and triangle formula for all six
coefficients independently over each prime field. No discrepancies occurred in
1,905,564 vectors on either Rust 1.78.0 or 1.100.1. [pcc:unverified]

The local example uses $s=2$ and all $x_i=0$ over $\mathbb F_3$.
Here $0\mapsto -1\mapsto 1$ and $P_2(T)-1=8T^4-8T^2$ has quadratic
coefficient one modulo three. The Lean specialization checks the hypotheses
and the equivalence for arbitrary dimensions. Rust checks all nine witnesses
by reducing the full sixteen-dimensional multiplication matrices after
removing unit factors.

```text
F3 ranks 0..4 [1, 0, 116, 144, 468]
F5 ranks 0..4 [1, 0, 664, 2560, 12400]
F7 ranks 0..4 [1, 0, 1980, 15120, 100548]
F11 ranks 0..4 [1, 0, 8260, 154000, 1609300]
F3 depth 2 origin: all nine witnesses passed
```

## Reproduction

Use the [pinned Lake project](README.md#reproduction), Lean v4.35.0 and Mathlib
`56a005855ea17e0b0958f73ec801ae140b0a1679`. Set `MATHLIB_PROJECT` to that
project and run from the repository root.

```bash
set -eu
study="$PWD/experiments/prime-field-auxiliary-ic/chebyshev-local-20261211"
build=$(mktemp -d)
sha256sum "$study/MiddleRank.lean" "$study/Spectrum.lean" "$study/spectrum.rs"
rustc -O --edition 2021 -D warnings "$study/spectrum.rs" -o "$build/spectrum"
"$build/spectrum"
cd "$MATHLIB_PROJECT"
export LEAN_PATH="$build"
for module in LocalDimension Sharpness DualModel Sparse Layers Higher MiddleRank Spectrum
do
  lake env lean -R "$study" -o "$build/$module.olean" "$study/$module.lean"
done
lake env leanchecker -v MiddleRank
lake env leanchecker -v Spectrum
```

The two new modules compiled and replayed against their imports with exit code zero.

```text
f4d66d1de38db88649c5293e2878b6d82e48f0ec6f6a5d3e1c87e8d4474cd9c5  MiddleRank.lean
19556595fcec33327188d6d8bad71a66e600dd2912cdceaf99cf9a61cc23a112  Spectrum.lean
4f2af137e51630d3fb1e220ecbf76b135726ffab42fa18c1d1b96f001f8cfa61  spectrum.rs
```

<details>
<summary>Lean output for the 27 new theorems</summary>

```text
'ChebyshevLocal.mid_rank' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.hollow_det' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.singular_upper' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.edge_lower' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.triangle_lower' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.pivot_upper' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.by_edge' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.matrix_symm' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.matrix_diag' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.matrix_edge' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.middle_criterion' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.higher_allowed' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.bits_ext' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.necessary' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.realize_six' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.realize_seven' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.realize_eight' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.realize_from_layers' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.realize_ten' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.realize_eleven' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.realize_twelve' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.realize_fourteen' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.realize_fifteen' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.realize_sixteen' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.spectrum' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.gaps' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.spectrum_three' depends on axioms: [propext, Classical.choice, Quot.sound]
```

</details>
