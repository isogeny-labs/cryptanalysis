# The Torelli sign and three descent questions

[pcc:unverified] [Draft #2984](https://github.com/isogeny-labs/cryptanalysis/pull/2984)
continues [#2981](https://github.com/isogeny-labs/cryptanalysis/pull/2981).
The sign determines when **some** Jacobian model exists. A prescribed
model and a chosen identification carry additional descent data.
The examples below are abstract finite actions and representations.
No realization of their groups or matrices by a curve is asserted.

## 1. Changing an identification

Let k be a finite field of odd characteristic, F its arithmetic Frobenius,
and C/k a smooth projective geometrically connected nonhyperelliptic curve
of genus at least three. Let J be its canonically polarized Jacobian and
A/k a principally polarized abelian variety geometrically isomorphic to J.
All identifications here preserve the origin and polarization. Put
H = Aut(C over the algebraic closure), with its actual Galois action σ.

[Milne, Jacobian Varieties, Theorem 12.1](https://www.jmilne.org/math/xnotes/JVs.pdf)
gives a unique sign and curve isomorphism for a polarized Jacobian
isomorphism over the algebraic closure in this case. Taking differences
of Abel images removes translations. Since the differences generate J,
functoriality and uniqueness give Aut(J) = {±1} × H. This splitting
is Galois equivariant because inversion is rational and the curve action
is functorial. Nonhyperellipticity matters here. In the hyperelliptic
case inversion is already induced by the curve involution.

Use an identification i from J to A and write c = i⁻¹ F(i) = (s,h).
For i′ = i b the new representative is

    c′ = b⁻¹ c F(b).

Writing b = (t,u) gives c′ = (s, u⁻¹ h σ(u)). The sign is unchanged,
even when σ moves u. The full representative can change. For successive
Galois elements the cocycle identity projects to multiplication of signs,
so the projection is a continuous character. No commutativity of H
enters. This is the content of Fields.invariant for the displayed change
law, with true denoting negative. The group splitting and cocycle identity
are mathematical inputs to Lean.

**First decision.** The sign survives. The strongest next question is
whether it determines the field for a prescribed J. This takes priority
over classifying groups H because it tests the scope of the conclusion.

## 2. Three fields over the same finite base

Let kₙ have degree n > 0 over k. The representative at Fⁿ is
(sⁿ, hₙ) where hₙ = h σ(h) ⋯ σⁿ⁻¹(h). Set f(u) = h σ(u).

| Object sought over kₙ | Necessary and sufficient condition |
| --- | --- |
| Any smooth curve whose polarized Jacobian is A | sⁿ = +1 |
| A polarized identification from this J to A | sⁿ = +1 and some u satisfies fⁿ(u) = u |
| The identification i b, with b = (t,u) fixed | sⁿ = +1 and this u satisfies fⁿ(u) = u |

For the first row, a curve D realizing A would be geometrically
isomorphic to C by Torelli. Choose a geometric curve isomorphism from C
to D. Composing its induced map with the kₙ-identification to A gives a
representative whose cocycle on the subgroup comes from curve
automorphisms. Its sign is positive, so invariance gives necessity.

[pcc:unverified] Conversely if the sign restricts trivially, the entire restricted cocycle
takes values in H. Twist C by this curve descent datum. For clarity,
choose a finite Galois extension defining i and the automorphisms.
The action on the curve is the usual semilinear action followed by the
curve cocycle. The cocycle law makes it an action. It descends effectively:
the canonical embedding exists by nonhyperellipticity, the action on
canonical sections is semilinear, and its invariant homogeneous ideal
descends degree by degree by vector-space Galois descent
([Stacks, Lemma 35.6.1](https://stacks.math.columbia.edu/tag/0CDR)
on the spectrum of the field). Multiplication descends by functoriality.
Projectivizing the descended graded ring gives a curve with the required
base change. Smoothness and geometric connectedness follow after base
change. The induced polarized Jacobian datum is exactly the one carried
by i, so i descends from this twisted Jacobian. This proves sufficiency.
For comparison see [Meagher, Torelli revisited, introduction](https://arxiv.org/abs/0711.0415)
and [Serre's appendix to Lauter, §7.3](https://arxiv.org/abs/math/0104086).
The latter treats a special genus-three setting. We use the descent
argument above for the general case.

For the other rows Frobenius sends the label b to c F(b), hence its
action on labels is (t,u) ↦ (st,f(u)). Galois descent of morphisms
reduces definition to being fixed by Fⁿ. This gives the last two rows.
For the middle row the least degree is the minimum orbit length on
labels. The admissible degrees are the **union** of multiples of orbit
lengths. A least numerical degree need not imply a least field by
inclusion for a general finite permutation (consider disjoint cycles
of lengths two and three). We make no geometric claim from that warning.

**Separation example.** Let H be additive C₃ × C₅, σ(a,b) = (a,2b),
h = (1,0), s negative. The action is continuous since it factors through
the cyclic group of order 12. Changing the identification by (0,1)
moves h to (1,1). The sign resets every two steps. Translation on C₃
requires a multiple of three, and zero in C₅ is fixed. Thus the first
two least degrees are 2 and 6. Choosing (0,1) in H forces a further
multiple of four, since 2 has order four modulo five. The third least
degree is 12. This tests all three conditions in one abstract torsor.

Fields.splitAction, fixed and prescribed give the general iteration and
quantifier statements. Fields.signPeriod handles the sign alone.
Fields.movedComponent and distinctDegrees check the example, including
all 30 labels over one period and the return of the full action at 12.
The first attempt to decide quantified products lacked a Decidable
instance. Explicit finite coordinate quantifiers let the kernel check
the whole period without an external evaluator.

**Second decision.** Since the three conditions separate, the next
priority is to test whether trace alone can identify even the first one.

## 3. Opposite nonzero traces can misidentify the sign

Take an abstract direct product C₂ × C₂ with central inversion z acting
as −I and the auxiliary generator h as diag(1,1,−1). Give the group
trivial Galois action. Let T = diag(1,−1,1) commute with both.
Then tr(T) = 1 while tr(hT) = tr(zT) = −1. The former twist has positive
central sign and the latter negative. In fact their diagonal entries
differ only by permutation, so even all power traces coincide.
Fields.oppositeLabels checks the concrete trace collision and distinct
matrices. Fields.traceCollision covers an arbitrary nonzero second
block trace when the first block trace vanishes. These matrices are
abstract linear data, with no Weil or Jacobian hypotheses. They refute
an inference from representation data under these weak assumptions.
They leave the two-element argument of #2981 intact.

**Next questions in order.** First determine when the lengths of affine
orbits on a finite group admit one common least orbit dividing every
other length. The permutation warning above does not decide that
question. Second, investigate which extra geometric hypotheses exclude
the trace collision. Neither question is settled by these finite examples.

## Reproduction and limits

Run `bash proofs/abstract_descent/check-fields.sh` with the pinned
Lean 4.35.0 on PATH. The pin matches workspace 6fa797b174d753940d88b2935ad1f11b361f182b
at repos/crypto-lean efef537ef5c3a63a9b70fcfbeb6281faa1562e8a.
The module imports only Init. The script compares nine axiom reports
with [fields-axioms.txt](fields-axioms.txt) and runs a fresh kernel replay.
Only propext, Classical.choice and Quot.sound occur. See
[Fields.lean](Fields.lean) for exact statements. The formal layer covers
sign algebra, finite actions and arithmetic examples. Torelli, descent
effectivity and the connection to geometric objects remain written proofs.
Independent human review is pending.
