# Intrinsic translation matrices and a quotient section

[pcc:unverified] Draft #2783, following #2782. All 78 residual
divisors yielded exactly the expected single zero. Each of the
three generators gave consistent projective translation scalars.
After normalization the three commuting matrices have order three
over the base field. All 27 common character spaces are lines
and their coefficient vectors have rank 27. The fixed covector
in expected.txt is one choice of a quotient section.

## Geometric comparison

Use H, R and the triple coordinates s_j of #2782. Labels add
digitwise modulo three, least significant digit first. Write
s_j(X) for the section vanishing on the translate Θ+j in Pic².
The three generator labels a are 1,3,9. For each nonzero E take
the fiber through P of the pencil H−E and remove P. This gives a
degree-three divisor B_E. Then

    X_E = H+R−B_E ~ R+P+E.

Consequently X_(E+a)=X_E+a whenever both labels are available.
For each of the first three points P in triples.txt, recover
the fiber via the quartic and f(P)g−g(P)f. The implementation
uses the three cubics obtained by multiplying this pencil
equation by f², fg and g² in the trivialization of #2780.
The degree-seven quotient supplies candidate expressions for
X⁴ and Y in the basis 1,X,X²,X³. Divide off the known X-root
of P and reduce Y modulo the remaining monic cubic.

The direct check does not need a regularity assumption about
that elimination. The residual polynomial is squarefree by the
nonzero norm of its derivative. Its three geometric points avoid
P, lie on the quartic by substitution and give the same pencil
ratio as P with nonzero denominator. These four distinct points
exhaust the zero divisor of a nonzero degree-four section. This
also rules out hidden multiplicities for the selected fibers.

Evaluate the determinants of #2782 in the residual cubic algebra.
Using the power basis instead of ordered geometric evaluations
changes all determinant cubes in a row by a common nonzero factor.
Products of denominator values are norms. All required norm
inverses exist. For each E the only zero is the coordinate E.

## Why the recovery is global

Translation by a preserves the class of 3Θ. Since the divisor
of each section is known, its pullback is determined up to a
constant by the translated divisor. Hence in the verified basis
the action necessarily has the form

    s_j(X+a) = r_j s_(j−a)(X)

up to a scalar common to each evaluation row. Normalize r₀=1.
The ratio of the j and zero coordinates of two related rows
determines r_j whenever j differs from E+a. Every coefficient
has such a comparison. The remaining comparisons verify consistency.
This is recovery of constants in a known monomial action, without
assuming that finite evaluations of arbitrary functions prove
a global identity.

The replay checks all commutators and the scalar cube of each
matrix. For each scalar cube d it takes d raised to the inverse
of three modulo (p−1)/3 and verifies the cube exactly. Divide the
matrices by these roots. The fixed covector of the normalized
action is the printed vector with first coefficient one. Changing
the roots by powers of the printed primitive cube root permutes
the 27 character choices. The replay solves the covector equations
for each choice and checks independence.

The resulting commuting lifts define a linearization for the
free translation action of the subgroup. By finite étale descent
the fixed section descends to the quotient. The descended ample
bundle has Euler characteristic 27/27=1, hence gives a principal
polarization. No symmetric normalization has yet been selected.
The next obligation is to identify the symmetric section and
test its singularities or components. The group relations alone
do not establish reducibility or determine the residual polynomial.

## Replay

From suite run

    cargo test --release --lib quartic_order
    cargo run --release --example p224_translation | diff - ../research/p224_translation_20261213/expected.txt

An isolated release harness importing quartic_order produced identical
bytes before and after direct substitution checks. Nineteen tests and
strict Clippy passed. The changed-scalar control triggered commutation
before the originally expected order assertion. Its expectation was
corrected. A separate test checks X³ reduction in the cubic algebra.
