# A pairing that preserves every zero position

[Product map](ProductSwap.lean) · [Six coefficients](SupportSwap.lean) · [Counts](SupportCounts.lean) · [Matrix tests](support_swap.rs)

The [two equal counts](JointRanks.md) admit an explicit pairing over **any**
field $K$ with $2\ne0$. On the six square-free quadratic coefficients the
map exchanges the following conditions.

* $P$ means multiplication by the coupling in the four-variable square-zero
  algebra has square zero.
* $D$ means the middle map from linear forms to square-free cubics is singular.

The constant and linear parts vanish. The cubic and quartic coefficients may
be fixed arbitrarily. The map fixes every input satisfying both tests or
neither, transposes the remaining inputs in pairs, and preserves the exact
set of nonzero coefficients. It commutes with common nonzero scalar
multiplication. [pcc:unverified]

In particular over a finite field, $P$ and $D$ have equal counts **on
each of the 64 supports**. One can also prescribe four coefficient values
as described below. These are algebraic counts with no cryptographic
performance claim.

## Formula and proof

Order the six coefficients by $01,02,03,12,13,23$, and set
$A=q_{23}q_{01}$, $B=q_{13}q_{02}$ and $C=q_{12}q_{03}$. By the
[operator test](SquareOperator.lean) and [middle rank criterion](MiddleRank.lean),

$$
P\iff A+B+C=0,\qquad
D\iff \Delta=(A-B-C)^2-4BC=0.
$$

Keep $B$ fixed. If both tests agree, return the original vector immediately.
Otherwise compute a new pair $(U,V)$ by the following rules.

| Case | $(U,V)$ |
| --- | --- |
| $B=0$ | $(-A,C)$ |
| $B\ne0$ and only $P$ holds | $(A^2/B,C^2/B)$ |
| $B\ne0$ and only $D$ holds | $((C-B-A)/2,(A-B-C)/2)$ |

For $B=0$, the tests read $A=-C$ and $A=C$. Negating $A$ interchanges
them. For $B\ne0$, call the second formula $F$ and the third $G$.
Substituting $C=-A-B$ gives $D(F(A,C))$ and $G(F(A,C))=(A,C)$.
Conversely $G$ always lands on $P$, and the identities

$$
(C-B-A)^2-4AB=\Delta,\qquad (A-B-C)^2-4BC=\Delta
$$

give $F(G(A,C))=(A,C)$ on $D$. To justify the explicit fixed-point branch,
on $P$ one also has

$$
2B(A^2/B+B+C^2/B)=\Delta.
$$

Thus $F$ carries the intersection into itself and sends inputs satisfying
only $P$ to inputs satisfying only $D$. Its inverse on $D$ has the converse
property. This argument includes characteristic three. It uses no selected
square roots, enumeration or arbitrary bijections.

### Lifting the products

Keep $q_{01},q_{02},q_{03},q_{13}$ unchanged. If $q_{01}\ne0$ replace
$q_{23}$ by $U/q_{01}$, otherwise leave it alone. Apply the same rule to
$q_{12}$ using $V$ and $q_{03}$. The forward formulas preserve the zero
status of $A,C$ individually. Their inverses therefore do too. In a
zero-product pair the lift leaves **both** entries unchanged, even when
exactly one vanishes. For nonzero products the unchanged denominator
recovers the original entry on the second application. The lift is thus
an involution of all six-vectors.

Scaling the input by $s\ne0$ scales each product by $s^2$ and the
discriminant by $s^4$, leaving the branch unchanged. Both product formulas
scale by $s^2$, and the lift divides by a coefficient scaled by $s$.
The output therefore scales by $s$.

## Lean proof map

The definitions use field arithmetic and decidable equality. All declarations
are in `ChebyshevLocal`.

| File | Main declarations |
| --- | --- |
| [ProductSwap](ProductSwap.lean) | `forward_properties`, `reverse_properties`, `switch_spec`, `switch_fixed`, `switch_scale` |
| [SupportSwap](SupportSwap.lean) | `swapSix`, `side_swap`, `swap_involutive`, `swap_support`, `swap_scale`, `swap_fixed`, `swap_three`, `swap_seven` |
| [SupportCounts](SupportCounts.lean) | `actual_tests` and `swap_operators` use the actual endomorphism and middle rank. `supportEquiv` works over infinite fields too. `restricted_counts` applies to any invariant predicate, with `support_counts` and `frozen_counts` as special cases. |

## Independent checks

Rust tests every six-vector over five fields. It builds the 16 by 16
multiplication matrix using monomial masks, squares it, and computes the
rank of the middle block by row elimination. The matrix tests run on both
members of each pair independently of the branch formulas. Cubic coefficients
are $(j+1)\bmod Q$ for missing variable $j$ and the quartic is encoded by
$Q-1$. In order nine the encoding $a+3b$ means $a+bi$ with $i^2=-1$ over
the field of order three.

