# When the local dimension is six

[Lean proof](Sharpness.lean) · [Lower bound and definitions](README.md) · [Arithmetic cross-check](sharpness.rs)

Let $K$ be a field with $2\ne0$, $P_0(T)=T$ and $P_{s+1}=2P_s^2-1$.
Fix four coordinates with $P_s(x_i)=1$ and $x_i^2\ne1$. They need not be distinct.
In centered variables $Y_i$, let $g$ be any polynomial vanishing at zero and
$a_i$ its coefficient of $Y_i$. Set

$$
A=K[Y_0,Y_1,Y_2,Y_3]_{(Y_0,Y_1,Y_2,Y_3)}
  /(P_s(x_i+Y_i)-1\ (0\le i<4),\ g).
$$

**Theorem.** The dimension of $A$ over $K$ is six precisely when at least three
of the four $a_i$ are nonzero. Otherwise the dimension is at least seven.
All higher terms of $g$ are unrestricted. [pcc:unverified]

The condition is invariant under permuting or rescaling the centered coordinates.
The theorem concerns the given four coordinate equations. At an endpoint the
unit-times-square description can fail. Characteristic two is excluded.
The dimension measures multiplicity at one point. There is no inference about
the number of distinct solutions, runtime or cryptographic performance.

## Proof

