# How much can the Frobenius sign tell us?

[pcc:unverified] [Draft #3010](https://github.com/isogeny-labs/cryptanalysis/pull/3010)
continues [the sign and fields audit](FIELDS.md). Section 2 treats trace
ambiguity over F₃. Section 6 realizes the two orbit lengths of section 4
on a pair of smooth curves over F₁₅₁. Section 7 lowers the genus to eight.
[Seven follow-up questions](SEVEN.md) extends the bounds and explains the three additional Lean checks.

## 1. When a trace identifies the central sign

Fix a smooth geometrically connected nonhyperelliptic projective curve C
of genus at least three over a finite field of odd characteristic.
Use the q-power Frobenius operator T on a rational Tate module away from
the characteristic. By [Milne, Jacobian Varieties, Theorems 11.1 and 12.1](https://www.jmilne.org/math/xnotes/JVs.pdf),
the curve trace is q+1 minus its point count and the origin-preserving
polarized geometric automorphisms split as curve automorphisms times
central inversion. The uniqueness of the sign uses nonhyperellipticity.
As in #2984, the projection to the sign is unchanged by changing
identification. It is positive for curve forms. A negative sign excludes
every Jacobian model over the base field by Torelli and descent.

Let S consist of traces of hT for the allowed curve cocycles h. Use the
same set of curve components for each sign. Transporting Frobenius by a
geometric identification gives hT or −hT, so an observed value determines
the sign for all candidates exactly when S and −S are disjoint.
In particular |u−t| < t for every u in S and a common positive t suffices.
The strict endpoint matters since zero is its own negative.

For a rational involution h and candidates with curve component 1 or h,
write a and b for traces on the positive and negative eigenspaces.
Then S = {a+b, a−b}. Disjointness is equivalent to

    a ≠ 0,    a ≠ b,    a ≠ −b.

Indeed a cross collision requires a = 0 and a self collision requires
a = ±b. This works even if the two positive-sign traces have different
signs. With other components present one must also compare those traces.
The first priority was to test the a = 0 boundary geometrically, since
an abstract matrix example alone leaves this case open.

## 2. A smooth example with nonzero opposite traces

Over F₃ take the plane curves

    Cₛ : (sX² + Z²)² + Z⁴ = Y⁴,    s = 1 or −1.

The Y derivative forces Y = 0 at a singularity. The X derivative then
forces X = 0 or sX² + Z² = 0. In the first case 2Z⁴ = 0. In the
second case Z⁴ = 0 and then X = 0. Neither gives a projective point,
even geometrically. Smoothness and Bézout imply geometric integrality.
Adjunction gives genus three and the canonical plane embedding.

The map from C₋ to C₊ multiplying X by a square root of −1 has
Frobenius conjugate differing by h, the sign change on X. Thus C₋
is a curve twist. Count by normalizing (Y,Z) as below. The excluded
point (1,0,0) is on neither curve.

| (Y,Z) | C₊ | C₋ | B |
| --- | ---: | ---: | ---: |
| (1,0) | 2 | 2 | 2 |
| (0,1) | 0 | 0 | 0 |
| (1,1) | 0 | 2 | 1 |
| (−1,1) | 0 | 2 | 1 |

At infinity X⁴ = 1 for either sign. At Y = ±Z one
needs sX² = −1, which has two solutions only for s = −1.
The totals are 2, 6 and 4. Thus the two curve traces are 2 and −2.
The negative central twist of Jac(C₊) has trace −2 too. Its Torelli
sign is negative, while Jac(C₋) has positive sign. These polarized forms
cannot be isomorphic over F₃.

## 3. Successor question from the collision: does the full polynomial help?

The first priority after counting was to compare all powers. The quotient
B of C₊ by h has equation U² = Y⁴ − Z⁴ with U = X² + Z² of weight two.
The invariant function field follows by adjoining X/Z via its square.
The four distinct branch values give genus one by Riemann–Hurwitz.
Both points above infinity are rational. The last column counts U.

On divisor classes, pullback after pushforward is 1+h (including
multiplicity two at ramification), while pushforward after pullback is
multiplication by two. Thus over the rational Tate module the positive
eigenspace is the image of the quotient Jacobian. Its Frobenius trace
is zero and its determinant is 3 by the elliptic Weil pairing. Its
characteristic polynomial is X²+3. If P is the degree-four polynomial
on the other eigenspace, the two candidate polynomials are

    Jac(C₋)                  (X²+3) P(−X)
    central twist of Jac(C₊) ((−X)²+3) P(−X).

Consequently **all** power traces agree, although the Torelli signs
differ. This concerns polarized descent and does not contradict isogeny
invariance. For this comparison with an involution, the exact general
criterion is evenness of the positive-block polynomial, by cancellation
of the common negative block. A nonzero odd power trace on the positive
block suffices to separate the two candidates. In characteristic zero
Newton identities give the converse if all odd powers vanish. A single
first trace may miss this distinction in higher dimension, for example
the abstract diagonal block (1,1,1,−3) has trace zero and cube trace −24.

## 4. Affine actions need not have a least orbit under divisibility

The next priority was the outstanding orbit question of #2984, since
a permutation example did not establish an affine example. Take
H = (C₃ × C₅) ⋊ C₂ with inversion action. Write elements as (b,i,j)
with b a parity bit. Set u = (0,1,1), v = (0,2,1).
The permutation x ↦ uxv is affine because it equals left translation
by uv after conjugation by v⁻¹. In parity zero it adds (0,2) to
(i,j), and in parity one it adds (2,0). These are periods 5 and 3.
This yields a continuous procyclic action, since the permutation and
the linear part have orders dividing 15. No orbit length divides both.

With positive central sign, the degrees admitting fixed labels are the
multiples of 3 or 5. In a finite-field torsor with this action the fields
of degrees 3 and 5 intersect in the base field, which has no fixed label.
With negative sign use 6 and 10 instead. Their intersection has degree
two and still has no fixed label. Thus a smallest numerical degree and
a least field by inclusion answer different questions.

## 5. Successor from the counterexample: the finite abelian case

The first structural question is whether noncommutativity was necessary.
It was. Let f be affine on a finite abelian group. Suppose fᵐ fixes x
and fⁿ fixes y. Put d = gcd(m,n), g = fᵈ, r = m/d and s = n/d.
Choose integers a,b with ar+bs = 1. The point

    a Σ(0 ≤ i < r) gⁱ(x) + b Σ(0 ≤ j < s) gʲ(y)

is fixed by g. Indeed the weights sum to one, so an affine map passes
through the combination, and g cycles each sum. No division in the group
is required. Induction over the finite list of orbit lengths gives a
point fixed at their gcd. Its period divides that gcd and is itself on
the list, forcing equality. This also covers the extra central sign by
taking the product with C₂. This last argument is a written proof.

### Extension to finite nilpotent groups

The averaging argument suggests first removing the prime-to-p part
of an affine permutation on a finite p-group. An affine permutation g
of order m coprime to p has a fixed point. Induct on the group order,
starting with the trivial group. Modulo the characteristic center the
induced affine map has order dividing m, so induction gives a stable
central coset. In coordinates z ↦ xz on this coset the restriction
is affine on the abelian center: if g(x) = xc and the linear part is
σ then g(xz) = xcσ(z). Average an m-term orbit there with a common
integer weight inverse to m modulo the exponent of the center. The
total weight acts as one, so the average is fixed.

Now write the permutation order as pᵃm with m prime to p. Raising the
map to pᵃ yields a fixed point by the preceding paragraph. Its original
period is a p-power. Apply the same argument to a power indexed by
the p-part of an arbitrary period as follows. For a point of period
pᵇr, take the fixed locus of the pᵇr-th iterate. It is a coset of the
fixed subgroup of its linear part, by translating a fixed point to
the identity. It is stable under the original permutation, whose
restriction in coset coordinates is again affine. On this coset the
pᵇ-th power has order dividing r, so it fixes a point. Thus the least
period divides every period: the smallest p-power period divides
the p-part of each one.

Finally the Sylow factors of a finite nilpotent group are characteristic
and form a direct product. An affine map acts componentwise. Combining
least-period points gives the least common multiple of their periods,
which divides every product period. This extends the abelian conclusion
without requiring the affine permutation itself to have prime-power order.

## 6. Two incomparable fields for a pair of actual curves

[pcc:unverified] Let k = F₁₅₁. For c in k× take the smooth projective
model C(c) of

    y³ = c x¹⁵ + 1 + 1/(c x¹⁵).

Take a = 6 and b = 6⁴ = 88 in k. For every positive n the curves
C(a) and C(b) are isomorphic over the degree-n extension **exactly when
3 divides n or 5 divides n**. The same holds for their canonically
polarized Jacobians. This concerns isomorphism between two objects
already defined over k. Both curves have models over k.

For prior work on this phenomenon see Goldstein, Guralnick, Howe and
Zieve, [Nonisomorphic curves that become isomorphic over extensions of
coprime degrees](https://doi.org/10.1016/j.jalgebra.2008.06.003).
The argument below is self-contained apart from standard curve theory.
No novelty claim is intended.

### Why all isomorphisms act on the same pencil

Over the algebraic closure, put t = c x¹⁵. The two roots of
t²+t+1 are distinct and nonzero, so the right side has 30 simple
zeros. It cannot be a cube, giving a geometrically integral cubic
cover. The only poles are at zero and infinity, of order 15, hence
unramified. Locally units have cube roots over the geometric completed
local rings since the characteristic is prime to three. At each zero
the ramification index is three. Tame [Riemann–Hurwitz](https://stacks.math.columbia.edu/tag/0C1B)
gives 2g−2 = −6 + 30·2 = 54, hence g = 28.

Two degree-three pencils give a map to the product of two projective
lines. Its degree onto the image divides three. Degree three makes
the two pencils equivalent because both projections of the image
then have degree one. Degree one would bound g by the arithmetic
genus (3−1)(3−1) = 4 of a divisor of bidegree (3,3), by adjunction.
Likewise a degree-two pencil would give a birational image of arithmetic
genus two, impossible. Thus these curves are nonhyperelliptic and
every isomorphism induces a Möbius transformation on the x-lines.
That transformation is unique by surjectivity, so is defined over
the field of the isomorphism.

### Recovering the two poles intrinsically on the line

Scaling x geometrically by a fifteenth root of c puts the branch
form in the common coordinates

    B = X³⁰ + X¹⁵ Z¹⁵ + Z³⁰.

This scaling fixes zero and infinity individually. A projectivity
preserving the reduced branch set takes B to a scalar multiple.
By the chain rule its binary Hessian determinant is also preserved
up to scalar (the change of variables contributes a squared determinant).
The second partials are 870 X²⁸ + 210 X¹³ Z¹⁵, its X,Z reversal,
and 225 X¹⁴ Z¹⁴. Their determinant modulo 151 is

    X¹³ Z¹³ [141 (X³⁰ + Z³⁰) + 56 X¹⁵ Z¹⁵].

The bracket has 30 simple roots away from the axes, since the
quadratic discriminant is 18 modulo 151 and 15 is invertible.
Zero and infinity are therefore the only multiplicity-13 roots.
This rules out additional base transformations, even geometrically.

### All base transformations and lifts

Write x′ for the coordinate on C(b). The only possibilities are
x′ = λx and x′ = λ/x. The unordered root pair of t²+t+1 is
invariant under inversion. A scaling preserving it must be one
because the sum of the roots is nonzero. Comparing b(x′)¹⁵ to t
or its inverse now gives the following exhaustive alternatives.

| Transformation | Required equation | Degree condition |
| --- | --- | --- |
| x′ = λx | λ¹⁵ = a/b = 6⁻³ | 5 divides n |
| x′ = λ/x | λ¹⁵ = 1/(ab) = 6⁻⁵ | 3 divides n |

In each row the normalized right side is identical after substitution.
Thus y′ = y gives a lift and the function-field isomorphism extends
to the smooth projective models. All other lifts differ by a cube
root of unity, since the ratio of their y-images has cube one.
These roots already lie in k. In particular each curve has exactly
30 geometric base symmetries with three lifts each. The full group
acts on 90 identifications. This realizes the periods in section 4
with three copies of its 30-label permutation.

For the degree column choose α¹⁵ = 6. Frobenius sends α to
6¹⁰ α = 38 α. The multiplier has order 15 since its fifteenth
power is one and its third and fifth powers are 59 and 32.
All fifteenth roots of unity belong to k. Hence the root sets
α⁻³ μ₁₅ and α⁻⁵ μ₁₅ have uniform periods five and three respectively.
The intersection of the two minimal fields is k, where no
identification exists. Strong Torelli (section 1) transfers the
criterion to polarized Jacobians because the curve isomorphism
underlying a rational polarized identification is unique up to
the separately determined sign and therefore Galois fixed.

## 7. Lowering the genus from 28 to 8

[pcc:unverified] For the exact degree pattern of §6 the general
nonhyperelliptic minimum lies between **4 and 8** by the arguments below.
It is **8** in the following family. Work in characteristic greater than
five with geometrically cyclic trigonal curves of genus at least three
having a unique geometric degree-three pencil, whose reduced automorphism
group on the pencil preserves some unordered pair of distinct geometric
points. Neither rationality of that pair nor a specified group order is
required. This family includes cyclic and dihedral reduced actions of
arbitrary tame rotation order. We impose no minimum number of branch orbits.

### Evidence and comparison

[Goldstein, Guralnick, Howe and Zieve](https://arxiv.org/abs/0801.4614)
ask for two minimal isomorphism extensions (Question 1.2). We require the
whole set of degrees. Their Theorem 1.3 gives existence, and Construction
4.1 with r = 3, s = 5 in characteristic prime to 30 gives hyperelliptic
genus 14. Their proof excluding other degrees uses the two shapes of
base map. Construction 4.3 uses characteristic two. Neither construction
gives a nonhyperelliptic minimum here. Theorems 1.5, 1.7 and 1.10 exclude
genera zero through two even without our nonhyperelliptic restriction.
Theorem 8.1 forces 15 to divide the geometric automorphism order for
genus above one, with order 15 itself excluded.

[Elkies, Howe and Ritzenthaler](https://arxiv.org/abs/1006.0822)
use their Lemma 2.1 on twists when all automorphisms are rational.
That simplification would be unsafe for an arbitrary base field here.
Their genus bound concerns prescribed Frobenius eigenvalues. The
present problem does not prescribe such a set. Citation retrieval
was partial (OpenAlex rate limit and Semantic Scholar throttling).
These are bounds derived here, with no priority or exhaustive literature claim.

**Audit of §6.** [pcc:unverified] The two Hessian coefficients there reduce to 141 and
56 and the discriminant to 18. The poles of order 15 are unramified
and the 30 simple zeros give genus 28. The two transformations give
45 lifts each, with periods 5 and 3. The pencil argument and the
order-15 multiplier check are consistent. To improve the bound, move
the factor of three from the base rotations to the deck transformations.
An inversion must then exchange the two branch colors, so retaining
the same color on both orbits would lose the required inversion action
on the deck group.

### A pair over F₃₁

For c,d nonzero define X(c,d) by the smooth projective model of

    y³ = d R(c x⁵),     R(t) = (t−1)/(t−3).

Take X(1,1) and X(3,1). The five simple zeros and five simple poles
give a geometrically integral separable cover with ten totally ramified
points and no other ramification. The normalization is smooth over
this perfect field. Riemann–Hurwitz gives 2g−2 = −6+20 = 14.
As in §6, genus above four guarantees uniqueness of the trigonal
pencil and excludes hyperellipticity.

After geometric scaling, the reduced branch form is
X¹⁰ − 4X⁵Z⁵ + 3Z¹⁰. Its Hessian determinant modulo 31 is

    X³Z³ (23 X¹⁰ + 23 X⁵Z⁵ + 7 Z¹⁰).

Indeed the outside coefficients are −4·90·20 and three times that,
and the middle one is 3·90² + 16(20²−25²). The quadratic discriminant
is 9 modulo 31. The unique multiple roots are the axes. By covariance
every possible base map has the form λx or λ/x. For t = x⁵, the
target argument must preserve {1,3}. A scaling of t can only be the
identity (the sum is nonzero), and a reciprocal map must be 3/t
(a map fixing both individually would require 1 = 9).

| Base map | Condition | Lift | Degree condition |
| --- | --- | --- | --- |
| x′ = λx | λ⁵ = 1/3 | y′ = μy, μ³ = 1 | 5 divides n |
| x′ = λ/x | λ⁵ = 1 | y′ = μ/y, μ³ = 1/3 | 3 divides n |

Indeed R(3/t) = 1/(3R(t)). Each listed substitution has an inverse
on function fields and extends to smooth projective models. Any other
lift over the same base transformation differs by a constant cube
root of unity. Thus there are 15 geometric identifications in each
row and no others. In particular the full geometric automorphism group
has order 30 by composition with any one identification. Its reduced
group preserves the two axes. Frobenius multiplies a fifth root of 1/3
by 3⁻⁶ and a cube root by 3⁻¹⁰. Since 3⁶ = 16 and 3¹⁰ = 25 modulo 31,
these factors have orders five and three. Both root-of-unity groups
are rational. Uniqueness of the base map and the distinct lift constants
make these the exact periods. Taking the union gives the required
criterion for all n. Strong Torelli transfers it to polarized Jacobians.
The initial trial X(3,3) fails because the factor 3 cancels the inversion
constant, giving the rational map (1/x,1/y).

### Why this family cannot do better

Suppose a smaller example exists in the stated family. Over the
algebraic closure the deck group N has order three. The unique pencil
makes N normal and the reduced group H acts faithfully on its base.
Section 8 of the cited paper forces 5 to divide |H|. Choose coordinates
on the preserved pair. The scalings form a cyclic group of order m,
of index one or two, so 5 divides m. Every branch point off the axes
has scaling orbit size m. Tame cyclic cubic ramification gives
r = g+2 branch points. Thus 5 ≤ r ≤ 9, m = 5, and there is exactly
one off-axis orbit of five points. The remaining zero, one or two
points lie on the axes. A cyclic H would give total order 15, excluded
by Theorem 8.1. Hence H is dihedral of order ten.

Each reflection permutes the single odd orbit, fixing a branch point.
Any lift fixes the unique point above it. The full group has order
30 prime to the characteristic, so its point stabilizer is cyclic
(the tangent action is faithful since the first nonlinear coefficient
of a nonidentity tangent-trivial series would add under iteration).
Thus the lift centralizes N. Reflections generate H, so N is central.

In fact G is the direct product N × H. Choose a lift of the rotation
of order five and of a reflection of order two, taking suitable powers
of initial lifts to kill their central parts. More explicitly, raise
them to powers six and three respectively. Conjugation by the latter
inverts the former, since there is a unique order-five lift of the
inverse rotation in its central coset. The resulting complement of
order ten is unique because every homomorphism H → N is trivial.
Both factors are characteristic (N is the unique Sylow 3-subgroup).

Apply the cocycle comparison of Theorem 6.1 to each factor separately,
allowing arbitrary Frobenius action. If the curves differ over k,
some factor has distinct classes over k which coincide over both
prime degrees. The theorem would force 15 to divide that factor's
order, impossible for 3 or 10. This completes the family lower bound.

### General lower bound including wild characteristic

Genus three would require a geometric automorphism of order five
by Theorem 8.1 and Cauchy's theorem. Quotient by that subgroup and
write h for the quotient genus. By Riemann–Hurwitz,

    14 = 10h + 4d.

Here d counts fixed points in tame characteristic. In characteristic
five the local different exponent is a multiple of four at least
eight. Indeed a generator acts on a uniformizer z with first nontrivial
term in degree j ≥ 2, since its linear coefficient is a fifth root of
unity. All four nonidentity powers have the same first nonlinear
degree by iteration. The local different exponent is the sum of the
four orders of σ(z)−z, by differentiating the minimal polynomial
of the uniformizer at z in the totally ramified complete local
extension. Thus each wild contribution to d is at least two.
The only numerical solution is h = d = 1. This excludes wild
ramification. In tame characteristic a cyclic degree-five cover
over the algebraic closure is Kummer. One branch point would mean
exactly one valuation of its defining function nonzero modulo five,
contradicting degree zero of a principal divisor.

Therefore **4 ≤ g ≤ 8** even if hyperelliptic curves are admitted.
Genera 4 through 7 remain undecided here outside the family. The
highest priority is genus four, where a cyclic order-five quotient
can have four tame branch points. The proof for the family cannot
be extrapolated to curves with multiple pencils or reduced groups
moving the axes. In particular the general lower bound assumes no
tame bound on the full group in characteristics three or five.

## Replay and scope

Run `bash proofs/abstract_descent/check-ambiguity.sh` using the
Lean 4.35.0 pin inherited from #2984. The script imports only Init through
[Ambiguity.lean](Ambiguity.lean), compares twenty-nine axiom reports and runs
fresh kernel replay. The initial unused positivity hypothesis and deprecated
rewrite were removed before the strict build.

* smallVariation and twoBlocks handle integer trace separation.
* counts checks the three finite totals by normalized coordinates.
* evenFactor checks the polynomial evaluation identity. higherTrace
  checks odd-power sign separation.
* affine, formula, orbit and noLeast check the group coordinate formula,
  iteration for every natural n and the divisibility obstruction.
* hessian and multiplier check the modular arithmetic in section 6.
  exactDegrees and incomparable check the divisibility criterion and
  the failure of a least admissible degree under divisibility.
* tenBranch checks the new Hessian coefficients and orders (the negative
  discriminant is 22). liftPeriods simplifies the two period conditions.
  genusThree and trigonalBound check the numerical ramifications of the
  genus formulas. cubeComponent checks a constant factor special case
  only. The arbitrary-action argument uses the published theorem.

The geometric identifications, the quotient argument, the group laws,
Newton identities and the abelian and nilpotent proofs remain outside Lean.
The original records and workspace pins are unchanged. Review is pending.

The lower-bound arguments and the geometric classification in §7
are written proofs. The minimum outside the specified family and
the classification of nonnilpotent groups with the divisibility
property remain open in this review.
