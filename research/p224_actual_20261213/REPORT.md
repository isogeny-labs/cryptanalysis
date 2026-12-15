# P-224 contact obstruction and a conditional polynomial

[pcc:unverified] Draft #2768. Run from suite with
`cargo run --release --example p224_polynomial` and compare stdout
to expected.txt. The first 15 lines reproduce contact.txt.

On X=1 use the contact coordinates of #2761 and translate to kill
uv² and u²v. The nine surviving coefficients rule out that five-term
model. Any projective symmetry preserving the unordered contact pair
fixes its line, so acts by affine rescaling and possibly interchange.
The missing mixed cubics force both translations to vanish. The nonzero
constant fixes the scalar multiplier at one. Comparing the pure cubics
and u²v² forces the two scale factors to have cube one (or reciprocal
ratios B/A and A/B for interchange) and product one. The replay
enumerates all six possibilities. Only the identity survives.

This ends the registered quotient route before the smoothness,
twist and quotient tests. The five-term smoothness test does not
apply. No claim is made about symmetries moving the pair.

## Separate arithmetic check

Let n be the standard P-224 prime order and m = 2p+2−n.
Trial division certifies 97911833. At each subsequent step for N
the preceding prime r divides N−1 and exceeds √N. The witness has
power N−1 equal to one modulo N, while its power (N−1)/r minus
one is invertible. Thus every prime divisor of N is one modulo r,
proving primality. The last prime q = 177594041488131583478651368420021457
divides m exactly once, exceeds 12√p and does not divide p−1.

Assume a smooth genus-three curve with rational q-torsion of dimension
three on its Jacobian. That space is maximal isotropic by the Weil
pairing. Frobenius F acts on the quotient by p, hence
(F−1)(F−p) is zero modulo q. Put t=p+1−m. On the q-adic Tate module
F+p/F−t is divisible by q. Its six eigenvalues are real of magnitude
at most 4√p by Weil and the Hasse bound for t. The degree-k elementary
symmetric coefficient is integral and divisible by q^k. Alternatively
use the monic real Weil cubic with roots α+p/α−t, one per reciprocal
pair. It is integral by reciprocal symmetry, and each root divided
by q is q-adically integral by the matrix divisibility. Its three
nonleading coefficients have absolute values bounded by
12√p, 48p and 64p√p, each below q, q² and q³ respectively.
They all vanish. Thus the **conditional** answer is (1−tT+pT²)³.
The replay prints these coefficients without asserting the rank.
There is no cryptographic conclusion.
