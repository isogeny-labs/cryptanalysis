# Two independent divisibilities for the real Weil cubic

[pcc:unverified] Draft #2773. Let p be the P-224 field prime,
n the prime order in NIST SP 800-186, t=n−p−1 and m=p+1−t.
Use the q of #2768, a prime dividing m. The standard primes p
and n are external inputs. The Pocklington proof for q is in
#2768 commit 31736920f. The verifier imports neither a theta
marking nor the statistical observations of #2770.

## Divisor calculation

Use the same smoothness check and degree-eight divisor representation
as #2758, described in research/quartic_order_20261213/METHOD.md.
All the section-space identities there hold over the quadratic
extension. To select a point, remove the two distinct rational
roots of a monic fiber using the monic gcd with X^p−X. Write the
remaining monic quadratic as (X−u)²−r. Euler's criterion checks
that r is a nonsquare. Work in the basis 1,w with w²=r.
The two points are P=(u+w,y) and P'=(u−w,y), with w^p=−w.
Both are checked against the equation. For the rational second
contact Q, initialize A=P−Q and B=P'−Q. The operation flip(U,V)
represents −U−V, so flip(B,flip(A,0)) represents D=P−P'.
Multiplication tracks the sign of the prefix after each flip.
Triviality is invariant under the final sign.

## Implication of passing the checks

Write H(X)=∏(X−x_i) for the monic integral real Weil cubic of
the Jacobian J. Here x_i are the sums of conjugate Frobenius
eigenvalues of product p. Thus L(T)=T³ H(1/T+pT).
The base contact class C satisfies mC=0 and (m/q)C≠0, so
q divides #J(F_p)=H(p+1). Hence q divides H(t).

If D≠0 and nD=0 then D has order n. Frobenius F sends D to −D,
so −1 is an eigenvalue on J[n]. Its characteristic polynomial
evaluated at −1 is L(−1)=−H(−p−1). Therefore n divides H(t)
because t≡−p−1 modulo n. This argument uses the action of F,
not merely divisibility of the quadratic-extension group order.

The primes q and n are distinct. Each |x_i|≤2√p and √p<2^112.
The exact integer inequality

    |H(t)| ≤ (2√p + |t|)³ < (2^113 + |t|)³ < qn

forces H(t)=0. The replay also checks that replacing qn by n
alone would fail the size test. This proves divisibility of
L(T) by 1−tT+pT² when both order checks pass.

## Remaining ambiguity

After dividing by X−t, write H(t+Y)=Y(Y²+aY+b). To prove the
cube one must show a=b=0. Even the two group order congruences
together cannot force that. For example (X−t)(X−t−2)² gives
the same divisibilities and stays inside the real Weil interval.
It describes an alternative polynomial at the level of these
constraints, with no assertion that it belongs to the pinned curve.
An intermediate target is a second independent −1 eigenvector
modulo n. It would give n dividing b, and |b| may still exceed
n, so a further bound or congruence would be needed.
