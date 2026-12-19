# Generic top-socle nonvanishing for the weighted Chebyshev quotient

- **Date:** 2026-12-13
- **Status:** proof sketch at toy-quotient level; independent replay required
- **Scope:** public toy parameters only; no production-key or third-party target

## Statement

Let `N` be even and let

```text
B_N = F[u]/(H_N(u)),   H_N(u) = T_N(u) - 1 monic,   deg H_N = N,
A_N = B_N ⊗ B_N = F[u1,u2]/(H_N(u1),H_N(u2)).
```

Write `lambda_N` for the coefficient of `u^(N-1)` in the canonical normal form
of an element of `B_N`, and `Lambda_N = lambda_N ⊗ lambda_N` on `A_N`. For the
short-Weierstrass Semaev polynomial `S3(u1,u2,xR;a,b)`, the top coefficient of
`S3^-1` is nonzero for generic `(a,b,xR)` whenever `S3` is a unit.

Equivalently, the adjugate minor giving the `u1^(N-1)*u2^(N-1)` coefficient of
`S3^-1` is not the zero polynomial on the Semaev parameter space.

## Proof idea

Expand `S3` by descending powers of the curve coefficient `a`:

```text
S3 = a^2 + a*L + M,
L = -2*( u1*u2 + xR*(u1+u2) ),
```

where `M` is independent of `a`. Put `t = 1/a` and work in `A_N((t))`:

```text
S3 = t^-2 * (1 + L*t + M*t^2),
S3^-1 = t^2 * sum_{k>=0} (-1)^k * (L*t + M*t^2)^k.
```

Because canonical powers `u^e` with `e < N` are already reduced in `B_N`,
`lambda_N(u^e)=0` for `e < N-1` and `lambda_N(u^(N-1))=1`.

Every monomial in `L^k` has coordinate exponents `e1,e2 <= k`. Hence for
`k < N-1`, every summand has `e1 < N-1` or `e2 < N-1`, so
`Lambda_N(L^k)=0`. Terms containing `M` only increase the `t`-order.

For `k = N-1`, the only way to reach `(e1,e2)=(N-1,N-1)` is to choose the
`u1*u2` part of `L` in all `N-1` factors. Any choice containing `xR*u1` or
`xR*u2` lowers one coordinate below `N-1` and cannot raise it above `N-1`, so
its `Lambda_N` value is zero. Therefore

```text
Lambda_N(L^(N-1)) = (-2)^(N-1).
```

For even `N`, the coefficient of `t^(N+1)` in `Lambda_N(S3^-1)` is

```text
(-1)^(N-1) * Lambda_N(L^(N-1)) = 2^(N-1)  != 0
```

in characteristic different from `2`. Thus `Lambda_N(S3^-1)` is a nonzero
formal Laurent series, so the corresponding adjugate minor is not identically
zero on the Semaev parameter space.

## Degree and exceptional-locus consequence

The multiplication-by-`S3` matrix on `A_N` has size `N^2` and entries linear in
`(a,b,xR)`. By adjugate inversion, every inverse coefficient has numerator of
degree at most `N^2-1` and denominator dividing the determinant/resultant of
degree at most `N^2` in `(a,b,xR)`. The zero locus of the top coefficient is
therefore a proper algebraic hypersurface of degree `O(N^2)`.

Over `F_p`, Schwartz--Zippel bounds the exceptional triples by `O(N^2 p^2)`.
At the intended scale `N ~ r^(1/3) << p ~ r`, this is `o(p^3)`. Rare
exceptional targets can be screened or handled by the generic baseline; for
all remaining unsuccessful targets the canonical inverse retains the
`2N-2` top degree, forcing certificate degree at least `2N+2`.

## Fixed-curve nondegeneracy

Let `Phi_N(a,b,x)` be the reduced numerator of the top coefficient, written as

```text
Phi_N(a,b,x) = sum_{i=0}^{d_x} c_i(a,b) x^i.
```

