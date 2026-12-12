# The local dimension when the linear part vanishes

[Coefficient calculation](Layers.lean) · [Classification](Higher.lean) · [Worked examples](HigherExamples.lean) · [Matrix tests](higher.rs)

Let $K$ be a field in which $2\ne0$. Define $P_0(T)=T$ and $P_{s+1}=2P_s^2-1$.
For $i=0,1,2,3$ choose $x_i$ with $P_s(x_i)=1$ and $x_i^2\ne1$.
The $x_i$ may repeat. In centered variables $Y_i$ take any polynomial $g$ with
$g(0)=0$. We compute the dimension over $K$ of

$$
A=K[Y_0,Y_1,Y_2,Y_3]_{(Y_0,Y_1,Y_2,Y_3)}
  /(P_s(x_i+Y_i)-1\ (0\le i<4),\ g).
$$

## Classification

Let $k$ be the number of nonzero linear coefficients of $g$.
Write $q,c,d$ for the square-free quadratic, cubic and quartic parts.
The polynomial can have any degree. Every term with a repeated variable
vanishes in the local square-zero model, including all terms above degree four.

| Condition | Dimension | Lean theorem |
| --- | --- | --- |
| $k\ge3$ | 6 | [linear_classification](Sparse.lean) |
| $k=2$ and the product of the two inactive variables has nonzero coefficient | 7 | linear_classification |
| Other $k>0$ | 8 | linear_classification |
| $k=0$, $q\ne0$ | $14-\operatorname{rank} M_q$ | [zero_linear_classification](Higher.lean) |
| $k=0$, $q=0$, $c\ne0$ | 14 | zero_linear_classification |
| $k=0$, $q=c=0$, $d\ne0$ | 15 | zero_linear_classification |
| $k=0$, $q=c=d=0$ | 16 | zero_linear_classification |

These formulas are for the actual localized quotient. [pcc:unverified]
They concern multiplicity at a single rational point. The endpoint and
characteristic assumptions keep the local membership equations equivalent to
squares. This classification gives no count of distinct points and implies
no cryptographic performance result.

## Multiplication by the quadratic part

Use the pair order $01,02,03,12,13,23$. Index the cubic basis by the variable
missing from each monomial. The map from linear forms to cubics is multiplication
by $q$ modulo the coordinate squares. In these bases it is

$$
M_q=\begin{pmatrix}
0&q_{23}&q_{13}&q_{12}\\
q_{23}&0&q_{03}&q_{02}\\
q_{13}&q_{03}&0&q_{01}\\
q_{12}&q_{02}&q_{01}&0
\end{pmatrix}.
$$

## Proof and Lean declarations

1. **Local reduction.** The [factorization](README.md) identifies each translated
   membership polynomial with $Y_i^2$ times a unit. The [dual-number model](Sparse.md)
   gives $\dim A$ as the nullity of multiplication by the image of $g$ in the
   sixteen-dimensional square-zero algebra. This uses `local_squares`,
   `translated_factor` and `box_rank`.
2. **Exact coefficients.** In `Layers.lean`, `bits` turns four Boolean flags into a
   multivariate exponent. Theorem `squarefree_coeff` identifies the corresponding
   nested dual-number selection with `MvPolynomial.coeff` by polynomial induction.
   On multiplying by $Y_i$, a selected term must include $i$, and the remaining
   exponent removes it. The supporting lemmas are `pick_zero`, `pick_add`,
   `pick_mul_inl`, `pick_eps` and `bits_zero`. Theorems `box_dim`, `layers_inj`
   and `layers_surj` justify the coordinate change. With zero constant and linear
   terms, `layer_coefficients` identifies the image of $g$ with $(0,0,q,c,d)$.
3. **Product.** For a multiplier with constant $a$, linear vector $b$ and quadratic
   vector $r$, `product_layers` gives the product in degrees two, three and four as
   $$(a q,\ a c+M_q b,\ a d+\textstyle\sum_i c_i b_i+
       \sum_{i<j}q_{ij}r_{\{0,1,2,3\}\setminus\{i,j\}}).$$
   The multiplier's higher terms give zero.
4. **Dimension of the image.** When $q\ne0$ or $c\ne0$, the quartic slot can be
   adjusted freely. For a nonzero $q_{ij}$ use its complementary quadratic.
   If $q=0$ use a variable corresponding to a nonzero $c_i$. Thus the image
   consists precisely of $(0,0,a q,a c+u,t)$ with $u\in\operatorname{im} M_q$
   and $a,t\in K$. The parameters are unique. For $q\ne0$ read $a$ from the
   quadratic slot. For $q=0$ the map $M_q$ is zero and $a$ is read from $a c$.
   This gives image dimension $2+\operatorname{rank} M_q$ in both cases.
   See `middle_zero`, `assemble_inj`, `produced`, `top_available`, `image_eq`
   and `main_rank`.
