# Diagonal mechanism for leading-`xR` cancellation

- **Date:** 2026-12-16
- **Status:** structural explanation at toy-quotient level; independent replay required
- **Scope:** public toy parameters only

Restrict the short-Weierstrass Semaev polynomial to the diagonal `u1=u2=u`:

```text
S3(u,u,x) = A(u)*x + B(u),
A(u) = -4*( u*(u^2+a) + b ),
B(u) = (u^2-a)^2 - 8*b*u.
```

For large target coordinate `x`, every diagonal root `u` of `T_N(u)=1` with
`A(u)=0` stops contributing an `x`-linear diagonal pole: the local value becomes
the constant `B(u)`. The corresponding curve-exceptional line is

```text
L_u:  b + u*(u^2+a) = 0.
```

If `B(u) ≠ 0`, the diagonal point is still a unit; only the growth in `x` is
lost. If `B(u)=0` as well, the point lies on the Semaev zero set and is already
excluded by the unit/unsuccessful-target hypothesis.

The rational `F_p`-roots for the earlier `N=8` modulus `F_1000003` are exactly
`u ∈ {0,±1}`:

```text
u= 1:  a+b+1 = 0,
u=-1:  a-b+1 = 0,
u= 0:  b = 0.
```

Dense reconstruction there matched the family: off-line controls had degree 55;
all sampled nonsingular points on `b=a+1` or `b=-a-1` dropped to 51; `b=0`
dropped to 52, with `(1,0)` at 50.

A split-modulus check used `p=191`, where `8 | p+1` and the rational roots are

```text
u ∈ {0, 1, 67, 124, 190} = {0, ±1, ±r, ±r^-1}.
```

The predicted interior-root lines also drop:

```text
u=0 (b=0):        degrees 50,52,52,52,52 for a=1..5
u=±1 lines:       mostly degree 51, with some lower special points
u=67 and u=124:   degree 52 for the tested nonsingular points on L_u
```

Off-line controls `(1,3),(5,7),(10,20),(50,60),(80,90)` stayed at degree 55.
Two additional controls `(2,5)` and `(120,130)` were not on any rational root
line but reconstructed at degree 54, indicating a further one-degree
lower-order cancellation layer beyond the leading diagonal mechanism. Controls
accidentally lying on root lines, such as `(0,1)` on `L_{-1}` and `(150,40)` on
`L_1`, dropped as predicted.

Subleading diagonal expansion (2026-12-18): put `w=u1+u2` and `v=u1-u2`. Then

```text
(u1-u2)^2 = v^2,
(u1+u2)(u1u2+a)+2b = w^3/4 + a*w + 2*b - (w/4)*v^2,
(u1u2-a)^2-4b(u1+u2) = B(u) + (a-u^2)*v^2/2 + v^4/16,   u=w/2.
```

There is no `O(v)` term. At a diagonal point `u`,

```text
S3 = C0(x) + C2(x)*v^2 + O(v^4),
C0(x) = -4*(u^3+a*u+b)*x + B(u),
C2(x) = x^2 + u*x + (a-u^2)/2.
```

The leading root lines are exactly `u^3+a*u+b=0`, where `C0` loses its linear
`x`-term. The next cancellation layer should come from `C2`/resultant
interactions rather than from `C0`. A first simple candidate, the quadratic
discriminant condition `2*a-3*u^2=0` for `C2`, was checked for the degree-54
off-line curves `(2,5)` and `(120,130)` and for degree-55 controls; it does not
separate them.

Resultant check (2026-12-19): for `Q=u^3+a*u+b ≠ 0`,

```text
Res_x(C0,C2) = 16*Q^2 * C2( B(u)/(4Q) ).
```

Evaluating this resultant at all rational diagonal roots for `p=191` did not
separate the degree-54 pair `(2,5),(120,130)` from degree-55 controls: it is
nonzero at every root for both. It can also vanish without a degree drop — for
`(a,b)=(0,100)` the `u=0` data have `B=0` and `C2(0)=a/2=0`, yet the
reconstruction remained degree 55. So `Res_x(C0,C2)` is not the degree-54
separator. The degree-54 phenomenon should be treated as modulus-specific or
lower-order until reproduced over a second split modulus.

For P-256, `a=-3` and `b ≠ 0`. The `u=±1` lines intersect at `b=±2`, both
singular (`4a^3+27b^2=0`), and `b=0` is false. So the explicit rational
diagonal factors do not certify a nonsingular P-256 exceptional curve by
themselves; a deployed curve still needs only a one-point nonzero evaluation to
certify fixed-curve nondegeneracy.