[PR #2602](https://github.com/isogeny-labs/cryptanalysis/pull/2602) identifies
the localized membership ideal with the coordinate squares, even after adding $g$.
Write $y_i$ for the image of $Y_i$. Project polynomials to their constant, four
linear and six mixed quadratic coefficients. Call this eleven-dimensional space $J$.
The projection of a multiple of $g$ depends only on the multiplier's constant
$c$ and linear coefficients $b_i$. It is given by

$$
L(c,b) = (0,\ (c a_i)_i,\ (c g_{ij}+a_j b_i+a_i b_j)_{i<j}),
$$

where $g_{ij}$ is the coefficient of $Y_iY_j$. The earlier proof gives a
surjection $A\to J/\operatorname{im}L$. Its target has dimension
$6+\dim\ker L$ by rank-nullity.

**The kernel criterion.** With three nonzero entries $a_i,a_j,a_k$, the linear
slots force $c=0$. The three pair equations force $2a_j a_k b_i=0$ by adding
the first two after multiplication by $a_k,a_j$ and subtracting $a_i$ times
the third. Thus $b_i=0$ and the equations involving $i$ give $b=0$.
With one or two nonzero entries, take $c=0$ and copy the vector $a$ into $b$,
negating just one nonzero entry. This is a nonzero kernel vector.
When all $a_i$ vanish use any nonzero $b$ with $c=0$.
This proves strictness in every case with fewer than three entries. [pcc:unverified]

**Why the projection suffices in the other cases.** Split $g=\sum_i Y_i u_i$
with $u_i(0)=a_i$. After permutation the first three $u_i$ are units at zero.
Write $a,b,c$ for $y_0u_0,y_1u_1,y_2u_2$, and put $d=y_3$, $t=u_3$.
All four elements $a,b,c,d$ square to zero and $a+b+c+dt=0$.
Squaring $c=-(a+b+dt)$ and multiplying by $d$ gives $2abd=0$.
Now $abd=0$, and multiplying the original relation by $ab,ad,bd$
gives $abc=acd=bcd=0$. Cancelling the three units kills every square-free
cubic in the original coordinates. Repeated indices already give zero.

A polynomial with zero projection therefore maps to zero in $A$. In detail,
write it as $\sum_i Y_i h_i$ where $h_i(0)=0$. Only the linear coefficients
of $h_i$ can contribute. Their matrix has zero symmetric sums off the
diagonal, and all diagonal terms multiply squares.
Every multiplier vector $(c,b)$ is realized by a polynomial, so subtracting
a suitable multiple of $g$ kills any polynomial projecting into $\operatorname{im}L$.

For a denominator $D$ with $D(0)\ne0$, put $v=1-D/D(0)$.
The polynomial $(1+v+v^2)/D(0)$ is an inverse in $A$ since $v^3=0$ there.
Hence the polynomial map onto $A$ is surjective, including all local fractions.
It descends to a surjection $J/\operatorname{im}L\to A$. This gives the
upper bound six and establishes finiteness in the equality case.
The Lean statement uses cardinal rank throughout.

## Lean proof map

All names are in `ChebyshevLocal`. The predicate `Wide` asks for three
pairwise distinct indices with nonzero linear coefficients.

| Step | Checked declarations |
| --- | --- |
| Polynomial splitting and identification of linear and pair coefficients | `split_poly`, `split_lin`, `split_pair` |
| Reordering, unit cancellation and vanishing cubics | `wide_perm`, `kill_unit`, `kill_three`, `cubic_zero`, `eval_cubics` |
| Local equations, units and projection kernel | `inc_zero`, `inc_sq`, `inc_unit`, `two_unit`, `reduce_pair`, `kill_jet_kernel`, `local_kill` |
| Kernel criterion and lower bound seven | `full_action`, `deficient_action`, `target_formula`, `strict_rank` |
| Realizing multipliers and descending through the projection | `low_surjective`, `reverse_kernel`, `clear_fraction`, `local_surjective` |
| Upper bound and final equivalence | `sharp_rank`, `chebyshev_sharp` |
| Depth three at $(0,2,5,0)$ over $\mathbb F_7$ | `sharp7`, `strict7` |

## Independent finite-field checks

For each prime the standalone Rust program enumerates every vector of four
linear coefficients. For every vector it tests zero higher part, each of the
eleven square-free monomials of degrees two through four separately, and
$p-1$ dense higher parts with coefficients cycling through the nonzero residues.
These choices cover every linear support and sample the higher parts.
The program forms the full multiplication matrix in the sixteen-dimensional
square-zero algebra, reduces it over the field and subtracts its rank from 16.
It checks the support counts separately. These tests concern the algebra after
removing units. In particular they require no distinct Chebyshev roots over the test field.

Both Rust versions agreed on all 54,352 cases. No counterexamples occurred.
For $Y_0+Y_1+Y_2+Y_3+Y_0Y_1$ the Lean proof gives dimension six.
For $Y_0+Y_1+Y_2Y_3$ the Lean proof gives at least seven and the matrix gives
exactly seven in the model. [pcc:unverified]

```text
F3 total=1134 dimensions 6..16 [672, 72, 376, 0, 0, 2, 6, 0, 4, 1, 1]
F5 total=10000 dimensions 6..16 [8192, 480, 1312, 0, 2, 2, 6, 0, 4, 1, 1]
F7 total=43218 dimensions 6..16 [38880, 1512, 2808, 0, 3, 3, 6, 0, 4, 1, 1]
```

## Reproduction

Use the [pinned project](README.md#reproduction) with Lean 4.35.0 and Mathlib
`56a005855ea17e0b0958f73ec801ae140b0a1679`. Start from the repository root.
The Rust check uses the standard library and ran on 1.78.0 and 1.100.1.

```bash
set -eu
study="$PWD/experiments/prime-field-auxiliary-ic/chebyshev-local-20261211"
build=$(mktemp -d)
sha256sum "$study/Sharpness.lean" "$study/sharpness.rs"
rustc --edition 2021 -D warnings "$study/sharpness.rs" -o "$build/sharpness"
"$build/sharpness"
cd "$MATHLIB_PROJECT"
export LEAN_PATH="$build"
lake env lean -R "$study" -o "$build/LocalDimension.olean" "$study/LocalDimension.lean"
lake env leanchecker --fresh LocalDimension
lake env lean -R "$study" -o "$build/Sharpness.olean" "$study/Sharpness.lean"
lake env leanchecker -v Sharpness
```

The fresh replay of `LocalDimension` and its imports exited zero.
The subsequent replay of `Sharpness` against its imports also exited zero.
The source hashes are

```text
8b5d27cdb3988202c57a1052e3d4a9894332acf908c128b60d3fda6e29bd2702  Sharpness.lean
9a7baa331b8631f38e96241986ee0e3c11d3c2a2d85ec369f9870f78861398ec  sharpness.rs
```

<details>
<summary>Lean output for all 27 new theorems</summary>

```text
'ChebyshevLocal.split_poly' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.split_lin' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.split_pair' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.wide_perm' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.kill_unit' does not depend on any axioms
'ChebyshevLocal.kill_three' depends on axioms: [propext, Quot.sound]
'ChebyshevLocal.cubic_zero' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.inc_zero' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.inc_sq' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.inc_unit' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.two_unit' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.eval_cubics' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.reduce_pair' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.kill_jet_kernel' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.full_action' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.deficient_action' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.target_formula' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.strict_rank' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.low_surjective' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.local_kill' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.reverse_kernel' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.clear_fraction' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.local_surjective' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.sharp_rank' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.chebyshev_sharp' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.sharp7' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.strict7' depends on axioms: [propext, Classical.choice, Quot.sound]
```

</details>
