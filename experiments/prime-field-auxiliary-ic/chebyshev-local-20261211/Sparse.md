# Dimensions six, seven and eight at a Chebyshev fiber

[Local model](DualModel.lean) · [Classification](Sparse.lean) · [Matrix checks](sparse.rs)

Let $K$ be any field with $2\ne0$. Set $P_0(T)=T$ and
$P_{s+1}(T)=2P_s(T)^2-1$. Fix four $x_i$ with $P_s(x_i)=1$ and $x_i^2\ne1$.
Repeated values are allowed. In the centered coordinates $Y_i$ suppose $g(0)=0$
and at least one linear coefficient $a_i=[Y_i]g$ is nonzero.
There is no bound on the degree of $g$. The table gives the dimension over $K$ of

$$
A=K[Y_0,Y_1,Y_2,Y_3]_{(Y_0,Y_1,Y_2,Y_3)}
 /(P_s(x_i+Y_i)-1\ (0\le i<4),\ g).
$$

| Nonzero $a_i$ | Additional condition | Dimension |
| --- | --- | ---: |
| Three or four | Any higher terms | 6 |
| Exactly two | The coefficient of the product of the other two variables is nonzero | 7 |
| Exactly two | That coefficient is zero | 8 |
| Exactly one | Any higher terms | 8 |

The theorem `ChebyshevLocal.linear_classification` returns the cardinal-valued
rank of the actual local quotient in each case. [pcc:unverified]
These are multiplicities at one point. The classification excludes zero linear
part, endpoints and characteristic two. It gives no prediction about counts of
distinct solutions or cryptographic performance.

## Why the classification holds

The [local factorization](README.md) replaces the four membership equations
by $Y_i^2=0$ after translating and localizing. The [sharpness criterion](Sharpness.md)
handles three or four nonzero linear coefficients. For the remaining cases,
permute the coordinates so $a_0\ne0$ and $a_2=a_3=0$.

**Pass to a finite model.** Form the algebra $D$ by adjoining four successive
dual numbers to $K$, each new variable commuting with the earlier ones and
squaring to zero. Evaluation from the polynomial ring onto $D$ is surjective.
A polynomial with nonzero constant coefficient maps to a unit, since a dual
number is invertible whenever its constant component is. The square relations in
$A$ produce a map $F:D\to A$. Every local fraction lifts along $F$ by using
the inverse of its denominator in $D$.

The kernel of $F$ consists exactly of multiples of the image $w$ of $g$.
One inclusion follows from $g=0$ in $A$. Conversely, if a polynomial represents
zero locally, multiplying by some denominator with nonzero constant term puts
it in the polynomial ideal of the squares and $g$. Evaluate in $D$ and cancel
the denominator. Hence the dimension of $A$ equals the nullity of multiplication
by $w$ on $D$, by rank-nullity for this finite-dimensional endomorphism.
This argument also works when the linear part vanishes.

**Eliminate the active coordinate.** Write $D=B[Y_0]/(Y_0^2)$, where
$B=K[Y_1,Y_2,Y_3]/(Y_1^2,Y_2^2,Y_3^2)$ has dimension eight. Write
$w=u+Y_0 v$. The constant term of $v$ is $a_0$, so $v$ is a unit.
Multiplication by $w$ kills $r+Y_0 t$ precisely when
$ur=0$ and $ut+vr=0$. The second equation fixes $r=-v^{-1}ut$.
Thus projection onto $t$ identifies this kernel with the kernel of
multiplication by $u^2$ on $B$.

**Read the remaining coefficient.** Write $b=[Y_2Y_3]g$. In $B$,
the only surviving product in $u^2$ is

$$u^2=2a_1 b\,Y_1Y_2Y_3.$$

Indeed the product of any two terms of degree at least two repeats a variable.
Only the $Y_2Y_3$ term can multiply $Y_1$ without repetition.
The top monomial times an element depends only on its constant term.
When $a_1 b\ne0$, this multiplication has rank one and kernel dimension seven.
Otherwise the multiplication is zero and the kernel has dimension eight.
Terms containing $Y_0$ were allowed throughout, since only the invertibility
of $v$ entered the elimination.

## Proof map

All declarations use the namespace `ChebyshevLocal`. The theorem
`ordered_sparse` works for any permutation placing the pivot first and the two
inactive variables last. The predicate `Complementary` requires exactly two active
coefficients and the indicated nonzero mixed coefficient. The final theorem
chooses the permutation from the nonzero linear part.

