# P-224 selected quotient and the central quadratic twist

[pcc:unverified] Draft #2929 on #2927. This is a computational
certificate with explicit geometric arguments, pending independent
review. Let E be the standard P-224 curve, K the alternate subgroup
specified below, A=E³/K with the descended principal polarization,
and C the pinned plane quartic of #2784. Write J for its Jacobian.

**Result.** Over the algebraic closure A and J are isomorphic as
principally polarized abelian varieties, with the retained 2-torsion
marking. For either geometric polarized identification φ:A→J,

    φ⁻¹ σ(φ) = [−1]

for p-power Frobenius σ. The smallest field of definition is F_(p²).
Thus J is the central quadratic twist of A. This is the nontrivial
genus-three Serre obstruction for A. The final plane coordinate
descent in #2927 preserves the sign already present over F_(p³).

## Replay and inputs

From the cryptanalysis checkout run

    bash research/p224_gradient/replay.sh

The isolated Rust harness locks dependencies, runs the module tests,
regenerates the contacts, triples and exact sign certificate of #2784,
then repeats #2927 and the new gradient test. Every transcript must
match. The new calculation alone is available from suite with

    cargo run --release --example p224_gradient

The hashes in PROTOCOL.md bind the original Magma basis and the
default selection in p224_setup. These files are read for identity
only. The arithmetic uses an independent transcription. The retained
lines are read from the #2927 digest-bound descent receipt. The
target equation has SHA-256
9443194d25b7090998946b1486276ba245b88c254668e1a04cb701d7dcad1365.
No theta constants or signed divisor fixtures enter the gradient test.

## 1. Subgroup and polarization

Use columns (P₁,Q₁,P₂,Q₂,P₃,Q₃) and the three rows

    1 0 0 0 0 1
    0 1 0 1 1 0
    0 0 1 1 0 1

[pcc:unverified] From rowsP224ZeroIncidence. The code works on rY²=X³−3X+b
with r the pinned nonsquare and Y=y/u, u²=r. This is the rational
twist model. Over F_(p²) the substitution identifies it with E.
The nine flexes are verified on the curve with the entire addition
table. P and Q are independent. Their original y coordinates change
sign under Frobenius. In particular the subgroup on E³ is stable.
The same ordered basis in all three factors makes the product Weil
pairing the standard block alternating form up to one common unit.
All 27 combinations are distinct and orthogonal to the generators.
The subgroup is therefore maximal isotropic. By polarized isogeny
descent the quotient polarization pulls back to three times the
product polarization and is principal. It is defined over F_p by
uniqueness. Work geometrically for sections 2 through 5, where
either elliptic model gives the same marked quotient.

## 2. The trilinear form

[pcc:unverified] The plane embedding realizes |3O|. Each translation by a flex
preserves this system and therefore extends projectively. For each
of the nine translations the nine required flex images give a
one-dimensional linear solution space for its matrix. This proves
the matrix is the actual translation. The verifier also expands the
cubic pullback and the generic chord determinant with the negative
image. The latter vanishes identically, and the cubic changes by
a nonzero scalar. Each lift M is scaled so M³=I and ιMι=M⁻¹
for ι=diag(1,−1,1). Both identities are verified.

Products of the three lifts for each generator act on trilinear
sections. Their common invariant space has dimension one. The
printed tensor uses the three base-three digits of its index,
least significant first, to select X,Y,Z in the three factors.
Its nonzero terms have even total Y count. Thus its divisor is
symmetric and stable under K. It descends through the étale quotient
to a symmetric divisor representing the principal polarization.
Indeed a stable effective divisor descends with multiplicities,
and its pullback has class (3,3,3). There is no normalization
choice from an earlier reconstruction in this calculation.

## 3. Marked odd gradients

The quotient identifies the two 2-torsion spaces symplectically
since its polarization multiplier is odd. Use the cubic roots
w,w^p,w^(p²) of X³−3X+b in that order. A label c=(a,b) consists
of two triples of bits. In coordinate i the point is the sum of
the first root point times a_i and the second times b_i, shifted
by the third root point. This is an affine indexing of theta
characteristics. Differences use the unshifted basis. The label
order is the retained Tian order. All 64 section values are
computed. Exactly the 28 labels with a·b=1 vanish, each simply.
The affine shift is checked by this parity test.

