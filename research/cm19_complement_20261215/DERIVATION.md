# Complementary cubic on the inert sextic

Pre-execution candidate. The following deductions are conditional on the cited model identities and await the frozen native checks. [pcc:unverified]

This is a written argument for the specific smooth proper models over the field of seven elements. It relies on the [earlier model and push–pull identities](https://github.com/isogeny-labs/crypto/blob/dbe5280f038e00574179594cfd299f105bd84492/research/chained_cubic_coordinate_20261127/ACTUAL_CUBIC_MAP_PROOF_E.md). Neither independent signature nor Lean certification is asserted. [pcc:unverified]

## Recovering the coefficients without generic addition

Write D as Y² = FG and E as v² = u³ + 2u + 6, with

    F = W³ + W² + 3W + 1
    G = 6W³ + W² + 4W + 1
    p1 = (3W²+5,Y),  p2 = (1/W²,Y/W³)
    H3 = ((W³+5W²+W+3)/G, Y(2W³+W+2)/G²).

Let π be seventh-power Frobenius, w = π+2 and b = 1−w its dual. The relation π²+3π+7 = 0 gives wb = 5. Set K = [3]p2 − b H3 using the elliptic group law on proper maps. Write c = p2* and d = H3* for **pullbacks** here, with † denoting the principally polarized adjoint (pushforward). Functoriality of Picard duality gives δ = K* = 3c − dw. The prior identities c†c = 2, c†d = b, d†d = 3 and p1 push of d equal to identity imply

    c†δ = 6 − bw = 1,         p1 push of δ = −w,
    d†δ = 3w − 3w = 0,       δ†δ = 3c†δ − b d†δ = 3.

In particular K is nonconstant, and push after pull gives its degree three. It is separable in characteristic seven. This argument determines degree before fitting any coefficients. [pcc:unverified]

K changes sign under Y ↦ −Y. Its pole fibre is an invariant divisor of odd degree, hence contains a fixed point of this involution. The two infinities are exchanged. The only fixed points are the six simple roots of FG with Y = 0. Both cubics have no base-field root. Thus the fibre consists of exactly one closed degree-three orbit with multiplicity one. At roots of G, H3 is O while p2 is finite nonzero two-torsion. Tripling leaves that point unchanged. This forces the pole divisor to be the roots of F. [pcc:unverified]

Now u is invariant and v/Y invariant. Their only possible finite poles on the W-line occur at F. At nonpole Weierstrass points v vanishes by oddness. At each pole the orders in parameter Y of u and v are −2 and −3, so the denominators are F and F². Regularity at infinity bounds both numerator degrees by three. At infinity put η = Y/W³ with η² = 6. Frobenius negates H3 there, so K tends to [3](0,η) = (6,2η). These fix the leading coefficients. At the following rational points the group law gives the three remaining values of each numerator.

| (W,Y) | K | uF | vF²/Y |
|---|---|---:|---:|
| (0,1) | (5,1) | 5 | 1 |
| (1,3) | (3,2) | 4 | 3 |
| (−1,3) | (4,6) | 6 | 1 |

The invertible evaluation matrix at 0, 1, −1 for the residual quadratics now fixes the answer uniquely. Equalities on rational points alone would not justify this step without the pole and degree argument. [pcc:unverified]

    N = 6W³ + 5
    R = 2W³ + W² + 6W + 1
    K = (N/F, YR/F²)
    N³ + 2NF² + 6F³ = GR²
    N'F − NF' = (3W−1)R

## Charts and fibres

At F the parameter −u/v equals −NY/(GR), a unit times Y. The two limits at infinity are opposite points. The pulled-back invariant differential is (3W−1)dW/(2Y), whose poles from the linear factor cancel the two simple zeros of dW/Y at infinity. Its two simple zeros at (5,±2) give the complete tame ramification divisor. They map to (4,±1) with reversed sign. Here N−4F = 2(W−5)²(W−6), so discarding multiplicity changes the fibre. Translating K by (5,6) sends (0,1) to O without changing the induced Picard map. [pcc:unverified]

For Q = (x,y) rational on E, no such x equals 6 since the two points above it are conjugate and nonrational. Put U = monic(N−xF). R is a unit modulo U because a common zero would force y = 0 by the target identity, and the group of order eleven has no nontrivial two-torsion. Thus V = yF²/R mod U determines the full scheme fibre, including the doubled local condition. Let D_Q denote this effective divisor and D_F the pole fibre. Since div(F) = 2D_F − 3D∞, the class of D_Q − D_F equals that of D_Q + D_F − 3D∞. This justifies composing two cubics before the inert balanced reduction in the earlier proof. The identity fibre uses (F,0). [pcc:unverified]

## The two projections behave differently

Pulling a pair of elliptic points through δ preserves any scalar relation because c† is a left inverse. In contrast H3 push annihilates the entire image, so projecting through that cover destroys the relation's useful input. The reverse cross projection also vanishes. This distinguishes an actual recovery map from merely reaching the same target curve. [pcc:unverified]

For S(P,Q) = dP + δQ one has S†S = [3] on the product. Thus S has finite kernel, is onto by dimension and has degree nine since [3] on a surface has degree 81 and dual isogenies have equal degree. Its kernel lies in the product three-torsion. There S(P,Q) = d(P−wQ), and the p1 retraction makes d injective on group schemes. Hence the kernel is exactly the graph (wQ,Q) for Q in E[3]. The multiplier of w on the Weil pairing is its degree five, congruent to −1 modulo three. [pcc:unverified]

This geometric argument is separate from the finite table. On E[3], π² = −1 and π⁴ = 1. Thus a direct check of all geometric three-torsion needs the quartic extension. Neither the rational classes nor the quadratic residue arithmetic confirms that kernel by enumeration. No prime-field descent algorithm, cost comparison, independent verification or formalization is inferred.

## Independent geometric test by interpolation on the fibres

Use i² = −1 and z² = 2+i. The first quadratic is irreducible over F7, and the second is irreducible over F49 because the norm of 2+i equals 5, a nonsquare in F7. The CLI represents a field element by four coefficients on (1,i,z,iz). The 3-division polynomial is 3x⁴+5x²+2x+3. Direct tripling checks the selected points. Nine distinct points suffice because the characteristic is prime to three. The only point over F49 is O by the squared Frobenius identity. In particular no nonzero tested point is an image of either infinity. [pcc:unverified]

Write B and C for the actual degree-three fibres above P and Q of H3 and K respectively. Their pole fibres sum to the six Weierstrass points. The divisor of Y subtracts 3D∞ from this sum, so S(P,Q) is zero precisely when B+C is linearly equivalent to 3D∞. The Riemann–Roch space has dimension five (degree six, genus two), with basis 1,W,W²,W³,Y. A polynomial in W alone would require conjugate pairs, counting Weierstrass points twice. Each finite nonzero fibre has a single ordinate for each abscissa and no Weierstrass point. The O fibres are disjoint simple Weierstrass triples. Thus the polynomial possibility is excluded once the two monic fibre polynomials are distinct. [pcc:unverified]

Every other candidate is a scalar multiple of Y−A(W), deg A ≤ 3. For a map (N/D,YR/D²), impose AR = yD² modulo monic(N−xD) on the fibre at (x,y). At O impose AR = 0 modulo monic D. R is invertible in each quotient by the pole and two-torsion exclusions. The six linear equations in four coefficients have at most one solution since a difference is divisible by the least common multiple of two distinct monic cubics. Test rank explicitly. [pcc:unverified]

If both fibres meet above the same abscissa with opposite nonzero ordinates, the equations conflict. For coincident ordinates the congruences alone might miss multiplicity. Require in addition

    A² − H = λ U_B U_C,     λ ≠ 0.

Indeed Y+A is then a unit at each prescribed non-Weierstrass zero of Y−A. At the simple Weierstrass points use Y as uniformizer. The nonzero leading coefficient excludes loss of either pole at infinity. Conversely a function with exactly that zero divisor has this norm up to a nonzero constant, by taking the product with its conjugate. This gives a test for the kernel independent of the predicted endomorphism graph. The graph comparison is applied after the linear solve. [pcc:unverified]