Each run checks involutivity, both directions of exchange, the exact fixed
set, the four unchanged entries, equality of supports, and equivariance for
every nonzero scalar. All 64 supports occur over each field and each pair
of counts agrees. Rust 1.78.0 and 1.100.1 gave identical results for all
2,437,005 inputs with no failures. The last column counts two-element
orbits. [pcc:unverified]

```text
F3 vectors=729 supports=64 intersection=141 moved=240 pairs=120
F5 vectors=15625 supports=64 intersection=729 moved=4992 pairs=2496
F7 vectors=117649 supports=64 intersection=4789 moved=24624 pairs=12312
F9 vectors=531441 supports=64 intersection=9009 moved=101376 pairs=50688
F11 vectors=1771561 supports=64 intersection=9261 moved=306000 pairs=153000
```

## Reproduction

Use the [pinned project](README.md#reproduction) with Lean v4.35.0 and Mathlib
`56a005855ea17e0b0958f73ec801ae140b0a1679`. Set `MATHLIB_PROJECT` to its
absolute path and run from the repository root.

```bash
set -eu
study="$PWD/experiments/prime-field-auxiliary-ic/chebyshev-local-20261211"
build=$(mktemp -d)
cd "$study"
sha256sum ProductSwap.lean SupportSwap.lean SupportCounts.lean support_swap.rs JointRanks.lean SquareOperator.lean MiddleRank.lean
rustc -O --edition 2021 -D warnings support_swap.rs -o "$build/swap"
"$build/swap"
cd "$MATHLIB_PROJECT"
export LEAN_PATH="$build"
for module in LocalDimension Sharpness DualModel Sparse Layers Higher MiddleRank Spectrum \
    PairCounts SingularCounts TriangleCounts RankCounts Couplings WeightCounts LocalTotals DimensionCounts \
    SquareOperator ThirdRoots PlaneCounts JointRanks ProductSwap SupportSwap SupportCounts
do
  lake env lean -R "$study" -o "$build/$module.olean" "$study/$module.lean"
done
lake env leanchecker -v ProductSwap SupportSwap SupportCounts
cat > "$build/EvalSwap.lean" <<'LEAN'
import SupportCounts
open ChebyshevLocal
local instance : Fact (Nat.Prime 7) := ⟨by decide⟩
#eval List.ofFn (swapSix (![1,1,1,5,1,1] : Six (ZMod 7)))
#eval List.ofFn (swapSix (![1,1,1,4,1,1] : Six (ZMod 7)))
#eval List.ofFn (swapSix (![1,1,1,2,1,4] : Six (ZMod 7)))
LEAN
lake env lean "$build/EvalSwap.lean"
```

The three modules compiled and passed kernel replay against their imports.
The separate execution example returns a transposed pair and a fixed point
of the intersection over the field of order seven.

```text
[1, 1, 1, 4, 1, 1]
[1, 1, 1, 5, 1, 1]
[1, 1, 1, 2, 1, 4]
```

Source SHA-256 values follow.

```text
b1ad09c4dcc9529c26c975d76debe1d55dcb7357add07a84a916cf54d1520d49  ProductSwap.lean
4660c611f7493094db764df2cd930939dcdc9a88a79a3b0ca8ef0b0482203934  SupportSwap.lean
d19adb66bde52fa7fcab6cb4bb67e66c1fa3a2f3d254ef583c134d065a5c30bf  SupportCounts.lean
6b9c1249eb86de8f9cc3ac09b752e8b819160330a2579a31364f96cb7c2c4266  support_swap.rs
de1773841f0881253b4dd8b2e59a8adecdeaca9b15b14ded5d1ad68b8e9aadbf  JointRanks.lean
700c48671b1cb1b561139aa1913fe995d788a29869b3f14ff383422c88a7194f  SquareOperator.lean
f4d66d1de38db88649c5293e2878b6d82e48f0ec6f6a5d3e1c87e8d4474cd9c5  MiddleRank.lean
```

<details>
<summary>Lean axiom reports for all 26 new theorems</summary>

```text
'ChebyshevLocal.forward_properties' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.reverse_properties' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.forward_zeros' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.switch_spec' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.switch_fixed' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.switch_scale' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.change_spec' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.change_reset' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.overwrite_reset' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.overwrite_self' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.pivot_fixed' depends on axioms: [propext, Quot.sound]
'ChebyshevLocal.side_swap' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.swap_involutive' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.swap_support' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.change_scale' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.swap_scale' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.swap_tests' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.swap_fixed' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.swap_seven' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.swap_three' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.actual_tests' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.swap_operators' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.positions_swap' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.restricted_counts' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.support_counts' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.frozen_counts' depends on axioms: [propext, Classical.choice, Quot.sound]
```

</details>
