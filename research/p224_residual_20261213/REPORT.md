# Exact residual congruences for P-224

[pcc:unverified] PR #2774. The deterministic enumeration at 38938321a
found a subgroup isomorphic to (Z/99Z)³ on the stored quartic.
With H(t+Y)=Y(Y²+aY+b) as in METHOD.md, the resulting constraints,
including #2742 and #2773, are

    66 divides a
    13068 divides b
    b + 36a ≡ 0 (mod 81).

## Evidence

The three sums give independent triples after projecting to the
9-part and multiplying by 3. The contact gives zero at this stage.
Including the lift of the contact gives a second dependency as
recorded in expected.txt. Thus both 3G and G[3] have dimension
three. Since G is killed by nine, it is (Z/9Z)³. The first three
11-components have no projective relation among all 133 cases.
These two subgroups have coprime order, giving the stated product.

For the 9-part, pairing any two rational classes of order dividing
nine gives an element of μ₉ fixed by p. Since p ≡ 4 modulo nine,
this value has order dividing three. Compatibility of the Weil
pairings gives e₃(3P,3Q) = e₉(P,Q)³ = 1. Thus 3G is maximal
isotropic in J[3]. The argument of METHOD.md at 11 also applies
to this subspace at 3, giving 3 | a and 9 | b. It does not
require the entire rational 3-torsion to be isotropic.

Since 3⁶ divides m(m²+am+b) and m ≡ 36 modulo 81 has valuation
two, b+36a vanishes modulo 81. Hence 27 divides b. Combining
with the conditions at two and eleven gives 2·3·11 = 66 and
4·27·121 = 13068.

## Limit of the argument

The alternative H(X)=(X−t)(X−t−198)² has a=−396, b=39204.
It satisfies all three displayed conditions. Both traces lie
strictly inside the Weil interval and are prime to p. This example
only demonstrates ambiguity of these integer constraints. It is
not asserted to arise from this plane quartic.

The next test is whether the same three sums have independent
47-components. The factor 47 divides m once and p is not one
modulo 47. Rank three there would impose 47 | a and 47² | b.
Even a positive result there would leave the large-prime rank
obligation of #2768 open.

## Replay

From suite run

    cargo test --release --lib quartic_order
    cargo run --release --example p224_residual | diff - ../research/p224_residual_20261213/expected.txt

An isolated release Cargo harness importing the repository module
directly produced expected.txt. Nine module tests and strict Clippy
passed. The small Fermat test checks signed multiplication, a
duplicate nonzero input and a zero subgroup. The nine point choices
are fixed by the #2770 tape. No probability estimate is used here.