The descending-`a` proof shows `Phi_N` is not the zero polynomial, so at least
one coefficient `c_j(a,b)` is nonzero. Define the curve-exceptional set

```text
C_N = V(c_0,...,c_{d_x}) ⊂ V(c_j).
```

It is a proper Zariski-closed subset of the `(a,b)` plane. For every fixed
curve `(a,b) notin C_N`, `Phi_N(a,b,x)` is a nonzero univariate polynomial of
degree at most `d_x = O(N^2)`, hence has at most `O(N^2)` exceptional target
coordinates. A deployed curve can be certified outside `C_N` by one successful
nonzero evaluation of the top coefficient at a random unit `x`.

For `N = 4`, the reduced residue numerator and denominator both have
`x`-degree 15, with leading-coefficient ratio

```text
lc_x(num)/lc_x(den) = 1/(8*b^2).
```

Thus for `N = 4` the sufficient fixed-curve nondegeneracy condition from the
leading coefficient is simply `b != 0`; in particular the `a = 0` family is
covered by this coefficient whenever `b != 0`. Smaller coefficients remain
available if `b = 0`.

Rational-reconstruction addendum (2026-12-15): over `F_1000003`, the `N = 4`
constant limit matched `1/(8*b^2)` for `(a,b) = (6377,5661)`, `(123,456)`,
`(5,7)`, and `(0,100)`. For `N = 8`, equal-degree rational reconstruction found
generic `x`-degree `55`; the curves `(123,456)`, `(5,7)`, `(1000,2000)`,
`(0,100)`, and `(12345,6789)` had finite nonzero constant limits, while
`(2,3)` and `(10,11)` reconstructed with lower degree `51`, i.e. leading
`x`-coefficient cancellation. No simple `1/(2^alpha*b^beta)` law fit the
`N = 8` constants. The general fixed-curve argument should therefore use the
coefficient-existence lemma `C_N` plus one-evaluation certification, not a
guessed closed form.

## Single-target randomization

A fixed ECDLP target `R` need not be solved at its original `x`-coordinate.
For random `t mod r`, test the randomized target `R(t) = R + t*P`; recovering
`R(t) = x(t)*P` recovers `R = (x(t)-t)*P`. The point `R(t)` is uniform in the
subgroup generated by `P`, so its `x`-coordinate is uniform up to the usual
at-most-two points per `x`. For every fixed curve outside the curve-exceptional
locus, the univariate exceptional polynomial in `xR` has degree `O(N^2)`, hence
at most `O(N^2)` roots unless it is identically zero. Therefore a randomized
target shift lands on the exceptional locus with probability `O(N^2/p)`, and
expected `1+o(1)` shifts avoid it at `N ~ r^(1/3) << p`.

Toy control for the previously found `N=4`, `p=10007` zero case
`(a,b,xR)=(6377,5661,3046)`: the top coefficient was zero at the base target,
but among shifted coordinates `xR+c` for `c=1..199` there were no further
zeros. For three fixed curves, 500 random `xR` samples produced at most one
top-coefficient zero. This is consistent with a codimension-one exceptional
hypersurface and with random target shifts escaping it.

## Checks reproduced in-session

For `N = 2,4,8,16`, direct quotient computations gave

```text
Lambda_N(L^k) = 0            for k < N-1,
Lambda_N(L^(N-1)) = (-2)^(N-1).
```

The `N = 4` residue numerator previously computed is consistent with this
generic statement: top-coefficient zeros occur only on a codimension-one
exceptional locus, not universally. The reduced `N = 4` leading-`x` ratio was
computed as `1/(8*b^2)`.

## Boundary

This does not prove a cube-root algorithm and does not prove a full
impossibility theorem for all auxiliary-torus solvers. It sharpens the
natural weighted-tower XL obstruction to a generic `2N+2` certificate-degree
lower bound outside an asymptotically negligible exceptional hypersurface,
with fixed-curve certification and standard target randomization supplying the
single-target escape.
