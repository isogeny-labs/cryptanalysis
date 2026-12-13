# P-224 rank three at 47

[pcc:unverified] Draft #2777. On the three fixed sums of #2770
the verifier found no relation in 1+47+47²=2257 directions.
Each projected class is killed by 47. The resulting subgroup
has order 47³. Since p ≡ 21 modulo 47, rational 47-torsion is
isotropic by the Weil pairing, so its dimension is exactly three.
Together with #2774 this gives a subgroup (Z/4653Z)³.

## Polynomial constraints

Use H(t+Y)=Y(Y²+aY+b) as in #2774. The replay checks m ≡ 282
modulo 2209. Since 47 divides m, the rational fixed subspace
and the quotient with Frobenius acting by p imply that
F+p/F−t vanishes modulo 47. Applying the integral eigenvalue
argument in #2774 gives 47 | a and 2209 | b. In combination,

    3102 | a
    28867212 | b
    b + 36a ≡ 0 (mod 81).

The shift by 198 in #2774 fails the new b test. A shift by
9306 instead gives a=−18612 and b=86601636, satisfying all
three conditions. See COFACTOR.md for the stronger limitation.
The next obligation is to obtain information beyond the full
small cofactor, for example an independent trace identity or
a proof of the large-prime dimension from #2768.

## Reproduction

From suite run

    cargo test --release --lib quartic_order
    cargo run --release --example p224_rank47 | diff - ../research/p224_rank47_20261213/expected.txt

An isolated release harness importing the quartic_order module
directly produced expected.txt. All eleven focused tests and
strict Clippy passed, including the duplicate-input test and
both alternative polynomials. The earlier repository examples
p224_rank and p224_polynomial reproduced their frozen outputs
byte for byte. These are separate from the rank-47 harness.
