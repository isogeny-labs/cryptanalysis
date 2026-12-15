# Exact L-polynomial of the stored P-224 plane quartic

[pcc:unverified] Draft #2784. This is a computational proof with
explicit mathematical dependencies, pending independent review.
For the smooth quartic C of #2758 over the P-224 prime field,

    p = 26959946667150639794667015087019630673557916260026308143510066298881
    t = −4733100108545601916421827343930821
    L_C(T) = det(1−TF | H¹) = (1−tT+pT²)³.

The sign of t is opposite the standard P-224 elliptic trace. The
last line of expected.txt gives all seven integer coefficients in
increasing degree. The Jacobian order is (p+1−t)³. This result
concerns the stored equation. It does not identify an intended
marking, establish the source of the sign change or imply a
cryptographic weakness.

## Reproduction and scope

Run from the cryptanalysis repository root with Rust and Cargo

    bash research/p224_jets_20261213/replay.sh

The script builds the repository quartic_order module alone in a
temporary directory with locked dependencies. It tests the module,
regenerates the contact data and the triple evaluation certificate
and compares both byte for byte before checking the final transcript.
The final stage recalculates the translation matrices and character
lines. The script stops on any failed check. With dependencies
cached, CARGO_NET_OFFLINE=true also works. The corresponding suite
examples are p224_contact, p224_triples and p224_jets.

The equation is p224_descended_quartic.json, SHA-256
9443194d25b7090998946b1486276ba245b88c254668e1a04cb701d7dcad1365.
The verifier checks this digest and the #2758 point file, smoothness
and point membership. The #2770 tape merely supplies fixed points.
The proposed theta reconstruction, predicted Frobenius certificate
and statistical model are unnecessary. The standard field prime p
is an input. The standard elliptic order n only specifies the integer
m=2p+2−n to try. Its primality is unnecessary.

## Construction of the divisor

Write H for a canonical line section, κ=P1+P2 for the two rational
contacts on X=0, and J=Pic⁰(C). Restriction to that line has a
double zero at each point, checked by the first three coefficients
in the local affine ordinate. Thus 2κ is canonical. Identify Pic²
with J using κ as zero. The effective locus Θ is then symmetric.

The following supporting arguments are part of this certificate.

* #2758, research/quartic_order_20261213/METHOD.md, gives the
  section-space operations. The #2780 replay checks annihilation
  by three and all 26 nonzero combinations of the three generators.
  Thus their span K is rational of order 27.
* #2780, research/p224_contact_20261213/REPORT.md, constructs
  cubic trivializations for H−D for each nonzero D in K.
* #2782, research/p224_quotient_20261213/REPORT.md, gives a basis
  of H⁰(J,3Θ) by cubed translates. Evaluation at triples B uses
  X=H+R−B in Pic², with R the frozen anchor. The full-rank minor
  is checked by elimination and an independent determinant routine.
* #2783, research/p224_translation_20261213/REPORT.md, recovers
  the monomial translation action from 78 residual divisors.
  The lifts commute and normalize to order three. Hence the
  bundle descends under the finite étale quotient π:J→A=J/K.
  Each character gives a linearization with an invariant section.
  The descended ample bundle has Euler characteristic 27/27=1,
  hence is principal. Its divisor pulls back to the corresponding
  character section. We use character 5 in the recorded convention.

## Triple zero and rational splitting

At B=P1+P2+R the triple map gives X=κ. The three points are
distinct and noncollinear, so the differential of the Abel map is
invertible by evaluation of canonical differentials. All denominators
in the determinant calculation are units here. In particular at R
the quartic third column in #2782 absorbs the allowed pole of the
third pencil section. The apparent line factor there cancels the
pole in the local bundle frame. For the original column all three
canonical sections acquire a zero at R. Its cube has order three,
as separately checked.

The verifier solves the curve equation through degree three at each
point by implicit differentiation in truncated series. It evaluates
the cubed determinants along (1,i,j) for i+j≤3, with i,j nonnegative.
The interpolation matrix is checked invertible. At degree d the
coefficient of i^a j^b belongs to the monomial of exponents
(d−a−b,a,b). Coefficients beyond degree d are checked zero.
Changing the local parameter at R gives the same orders.