5. **Top degree.** If $q=c=0$, multiplication ignores all but the constant
   multiplier. Its image has dimension one for $d\ne0$ and zero otherwise.
   Theorems `residual_rank`, `nullity_sum` and `higher_nullity` convert the image
   dimensions to nullities. Theorem `zero_linear_classification` transfers the
   formula to the stated local quotient.

## Examples and independent checks

All four Lean examples use $s=3$ and $x=(0,2,5,0)$ over $\mathbb F_7$.
The common lemma `example_from_layers` applies the local reduction at these
coordinates. The quadratic example uses `complementary_rank` to check that the
middle map is a permutation of four coordinates.

| Coupling | Dimension | Declaration |
| --- | ---: | --- |
| $Y_0Y_1+Y_2Y_3$ | 10 | quadratic7 |
| $Y_1Y_2Y_3$ | 14 | cubic7 |
| $Y_0Y_1Y_2Y_3$ | 15 | quartic7 |
| $Y_0^2Y_1Y_2Y_3$ | 16 | repeated7 |

The Rust program forms all sixteen products by bit-mask multiplication
and uses elimination without normalizing pivots. Separately it builds
$M_q$ from the six weights and inserts vectors into a normalized basis.
It compares the resulting dimensions for every input. These checks exercise
the square-zero calculation, while Lean handles the localization.

Over $\mathbb F_3$ the test ranges over all $3^{11}$ inputs. Over
$\mathbb F_5$ and $\mathbb F_7$ it exhausts all five remaining coefficients
when $q=0$. For every nonzero quadratic vector it checks three tails,
the zero vector, the all-ones vector and the vector with entries $p-1$ through
$p-5$. The last two fields therefore sample higher terms for nonzero $q$.
Rust 1.78.0 and 1.100.1 agreed across 596,895 inputs with no discrepancies.
[pcc:unverified]

```text
F3 total=177147 dimensions 10..16 [113724, 34992, 28188, 0, 240, 2, 1]
F5 total=49997 dimensions 10..16 [37200, 7680, 1992, 0, 3120, 4, 1]
F7 total=369751 dimensions 10..16 [301644, 45360, 5940, 0, 16800, 6, 1]
```

## Reproduction

Use the [pinned Lake project](README.md#reproduction) with Lean v4.35.0 and
Mathlib `56a005855ea17e0b0958f73ec801ae140b0a1679`.
From the repository root with `MATHLIB_PROJECT` set to that project, run

```bash
set -eu
study="$PWD/experiments/prime-field-auxiliary-ic/chebyshev-local-20261211"
build=$(mktemp -d)
sha256sum "$study/Layers.lean" "$study/Higher.lean" "$study/HigherExamples.lean" "$study/higher.rs"
rustc -O --edition 2021 -D warnings "$study/higher.rs" -o "$build/higher"
"$build/higher"
cd "$MATHLIB_PROJECT"
lake exe cache get Mathlib.Algebra.DualNumber
export LEAN_PATH="$build"
for module in LocalDimension Sharpness DualModel Sparse Layers Higher HigherExamples
do
  lake env lean -R "$study" -o "$build/$module.olean" "$study/$module.lean"
done
for module in Layers Higher HigherExamples
do
  lake env leanchecker -v "$module"
done
```

All three new modules compiled and replayed against their imports with exit code zero.

```text
8a970f64354be63406c6babbbaaf1d8995019661dc02c1c1f12bb465ea9ab1e4  Layers.lean
8651101ff0022b8fae8b10225d6dbf0bec23d78719812084799e885c4b0dfb62  Higher.lean
034bd2eeb1a8ad5378691956f2187b026b0388ae74d865121b0e4eeb3572b558  HigherExamples.lean
ee62151bb51fda877b0121bd143cc799428417506df93be248018a25febf51bb  higher.rs
```

<details>
<summary>Lean output for the 27 new theorems</summary>

```text
'ChebyshevLocal.box_dim' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.layers_inj' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.layers_surj' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.product_layers' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.pick_zero' does not depend on any axioms
'ChebyshevLocal.pick_add' does not depend on any axioms
'ChebyshevLocal.pick_mul_inl' depends on axioms: [propext, Quot.sound]
'ChebyshevLocal.pick_eps' depends on axioms: [propext, Quot.sound]
'ChebyshevLocal.bits_zero' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.squarefree_coeff' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.layer_coefficients' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.middle_zero' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.assemble_inj' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.produced' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.top_available' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.image_eq' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.main_rank' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.residual_rank' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.nullity_sum' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.higher_nullity' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.zero_linear_classification' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.example_from_layers' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.complementary_rank' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.quadratic7' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.cubic7' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.quartic7' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.repeated7' depends on axioms: [propext, Classical.choice, Quot.sound]
```

</details>