The invariant vector field on the twist model has derivatives
(2rY,3X²−3). At a finite root the homogeneous tangent vector
is (0,3X²−3,0). At infinity with parameter X/Y it is (−r,0,0),
since X/Y has derivative −r there. Derivatives of local frame
changes do not affect the projected gradient at a zero.
The isogeny is étale, so the 28 gradients are the tangent
hyperplanes downstairs in one common cotangent frame.

The 28 retained lines are distinct and each cuts a square binary
quartic up to scalar. The verifier restricts the actual quartic,
normalizes and checks the square coefficientwise. A single matrix
M satisfies gradient(c) M proportional to retained_line(c) for
every odd c. This system has a one-dimensional solution over F_p
in the rational twist frame, and M is invertible. Four retained
lines form a projective frame, so there is at most one projective
match even over the algebraic closure. Swapping two labels destroys
the match. This matrix compares projective tangent coordinates,
which cannot see central inversion.

## 4. Why the gradient test proves polarized identification

Use the classical Schottky theorem in dimension at most three
over an algebraically closed field of odd characteristic, the
Riemann singularity and parity theorems, and the canonical
description of the Jacobian theta Gauss map. A decomposable
threefold would have a product theta divisor. Already an elliptic
factor times a surface gives at least 16+4·6−6=34 vanishing
two-torsion points since at least six surface characteristics
are odd. A hyperelliptic genus-three Jacobian has a vanishing
even theta characteristic from its degree-two pencil. Both are
excluded. Thus the geometric quotient is the Jacobian of a smooth
nonhyperelliptic genus-three curve D. At an odd characteristic
the unique effective divisor of degree two is cut twice by the
canonical tangent line. Its span is the theta tangent hyperplane,
by the differential of the Abel map. The gradients therefore
give the actual canonical bitangents of D.

Here is a direct uniqueness check, avoiding any genericity
assumption on a bitangent reconstruction algorithm. For nonzero
two-torsion δ, group the odd labels in pairs differing by δ.
There are six pairs. Their line products are conics on the
canonical plane. On D each product is the square, up to scale,
of a section of K_D+δ, since the sum of the two contact divisors
has that class. The space of such sections has dimension two by
Riemann–Roch. Its three quadratic products are independent since
the ratio of two basis sections is nonconstant. Restriction of
plane conics to D is an isomorphism onto H⁰(2K_D). Thus the six
products belong to the Veronese conic in a projective net.

For every one of the 63 differences, the code checks net rank
three, conic equation rank five and nonsingularity of the unique
conic. If B is the symmetric matrix of this conic in coefficient
coordinates and Q is the column of three basis conics, then

    Qᵀ adj(B) Q = 0

[pcc:unverified] On D, evaluation gives a tangent hyperplane of the
Veronese conic, or zero, as is immediate in the basis of squares
and mixed product. The verifier expands this dual equation for
each difference. In every case the X⁴ coefficient is nonzero
and all 15 coefficients are proportional to the pinned quartic.
Consequently the transported canonical D is exactly C. This
proves a polarized isomorphism and identifies the retained labels
as actual theta characteristics on C. Pair differences cover
every nonzero two-torsion class, so the marking is determined.

## 5. Automorphisms over the algebraic closure

A curve automorphism acts on its canonical plane and permutes
the 63 complexes by its action on nonzero two-torsion. For each
complex the six conics are six points on a smooth projective
conic. For every four-point subset project from either unused
point of that conic to a projective line. Projection restricts
to an isomorphism after removing the base point of the pencil,
so the cross ratio λ is independent of the projection up to
projectivity. The verifier uses determinant brackets and retains

    (λ²−λ+1)³ / (λ²(λ−1)²).

