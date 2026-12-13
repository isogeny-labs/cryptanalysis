# Exact tests on the residual quadratic

[pcc:unverified] Draft #2774. Write H for the real Weil cubic,
t=n−p−1 and m=p+1−t as in #2773. That proof gives

    H(t+Y) = Y(Y²+aY+b).
    L(T) = U(U² + aTU + bT²),    U = 1−tT+pT².

Thus both remaining unknowns are integers. Let A=F+p/F−t on
the ℓ-adic Tate module. Its characteristic polynomial is
X²(X²+aX+b)² by pairing reciprocal roots. If A is divisible
by ℓ, each eigenvalue divided by ℓ is integral at ℓ. Hence
ℓ divides a and ℓ² divides b by taking the sum and product
of the two residual roots. This works even at ℓ=2.

## Geometric input at two

The conic tetrads in #2742 imply F²+F+1=0 on J[2].
Since p and t are odd, A is divisible by 2. This gives
2 | a and 4 | b. Using coefficient parity alone would lose
one power of two in the second condition.

## Enumeration

Use the fixed contact and three sums in #2770 as deterministic
inputs, with no distributional assumptions. Multiplication by
m/99 produces classes annihilated by 99, verified individually.
The signed multiplication routine corrects the final sign of the
binary prefix by a flip with the identity if needed.

For an ordered list killed by a prime ℓ, test every coefficient
vector up to scaling by normalizing the first nonzero entry to
one. For each possible leading index, the suffix sums cover all
digits from 0 to ℓ−1. A flip tests whether their sum with the
leading class vanishes. Reduce the relation rows over the prime
field. A kernel of dimension d must produce (ℓ^d−1)/(ℓ−1)
projective relations. The code checks that count.

For the four classes V obtained by multiplying the projections
by 11, write G for their span. Each class is killed by 9.
The first relation test on 3V gives the dimension r of 3G
and a basis of the kernel K of the map from four ternary digits
to 3G. Lift the rows of K to integer combinations of V.
These combinations and 3V span G[3], since any vector giving
a class killed by 3 reduces into K and subtracting its lifted
expression leaves multiples of 3. The second relation test gives
s=dim G[3]. The exact sequence of multiplication by three then
gives |G|=3^(r+s). It need not be the entire primary subgroup.

Finally multiply the first three projections by 9 and enumerate
relations at 11. If the dimension is three, rational 11-torsion
is maximal isotropic because p differs from 1 modulo 11.
F acts by p on the quotient via the Weil pairing. Consequently
(F−1)(F−p) vanishes modulo 11. Since 11 divides m, this makes
A divisible by 11 and implies 11 | a and 121 | b.

The subgroup order always supplies a separate check through
#J(F_p)=m(m²+am+b). One must divide out the known valuation
of m before inferring a modulus for the residual expression.
