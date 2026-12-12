# Diagonal torus orbits of the six quadratic coefficients

[Classification](DiagonalAction.lean) · [Invariants](DiagonalInvariants.lean) · [Full support](FullOrbits.lean) · [Checks](diagonal_orbits.rs)

Let $K$ be any field. Write the square-free quadratic coefficients in order
$01,02,03,12,13,23$. The group $(K^\times)^5$ acts by changing variables
$Y_i\mapsto v_i Y_i$ and multiplying the polynomial by $u$. Thus
$q'_{ij}=u v_i v_j q_{ij}$. Set

$$
(A,B,C)=(q_{23}q_{01},q_{13}q_{02},q_{12}q_{03}).
$$

**Orbit criterion.** Two vectors are in the same orbit exactly when their
nonzero positions agree and $(A',B',C')=t(A,B,C)$ for some $t\ne0$.
The statement includes every partial support and the zero vector.
If all three products vanish, support alone determines the orbit.
On full support the pair $(A/B,C/B)$ indexes the orbits bijectively.
Over a field of order $Q$ there are $(Q-1)^2$ full-support orbits with
$(Q-1)^4$ vectors each. [pcc:unverified]

For example, over $\mathbb F_9$ there are 64 full-support orbits with
4,096 vectors each. The total of 190 orbits on all supports was obtained
by enumeration below. The classification and full-support counts apply
also in characteristic two. The rank and involution results below use the
odd-characteristic setting of the preceding local calculations.

## Constructing the rescaling

Every edge multiplier is nonzero, and each opposite pair of multipliers has
product $t=u^2v_0v_1v_2v_3$. This gives necessity. For sufficiency, fix any
nonzero $t$ witnessing the product relation. When both triples vanish
one can take $t=1$.

Start with one opposite pair $x,y$ and its target $x',y'$. The goal is
$x'=a x$ and $y'=(t/a)y$. The support condition and $y'x'=t yx$
give three cases.

| Source pair | Choose $a$ | Reason |
| --- | --- | --- |
| $x\ne0$ | $x'/x$ | The product relation determines $y'$, including $y=0$. |
| $x=0$ and $y\ne0$ | $t/(y'/y)$ | This gives the required multiplier on $y$. |
| $x=y=0$ | $1$ | Both target entries vanish. |

Apply this rule to the three pairs, starting each with the edge incident
to vertex zero. The required multipliers are then
$(a,b,c,t/c,t/b,t/a)$. Choose

$$
u=abc/t,\qquad (v_0,v_1,v_2,v_3)=(1,a/u,b/u,c/u).
$$

For example $u v_1v_2=ab/u=t/c$. All six multipliers follow by
cancellation in $K^\times$. No square root is needed.

## Why the full-support count follows

For any two labels $R,S\in K^\times$, choose the four nonzero entries
$q_{01},q_{02},q_{03},q_{13}$ freely. They determine $B=q_{13}q_{02}$.
The last two entries must be

$$
q_{12}=SB/q_{03},\qquad q_{23}=RB/q_{01}.
$$

This gives every vector with ratios $(R,S)$ exactly once. By the orbit
criterion it parametrizes exactly one orbit. The Lean equivalences identify
the quotient with two units and each orbit with four units. These counts
respect the redundancy among the five original scale parameters.

## Operator invariants and the involution

When $2\ne0$, the [middle rank criterion](Spectrum.md) depends on the
zero vector, the support triangles, and the vanishing of
$(A-B-C)^2-4BC$. The action preserves the first two tests and multiplies
the discriminant by $t^2$. The [squared multiplication test](JointRanks.md)
uses $A+B+C$, which scales by $t$. Thus both the actual middle rank and
the vanishing of squared multiplication are constant on each orbit. For
the latter test the constant and linear parts are zero, and cubic and
quartic terms can be fixed arbitrarily.

The [support-preserving involution](SupportSwap.md) commutes with the action.
Its product map scales by $t$. In lifting one product, write the two edge
multipliers as $a,b$ with $ab=t$. For a nonzero denominator $y$, replacing
a product by $U$ changes the first entry to $U/y$. After rescaling the
same replacement gives $tU/(by)=a(U/y)$. For $y=0$ both lifts leave the
first entry unchanged. This handles every support.

## Lean proof map

The declarations are in `ChebyshevLocal`.

| Source | Checked results |
| --- | --- |
| [DiagonalAction](DiagonalAction.lean) | `rescale_one`, `rescale_mul` and `related_equivalence` give the action and orbit relation. `rescale_zeros` and `rescale_prods` give necessity. `pair_fill`, `star_weights` and `orbit_iff` give the constructive converse. |
| [DiagonalInvariants](DiagonalInvariants.lean) | `discriminant_scale`, `same_triangle`, `rank_rescale`, `square_rescale` and `swap_rescale` connect the rescaling to the operator tests and involution. |
| [FullOrbits](FullOrbits.lean) | `recover_ratios`, `recover_free` and `recover_self` check reconstruction. `ratio_criterion`, `orbitLabels` and `orbitParameters` give the two bijections. `full_count` and `full_size` compute their cardinalities. |

## Exhaustive orbit generation

The Rust check takes the first unseen vector and applies all $(Q-1)^5$
tuples of scales directly. It marks every image and rejects overlaps
between different generated orbits. For each image it compares support
and the triple normalized by its first nonzero entry, retaining the zero
triple when all products vanish. Different representatives must have
different labels. The program separately checks both full-support counts.

For each new vector it constructs the middle block by monomial masks,
computes rank by elimination, and multiplies the polynomial by itself in
the square-zero algebra. Since squared multiplication is multiplication
by this square, the polynomial test is equivalent to testing the operator
on one. Cubic coefficients are $(j+1)\bmod Q$ for missing variable $j$,
and the quartic is encoded by $Q-1$. Order nine uses $a+3b$ for $a+bi$
with $i^2=-1$ over the field of order three. In odd characteristic the
program checks that the involution commutes with every scale tuple on each
representative. Characteristic two is an additional control for the orbit
criterion and counts.

All 64 supports occurred in every field. Both Rust 1.78.0 and 1.100.1
checked 665,508 vectors and 7,456,704 applications of the action per run,
with zero mismatches. The seven entries in each row give orbit counts by
number of nonzero coefficients from zero through six. [pcc:unverified]

```text
F2 vectors=64 orbits=64 by_support_size=[1, 6, 15, 20, 15, 6, 1] actions=64
F3 vectors=729 orbits=76 by_support_size=[1, 6, 15, 20, 18, 12, 4] actions=2432
F5 vectors=15625 orbits=106 by_support_size=[1, 6, 15, 20, 24, 24, 16] actions=108544
F7 vectors=117649 orbits=144 by_support_size=[1, 6, 15, 20, 30, 36, 36] actions=1119744
F9 vectors=531441 orbits=190 by_support_size=[1, 6, 15, 20, 36, 48, 64] actions=6225920
```

These results describe algebraic equivalence of coefficients. They imply
no cryptographic performance claim.

## Reproduction

Use the [pinned Lake project](README.md#reproduction), Lean v4.35.0 and Mathlib
`56a005855ea17e0b0958f73ec801ae140b0a1679`. Set `MATHLIB_PROJECT` to its
absolute path and run from the repository root.

```bash
set -eu
study="$PWD/experiments/prime-field-auxiliary-ic/chebyshev-local-20261211"
build=$(mktemp -d)
cd "$study"
sha256sum DiagonalAction.lean DiagonalInvariants.lean FullOrbits.lean diagonal_orbits.rs SupportSwap.lean ProductSwap.lean MiddleRank.lean SquareOperator.lean
rustc -O --edition 2021 -D warnings diagonal_orbits.rs -o "$build/orbits"
"$build/orbits"
cd "$MATHLIB_PROJECT"
export LEAN_PATH="$build"
for module in LocalDimension Sharpness DualModel Sparse Layers Higher MiddleRank Spectrum \
    PairCounts SingularCounts TriangleCounts RankCounts Couplings WeightCounts LocalTotals DimensionCounts \
    SquareOperator ThirdRoots PlaneCounts JointRanks ProductSwap SupportSwap SupportCounts \
    DiagonalAction DiagonalInvariants FullOrbits
do
  lake env lean -R "$study" -o "$build/$module.olean" "$study/$module.lean"
done
lake env leanchecker -v DiagonalAction DiagonalInvariants FullOrbits
```

All three new modules compiled and passed kernel replay against their imports.
Source SHA-256 values follow.

```text
11e440f5f586d411f08d707bd9828c6d34df853a5b7adae6b5c884105227316e  DiagonalAction.lean
1b8e3f5e37c1fd5ebf531128d251e3ca3351b6c9a3c61e1c01049c5267dc801b  DiagonalInvariants.lean
f4ffaa5f3cda8c6486f0b140aa6c48075e24916e551b6dd66a898548565c3ea6  FullOrbits.lean
6ac16a9a4aef6b05af3579f75a24b6cfedaef5555bc4dd9b4e2de98fb8221b2e  diagonal_orbits.rs
4660c611f7493094db764df2cd930939dcdc9a88a79a3b0ca8ef0b0482203934  SupportSwap.lean
b1ad09c4dcc9529c26c975d76debe1d55dcb7357add07a84a916cf54d1520d49  ProductSwap.lean
f4d66d1de38db88649c5293e2878b6d82e48f0ec6f6a5d3e1c87e8d4474cd9c5  MiddleRank.lean
700c48671b1cb1b561139aa1913fe995d788a29869b3f14ff383422c88a7194f  SquareOperator.lean
```

<details>
<summary>Lean axiom reports for 24 theorems and three orbit definitions</summary>

```text
'ChebyshevLocal.rescale_one' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.rescale_mul' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.related_equivalence' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.rescale_zeros' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.rescale_prods' depends on axioms: [propext, Quot.sound]
'ChebyshevLocal.pair_fill' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.star_weights' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.orbit_iff' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.common_pairs' depends on axioms: [propext, Quot.sound]
'ChebyshevLocal.side_rescale' depends on axioms: [propext, Quot.sound]
'ChebyshevLocal.pivot_rescale' depends on axioms: [propext, Quot.sound]
'ChebyshevLocal.discriminant_scale' depends on axioms: [propext, Quot.sound]
'ChebyshevLocal.same_triangle' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.rank_rescale' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.square_rescale' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.first_rescale' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.overwrite_rescale' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.swap_rescale' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.orbitSetoid' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.orbitLabels' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.orbitParameters' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.recover_ratios' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.recover_free' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.recover_self' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.ratio_criterion' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.full_count' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.full_size' depends on axioms: [propext, Classical.choice, Quot.sound]
```

</details>