[pcc:unverified] This is invariant under the six reorderings of a cross ratio.
All denominators are checked nonzero. The sorted 15 values
form an invariant of the unordered six points. The 63 multisets
are pairwise different in the cubic field, hence also over its
algebraic closure. Every automorphism therefore fixes each
nonzero two-torsion class. Its action on the theta-characteristic
torsor must be translation by one constant label. No nonzero
translation preserves the odd set, checked exhaustively. It fixes
all bitangents individually and thus a projective frame, making
it the identity. By strong Torelli the geometric automorphisms of
the principally polarized Jacobian fixing the origin are precisely
±1. This also proves that the two choices of identification
induce the same level-two marking.

## 6. Frobenius and the field of definition

Return to the original E and the original quotient A. The rows
are Frobenius stable as a subgroup. Thus the quotient isogeny
is rational and A has the Frobenius polynomial of E³. For any
geometric polarized identification φ:A→J, the element
φ⁻¹σ(φ) belongs to the geometric polarized automorphism group
of A. It is therefore ±1. Both possibilities are central and
rational, so replacing φ by the other identification leaves
the cocycle unchanged. The positive choice would descend φ
over F_p and give equal traces. But the independently replayed
#2784 result gives

    trace(A) =  14199300325636805749265482031792463
    trace(J) = −14199300325636805749265482031792463.

Thus the value is −1. Its square is one and it remains negative
over every odd extension. The isomorphism descends exactly over
extensions of even degree. Equivalently the twist model used in
the calculation gives the correct rational form after quotient.
This explains why the Kummer and level-two comparisons can agree
while the original rational polarized identification fails.

## Limitations and controls

[pcc:unverified] The result proves existence and the field of definition of the
marked polarized identification. It does not implement an explicit
pointwise map. It is a mathematical argument with exact finite
checks and standard theorems, pending independent review. It
does not establish any cryptographic weakness.

The gradient implementation rejects dependent or non-isotropic
generators and a transposition of two labels. The clean locked
replay passed 25 tests and reproduced the five transcripts
contact, triples, jets, sign and gradient. Strict Clippy passed
in the isolated module harness. The original artifacts and
workspace-root pins were left unchanged.

## Point-map continuation, 2026-12-15

[pcc:unverified] The geometric certificate suggests a differential
test to orient Tian's two divisor lifts at a general source point.
This criterion is not yet implemented. Work over F_(p²) or an
even-degree extension, as section 6 rules out a polarized
identification over F_p.

Let q:E³→A be the selected quotient and φ:A→J(C) a geometric
polarized identification. Let κ:J(C)→K(J(C)) be the level-two Kummer
map. The current source evaluator computes F=κ∘φ∘q, so a generic
Tian fiber gives D and −D. In invariant tangent frames let
L=d(φ∘q)_0. Since a homomorphism has translation-invariant
differential, for every source point x and invariant tangent v,

    dF_x(v) = dκ_D(Lv).

At −D the right side has the opposite sign after translation
identifies tangent spaces. A nonzero derivative therefore selects
one lift when L is fixed. The gradient matrix in `expected.txt`
determines L projectively. Fix its remaining scalar and transpose
convention with one independently oriented fixture and the displayed
identity. Reuse that calibration only after checking that gradient
and Tian coordinates describe the same quotient and Kummer frame.

For a divisor with three distinct affine points `(x_i,y_i)` on
`F(X,Y,1)=0`, take canonical differentials `(1,X,Y)dX/F_Y`.
The Abel differential has column i equal to
`(1,x_i,y_i)/F_Y(x_i,y_i)`. It converts derivatives of symmetric
divisor coordinates to invariant Jacobian tangents. Differentiate
the existing polynomial source good-coordinate formulas for `dF_x`
and the eight destination good functions for `dκ_D`, comparing them
on one nonzero projective pivot chart.

[pcc:unverified] The exact jet code currently differentiates the Tian equations in
divisor coordinates. Its rank-six check proves the retained
candidates are isolated and reduced, but supplies neither the Abel
conversion nor the source-to-Kummer differential comparison. The
next executable gate is to calculate both residuals on every one
of the 23 oriented pairs, accept exactly one sign per pair, then
test held-out coordinate-input points without their construction
scalars or orientation labels. Mutate the calibration sign, gradient
matrix, and one source good coordinate. Finite success would still
leave generic graph elimination, Kummer ramification at two-torsion,
the Tian localization boundary, and exceptional divisor charts
open. No global map or dual composition is claimed.
