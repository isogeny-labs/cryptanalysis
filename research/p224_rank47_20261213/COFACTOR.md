# Why collecting the other small divisors alone cannot settle multiplicity

[pcc:unverified] PR #2777. This is a post-protocol limitation test.
Keep the notation of #2773 with q the large prime of #2768. Set

    h = m/q = 151806594642716904950745833817879
    t' = t + 2h
    H_alt(X) = (X−t)(X−t')².

The test even_the_full_small_cofactor_allows_another_trace checks
that both traces are negative, distinct, odd and strictly within
the Weil interval. The real cubic is different from (X−t)³.
The original trace still supplies the q and n divisibilities.
For each trace u, the quantity p+1−u is a multiple of h.
Consequently both traces are congruent to t modulo 2h, and in
H_alt(t+Y)=Y(Y²+aY+b), the coefficients are a=−4h, b=4h².
Even divisibility of a by 2h and b by (2h)² would not determine
the polynomial.

There is also a group-level interpretation. For each trace, the
ordinary elliptic isogeny class exists by the ordinary case of
Waterhouse's classification over prime fields. Each class has a
cyclic representative. Indeed one may take a curve with endomorphism
ring Z[F] by the ordinary endomorphism-ring theorem. If all ℓ-torsion
were rational for a prime ℓ≠p then F−1 would factor through [ℓ],
impossible since (F−1)/ℓ does not belong to Z[F] in the basis 1,F.
Neither group order is divisible by p here. Thus the elliptic product
for H_alt can contain (Z/hZ)³. Its odd traces also give the required
quadratic relation on 2-torsion by Cayley–Hamilton.

This does not exhibit another Jacobian for the pinned equation or
reproduce the actual sampled divisors. It limits what one can prove
from the subgroup inclusions and bitangent congruence alone. It gives
no reason to discard the frozen statistical evidence of #2770.
A stronger deterministic argument must use additional information,
such as the large-prime dimension or independent trace identities.
