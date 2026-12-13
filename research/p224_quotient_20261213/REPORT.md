# Intrinsic basis of cubed translates on the P-224 Jacobian

[pcc:unverified] Draft #2782. The 27 translates of the cubed
theta section indexed by the rational subgroup of #2774 span
dimension 19 on the original theta divisor and dimension 27 on
the Jacobian. The computation uses the contact sections in #2780.
No proposed theta reconstruction, elliptic marking or statistical
assumption enters the rank test.

## Why evaluation determinants work

Let H denote the canonical class. For D in the subgroup write
L=H−D, with the trivialization of L³ relative to 3H from #2780.
On ordered tuples of r distinct curve points with sum B evaluate
a basis of a degree r+2 bundle M having r sections. The evaluation
determinant vanishes precisely when M−B is effective. Scheme
theoretically this is the theta section by the determinant of
cohomology construction applied to
0 → M(−B) → M → M restricted to B → 0, since H¹(M)=0.
The determinant of the restriction contributes the fiber of M at
each point and the basis contributes a constant. Along collisions
there is the common diagonal factor from alternating evaluation.
After cubing, for M differing by D the fiber factors are identified
by the chosen cubic trivializations. Thus on distinct tuples these
are evaluations of cubed translates in common row coordinates up to
nonzero column constants. The translates are sections of the same
bundle by the theorem of the square and 3D=0.

## Pairs

Take r=2, M=L for D nonzero. The pair map B ↦ H−B lands on
theta by Riemann–Roch. The D=0 section restricts to zero.
With U_i=f^(3−i)g^i from #2780 the alternating tensor is

    U₀ ⊗ U₃ − 3 U₁ ⊗ U₂ + 3 U₂ ⊗ U₁ − U₃ ⊗ U₀.

It is the cube of the two-point determinant. All 26 tensors have
matrix rank four and are pairwise projectively distinct. In the
45-dimensional exterior square of plane cubics the first derivative
on the diagonal has rank 26. The verifier differentiates the second
variable in direction (F_y,−F_x) and reduces modulo the quartic.
Alternation kills the constant term and forces the next nonzero
order to be odd, so vanishing of the derivative gives order at least
three. The generic diagonal check suffices since the curve is smooth
and integral. The 26 tensors span the full 19-dimensional kernel.
The eight relations including the zero column are in restriction.txt.
This agrees with the restriction sequence, whose kernel is the
theta section times the eight-dimensional space of twice theta.

## Triples

For r=3 take M=L+R at the first frozen point R. Now h⁰(M)=3
for every D. The map B ↦ H+R−B dominates Pic² by Riemann–Roch.
For D nonzero extend f,g by a third section h. Let ℓ=Y−y_R Z.
The three quartics

    (V₀,V₁,V₂) = ℓ h (f²,fg,g²)

vanish on the residual line divisor after removing R. They satisfy
U₁V_i=U₀V_(i+1) on the curve. The verifier imposes the line
conditions by divisibility by F(X,y_R,1)/(X−x_R) and these two
identities by reduction modulo F. The solution space has dimension
three in every case. The displayed construction injects the
three-dimensional space of h into it, proving equality. Choosing
V₀ nonzero at R ensures h is outside the original pencil.

At each selected point use the row (ℓU₀,ℓU₁,V₀). Relative to
(f,g,h) this scales the row by ℓ f², so divide the determinant
cube by the product of U₀². The common factor is then the product
of ℓ³. The D=0 column uses (1,x,y) with that same common factor.
No selected point is a zero of ℓ or a required denominator.

The first twelve eligible points yielded 220 distinct index triples.
The 27 pivot rows retained in triples.txt have determinant

    9191108185325081751618084699590353714147865927762755526110745381085

modulo p by separate Bareiss elimination. A repeated row gives zero.
Consequently the translates are independent, and form a basis by
Riemann–Roch for a principally polarized abelian threefold.

## Scope and replay

This basis still has unknown relative translation scalars. Next
compute the action of the three generators, normalize a common
eigenline and verify descent before testing the descended divisor
for splitting. Full span alone does not establish splitting or
resolve the residual L-polynomial.

From suite run

    cargo test --release --lib quartic_order
    cargo run --release --example p224_restriction | diff - ../research/p224_quotient_20261213/restriction.txt
    cargo run --release --example p224_triples | diff - ../research/p224_quotient_20261213/triples.txt

The isolated release harness importing quartic_order passed 17 tests
and strict Clippy. Repeating the triple calculation gave identical
bytes. The determinant check verifies the retained matrix separately
from the rank calculation and shares the same evaluation data.
