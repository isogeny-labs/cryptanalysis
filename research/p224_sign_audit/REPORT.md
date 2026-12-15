# The P-224 sign discrepancy predates the final plane descent

[pcc:unverified] Draft #2927 on #2784. The stored prediction
uses the isogeny class of the proposed quotient of E³. The
independent polynomial in #2784 concerns the stored plane curve.
Their relationship is exactly

    L_curve(T) = L_prediction(−T).

Every odd coefficient changes sign. The predicted elliptic trace
is 4733100108545601916421827343930821. The actual elliptic
factor trace is its negative. The predicted and actual Jacobian
orders are different, which also rules out a difference of
polynomial notation. An isogeny over the prime field would
preserve the Frobenius polynomial.

## Where the signs separate

The field presentation in handoff/p224_quartic_descent.m uses
w³−3w+b=0 and a quadratic generator u. The replay verifies that
w is fixed by the third Frobenius power and moved by the first.
Thus the cubic divides X^(p³)−X and cannot split into linear
factors, proving irreducibility. The quadratic radicand is a
nonsquare by Euler's criterion. Every coefficient of the pre-descent
quartic, the recorded matrix A and the scale s has zero u-part.

The audit verifies det(A) ≠ 0 and all fifteen coefficients of

    F_pre(A·X) = s F_stored(X),    s ≠ 0

in this cubic field. A one-entry matrix mutation fails. Thus
the two plane curves are isomorphic over F_(p³), irrespective
of the geometric-moduli comparisons. The scalar on a homogeneous
plane equation does not change the curve.

Newton sums of the two degree-six polynomials agree at powers
two and six. At power three they are nonzero and opposite,
as independently checked with ±3(t³−3pt). Since isomorphic
curves agree over the cubic field, the discrepancy with E³
already exists for the pre-descent quartic over that field.
The final coordinate change cannot account for it. A check over
the sextic field alone would miss it.

## Signed fixture

The nontrivial automorphism over F_(p³) fixes w and negates u.
It fixes all seven coefficients of the recorded origin and
interchanges the two stored divisor representatives coefficient
by coefficient. Eighteen quadratic entries are nonzero. The
audit binds the orbit and origin files to the archived inverse
receipt by SHA-256 and checks its reported inverse flag. The
inverse group-law computation was not independently rerun here.
Taking that receipt as given, the class is sent to its negative.
The unordered pair survives unchanged, exactly the information
retained on a Kummer quotient. Reversing the selected representative
does not remove this sign.

## Interpretation and limits

A quadratic twist by the central inversion on a principally
polarized abelian variety is invisible on its Kummer quotient
and two-torsion. If the intended polarized quotient is geometrically
identified with this Jacobian and the only ambiguity is ±1, this
is the nontrivial twist case of the genus-three Serre obstruction.
The trace test detects the isogeny-class discrepancy. It does not
prove that geometric identification or certify the selected kernel.
The earlier rejected alpha-sign variant failed rationality of
geometric moduli. There is no evidence here that changing those
signs would fix the accepted model.

For a definitive attribution one still needs a verified geometric
polarized identification and its Frobenius action. Until then the
source polynomial is a conditional prediction only. Preserve the
original artifacts and report the actual and predicted signs separately.

## Replay

From suite run

    cargo run --release --example p224_sign_audit | diff - ../research/p224_sign_audit/expected.txt

The verifier compares the retained #2784 output. To regenerate that
input independently run research/p224_jets_20261213/replay.sh from
the repository root. The isolated Cargo harness importing quartic_order
passed 23 tests and strict Clippy. The original trace-only output
is retained in trace.txt.