| Stage | Checked Lean declarations |
| --- | --- |
| Dual-number dimension and generator maps | `dual_dim`, `ext_in`, `ext_eps`, `inl_sq`, `inl_mul_eps`, `cover` |
| Evaluation onto the model and lifting out of it | `ev_atom`, `ev_sq`, `ev_surj`, `ev_universal` |
| Reading coefficients and inverting denominators | `dual_fst`, `dual_snd`, `read_slots`, `ev_unit`, `ev_inverse` |
| Localization and the nullity formula | `divide_equation`, `mult_model`, `local_clear`, `local_fraction`, `via_local`, `box_rank` |
| Pivot and top monomial | `dual_kernel`, `cube_square`, `socle_mul`, `cube_dim`, `socle_kernel`, `sparse_rank` |
| Coordinate choice and classification | `order_pair`, `sparse_order`, `linear_classification`, `ordered_sparse` |
| Depth three over $\mathbb F_7$ | `at_point7`, `strict7_exact`, `single7_exact`, `paired7_exact` |

At $x=(0,2,5,0)$ over $\mathbb F_7$, the earlier example $Y_0+Y_1+Y_2Y_3$
has dimension exactly seven. Both $Y_0+Y_2Y_3+Y_0Y_1Y_3$ and
$Y_0+Y_1+Y_1Y_2+Y_1Y_2Y_3$ have dimension eight.
The [earlier example](Sharpness.md) with all four linear terms has dimension six.
[pcc:unverified]

## Independent finite-field checks

The standalone Rust check multiplies by all sixteen basis monomials and reduces
the products over the prime field. It tests every linear coefficient vector with
one or two active entries. For each inactive pair it tests every possible
coefficient on that pair, first alone and then with $p-1$ deterministic dense
choices for the remaining square-free quadratic, cubic and quartic terms.
For one active entry there are three choices of inactive pair, so some inputs
repeat. The totals count test cases. The code also checks the number of results
in each dimension separately for each support mask. Higher parts are sampled
and the finite-field tests concern only the square-zero model.

Rust 1.78.0 and 1.100.1 agreed on all 18,144 cases. Neither run found a discrepancy.
[pcc:unverified]

```text
F3 dim7=144 dim8=288 total=432
F5 dim7=1920 dim8=1680 total=3600
F7 dim7=9072 dim8=5040 total=14112
```

## Reproduction

Use [the pinned Lake project](README.md#reproduction) with Lean v4.35.0 and Mathlib
`56a005855ea17e0b0958f73ec801ae140b0a1679`. From the repository root, set
`MATHLIB_PROJECT` to that project's path.

```bash
set -eu
study="$PWD/experiments/prime-field-auxiliary-ic/chebyshev-local-20261211"
build=$(mktemp -d)
sha256sum "$study/DualModel.lean" "$study/Sparse.lean" "$study/sparse.rs"
rustc --edition 2021 -D warnings "$study/sparse.rs" -o "$build/sparse"
"$build/sparse"
cd "$MATHLIB_PROJECT"
lake exe cache get Mathlib.Algebra.DualNumber
export LEAN_PATH="$build"
for module in LocalDimension Sharpness DualModel Sparse
do
  lake env lean -R "$study" -o "$build/$module.olean" "$study/$module.lean"
done
lake env leanchecker -v DualModel
lake env leanchecker -v Sparse
```

The new modules compiled and replayed against their imports with exit code zero.
The two imported local modules are the files from merged PRs #2602 and #2603.

```text
77462fd43365d4a5f38eb7c3d16568bff39ef338d8d6e16fcb35e229568a61bf  DualModel.lean
3570daf77d90161151308d9d2c6432bd84e22cb1e46c52216fd3763c25b62fef  Sparse.lean
a609bdb7bcace240c44591f9740dd1c07ca9fda178bc36c40f999e5987f5f5da  sparse.rs
```

<details>
<summary>Lean output for all 35 new theorems</summary>

```text
'ChebyshevLocal.dual_dim' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.ext_in' depends on axioms: [propext, Quot.sound]
'ChebyshevLocal.ext_eps' depends on axioms: [propext, Quot.sound]
'ChebyshevLocal.inl_sq' depends on axioms: [propext, Quot.sound]
'ChebyshevLocal.inl_mul_eps' depends on axioms: [propext, Quot.sound]
'ChebyshevLocal.cover' depends on axioms: [propext, Quot.sound]
'ChebyshevLocal.ev_atom' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.ev_sq' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.ev_surj' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.ev_universal' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.dual_fst' depends on axioms: [propext, Quot.sound]
'ChebyshevLocal.dual_snd' depends on axioms: [propext, Quot.sound]
'ChebyshevLocal.read_slots' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.ev_unit' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.divide_equation' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.mult_model' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.local_clear' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.local_fraction' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.ev_inverse' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.via_local' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.box_rank' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.dual_kernel' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.cube_square' depends on axioms: [propext, Quot.sound]
'ChebyshevLocal.socle_mul' depends on axioms: [propext, Quot.sound]
'ChebyshevLocal.cube_dim' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.socle_kernel' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.sparse_rank' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.order_pair' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.sparse_order' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.linear_classification' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.ordered_sparse' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.at_point7' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.strict7_exact' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.single7_exact' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.paired7_exact' depends on axioms: [propext, Classical.choice, Quot.sound]
```

</details>