Twenty character sections are units. Six have simple zeros and
character 5 has order exactly three. The six gradients give three
distinct rational planes, each twice. Their normals are independent.
The product of the three linear equations agrees up to a nonzero
scalar with the cubic tangent cone of character 5. Since π is étale,
this is also the multiplicity and tangent factorization downstairs
at zero.

Here we use the classical dimension-at-most-three Schottky theorem
over an algebraically closed field in odd characteristic, and the
Riemann singularity theorem. An indecomposable principally polarized
abelian variety of dimension two or three is a smooth curve's
Jacobian with its canonical polarization. For dimension three,
multiplicity on theta is h⁰ of a degree-two line bundle, at most
two by Clifford. In dimension two the theta divisor is smooth.
On a product with the product polarization the unique effective
divisor of a representing bundle is a translate of the sum of the
factor theta divisors, by the exterior tensor product description.
Thus the only way to obtain multiplicity three in dimension three
is three elliptic factors, with all three components through zero.
In particular this divisor is symmetric. This uses geometric
decomposition of polarized varieties, not an inference from
factorization of an arbitrary local equation.

The three components are coordinate surfaces over the algebraic
closure. Frobenius permutes them and respects their distinct tangent
planes. Each plane is rational, so each component is fixed.
Their pairwise intersections give three rational elliptic subgroups.
The addition map from their product is a geometric isomorphism
and hence an isomorphism over the base field.

## One order witness for all three factors

Set q=177594041488131583478651368420021457. Trial division proves
97911833 prime. The verifier then uses the chain

    97911833 → 3644673204770657 → 203790284848123205080543111 → q.

At each step the preceding prime r divides N−1 and r²>N.
Base two has power N−1 equal to one modulo N and power (N−1)/r
minus one invertible. Every prime divisor of N is therefore one
modulo r, proving N prime. The replay checks q divides m and
checks the class T=(m/q)(P1−P2) is nonzero and killed by q.

To evaluate at κ+T represent T by A−2H with deg A=8. Take
E=κ+(the residual of R on Y=y_R Z), of degree five. The space
of sextics vanishing on E is cut out by the two contacts and
divisibility on the line by its residual cubic. Here R is simple
on that line and the contacts are off it. As in #2758, multiplying
the spaces for A and E reaches dimension 33 in degree twelve.
Dividing by all sextics recovers U=H⁰(6H−A−E) of dimension nine.
Its intersection with quartics times Z² is one-dimensional.
Riemann–Roch guarantees at least one quartic through A+E, so this
intersection recovers precisely that quartic. Its residual B has

    B ~ 4H−A−E ~ κ+R−T.

For f the corresponding sextic, hU contained in f·H⁰(6H)
means h vanishes on B plus twice the line at infinity, since
6H−A−E has degree eleven and is base-point-free. Removing Z²
gives the eleven-dimensional space of quartics through B.
Its annihilator recovers the cubic equation in X and Y as a
quadratic in X. The basis 1,X,X² is checked invertible on B.
Indeed degree-four sections restrict surjectively to B, and the
three selected monomials have full rank, excluding points at
infinity. The cubic is squarefree and direct substitution checks
the curve. The triple determinant then uses the residual algebra
as in #2783. The verifier repeats this with −T.

Both section values are nonzero. Thus π(T) lies outside every
coordinate surface. Its projection to each elliptic factor is
nonzero and killed by q. In particular q divides each rational
elliptic order. Hasse places all three orders in the same interval
of length 4√p, strictly less than q. The verifier checks m lies
in that interval and is divisible by q. All three orders equal m.

The isogeny π preserves the Frobenius polynomial. Multiplying the
three elliptic factors gives the claimed answer. The replay checks
the result against the binomial expansion and L(1)=m³. It never
needs to infer linear independence of three large-order classes.

## Controls

Changing a section coefficient destroys the zero for each of the
seven vanishing sections. The tests reject a modified prime, a
singular evaluation minor, an altered translation scalar, perturbed
cubic identities, and changed curve or point inputs. A small-field
cube checks coefficient order. The proof depends on the cited
geometric theorems and the correctness of the exact arithmetic.
It is not a formal proof assistant certificate.
