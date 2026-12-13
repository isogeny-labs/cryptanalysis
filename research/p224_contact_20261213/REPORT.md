# Intrinsic cubic pencils for the P-224 plane quartic

[pcc:unverified] Draft #2780. All 26 nonzero classes in the subgroup
from #2774 gave a two-dimensional pencil, a one-dimensional solution
space and four independent cubic sections. All 13 opposite pairs
gave product rank four. Direct division by the equation confirmed
all 78 twisted cubic identities. The 26 row spaces were distinct.
All 26 constant-term mutations failed the direct check.

## Construction

Use H for a canonical line section. For each of the three frozen
sums S take (m/3)S. By #2774 these are independent. The replay also
checks annihilation by three and nonvanishing of every nonzero
combination. The index i uses the digits of i in base three, least
significant first. Let A be the degree-eight representative of
a combination D=[A−2H] as in #2758.

Intersect W_A with cubics embedded by multiplication by Z³.
For any representative this intersection contains the image of
H⁰(3H−A). Riemann–Roch gives dimension two for the latter since
A−2H represents a nontrivial degree-zero class. The computed
intersection has dimension two, proving equality even without a
disjointness assumption on A. After removing the common divisor A,
the resulting two sections f,g span L=H−D. Here L³ is isomorphic
to 3H in additive divisor notation since 3D=0.

For unknown cubics U₀ through U₃ solve the three linear identities

    g U_i = f U_(i+1) modulo the quartic,  i=0,1,2.

Products of the pencil sections f³, f²g, fg², g³ transported by
any isomorphism L³ ≅ O(3H) give a nonzero solution. These are
products after removing A. The representation by plane cubics is
unique since no cubic contains the quartic and both spaces have
dimension ten. The computed kernel dimension one therefore recovers
this solution up to a common scalar. In particular the endpoint
cubics cut divisors divisible by three. The middle two sections need
not individually have triple contact. The three minors of the two
successive rows of length three vanish on the quartic.

## Checks and next obligation

Each printed section lists coefficients of X^i Y^j Z^(3−i−j)
in ascending i, then ascending j. The retained-data test computes
the minors directly by convolution and long division in X. It
does not use divisor arithmetic. For opposite pencils the product
rank is computed before removing their common divisor, which does
not change the dimension. This tests the four products in H⁰(2H).

The next geometric obligation is to construct and certify a divisor
representing the principal polarization on the quotient by the
isotropic subgroup of #2774. In particular, test reducibility of
its pullback in |3Θ| and certify the component dimensions. The
cubic pencils alone do not establish that the quotient is a product.
No additional coefficient of the L-polynomial is claimed.

## Replay

From suite run

    cargo test --release --lib quartic_order
    cargo run --release --example p224_contact | diff - ../research/p224_contact_20261213/expected.txt

An isolated Cargo release harness importing the repository module
reproduced expected.txt twice with identical SHA-256
a134fde3b3267b6fb38a587805b8623345ff62fe0585245208aab305eb478e35.
Fifteen module tests and strict isolated Clippy passed.
