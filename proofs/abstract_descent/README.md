# What forces the quadratic obstruction?

[pcc:unverified] Proof review for [#2981](https://github.com/isogeny-labs/cryptanalysis/pull/2981).
The [#2979 index](https://github.com/isogeny-labs/cryptanalysis/blob/5a32180b5fd8e7d55c2f381d52537d69f6b5b4cc/tools/p224_evidence/README.md)
locates the historical inputs. Its offline comparison matched four snapshots
and 264 file versions. This review takes the reported computations as premises.
It supplies no independent verdict on those computations.

## 1. Descent by the action on identifications

Let A be a principally polarized abelian variety over a finite field k of
odd characteristic. Let J be the canonically polarized Jacobian of a smooth
geometrically connected nonhyperelliptic curve C of genus three over k.
Assume geometric polarized isomorphism, trivial geometric curve automorphisms
and distinct Frobenius traces on rational Tate modules at a prime away from
the characteristic. All abelian variety isomorphisms preserve the origin.

By [Milne, Jacobian Varieties, Theorem 12.1](https://www.jmilne.org/math/xnotes/JVs.pdf),
a polarized automorphism of J acts on an Abel image through a curve
automorphism, a sign and a translation. Taking differences removes the
translation, and these differences generate J. Thus only identity and
inversion remain. They are distinct since multiplication by two is nonzero.
The geometric identifications I from A to J consequently form a two-element
set with a free involution given by postcomposition with inversion.

Here is a descent argument via the finite set I. Every identification is
defined over a finite extension by finite presentation. Its stabilizer is
open, so the action of the procyclic Galois group on I is determined by one
Frobenius permutation F. By Galois descent of morphisms a fixed element
would be defined over k and intertwine the two Frobenius operators, forcing
equal traces. Thus F exchanges the elements. As a finite Galois set I
corresponds to the single quadratic point Spec k₂. In particular an
identification over the degree n extension exists exactly for even n.
This argument uses only inequality of the traces and no choice of sign
for a starting identification.

For either element i, F(i) = [−1] ∘ i, so i⁻¹F(i) = [−1] on A.
Inversion commutes with every group isomorphism and is rational. Changing
i to its negative leaves the cocycle unchanged. Twisting the action by
inversion makes both identifications fixed. This gives the central
quadratic twist class. Equivalently the transported Frobenius operator
is the negative of the original one, giving opposite traces and
L_J(T) = L_A(−T) with L(T) = det(1−TF). Either convention for the
Galois generator gives the same permutation on I.

**Why this obstructs being a Jacobian over k.** Suppose A were the
canonically polarized Jacobian of another k-curve D. Geometric Torelli
would give a geometric curve isomorphism D → C. Triviality of Aut(C)
makes that curve isomorphism unique, hence fixed by Galois. Descending it
and taking Jacobians contradicts unequal traces. This step rules out
every curve form, beyond ruling out an identification with this J.
Over k₂ the obstruction vanishes. The conclusion concerns the specified
polarization.

**Evidence boundary.** [#2784](https://github.com/isogeny-labs/cryptanalysis/pull/2784)
reports the stored curve polynomial. [#2927](https://github.com/isogeny-labs/cryptanalysis/pull/2927)
reports the sign comparison and cubic descent. The trace of the quotient
agrees with its source by isogeny invariance of rational Tate modules.
The two input traces in [#2929 §6](https://github.com/isogeny-labs/cryptanalysis/blob/61d8543018cf4a46bccd717962c5988b108d8343/research/p224_gradient/REPORT.md)
are opposite nonzero integers. The proof above is conditional on those
reports and the geometric premises below. An odd extension cannot remove
the swap. Equality of even power traces alone would not show that.

## 2. Which uniqueness statement holds?

Write q : X → A for a fixed separable quotient in dimension three,
with principal polarization λ on X. Assume the kernel is a rational
subgroup scheme of order 27 in X[3], isotropic for the pairing of 3λ,
and characteristic different from three. Rationality here means Galois
stability. Section 1 of #2929 reports these inputs.

* **Existence.** Apply [Milne, Abelian Varieties, Proposition 16.8](https://www.jmilne.org/math/xnotes/AVs.pdf)
  geometrically. The degree is prime to the characteristic, the kernel
  lies in ker(3λ), and the pairing restricts trivially. Hence
  qᵛ μ q = 3λ for a polarization μ. Degrees give
  27² deg μ = 3⁶, so μ is principal.
* **Uniqueness for this pullback.** For two solutions subtract and
  cancel the surjective q on the right. The difference then maps A
  into the finite kernel of qᵛ. A connected reduced abelian variety
  has only the zero group morphism into this finite group scheme.
  Thus μ is unique. Its Galois conjugates solve the same equation,
  so it descends. This concerns a homomorphism to the dual. Translating
  an ample line bundle leaves that homomorphism unchanged.
* **Geometric identification.** Uniqueness of μ gives no identification
  with J by itself. Sections 2–4 of #2929 invoke the genus-three
  Schottky theorem for indecomposable principally polarized varieties,
  Riemann singularity and theta parity, then reconstruct the canonical
  quartic. The reported count of 28 simple zeros excludes the product
  case (at least 34) and the hyperelliptic case (an extra effective
  even characteristic). The comparison depends on a common labeling
  and frame, the ranks and nonsingularity of the conics, and nonzero
  dual equations proportional to the stored quartic. These are premises
  from the gradient report and its source. The short transcript alone
  does not list every coefficient comparison. The cited classical
  theorems and their characteristic hypotheses remain outside Lean.
* **Automorphisms.** Section 5 reports distinct invariants for 63
  complexes. This step needs only invariance under projectivities,
  not completeness of the invariant. Distinct signatures force a
  permutation preserving them to fix every difference. An affine action
  with identity linear part is translation. The reported zero period
  group of the odd set kills that translation. Fixing a projective
  frame gives identity on the canonical plane. This reasoning depends
  on the complexes actually being indexed by the geometric differences
  and on the faithful canonical embedding. It would be circular to
  infer the identification from the automorphism count alone.

### Checks on weaker statements

* On a product of two elliptic curves with product polarization, changing
  the sign on only one factor gives a polarized automorphism besides
  global ±1. Even a unique prescribed pullback (take the identity quotient)
  allows more than two identifications.
* On an elliptic curve the kernel of multiplication by three lies in
  the three-torsion but the full pairing there is nontrivial. A pullback
  of a polarization through that map has degree divisible by 81, whereas
  the triple of a principal polarization has degree 9. Containment alone
  cannot replace isotropy.
* At trace zero the identity and a quadratic sign change give the same
  trace. For example y² = x³ − x over F₇ has eight points by pairing x
  and −x in the character sum. Even the identity comparison satisfies
  “opposite traces” in this case. This example tests the trace inference
  only. At the abstract level a two-element set with identity action
  and invariant zero also satisfies all the pair conditions.
* On a hyperelliptic Jacobian the hyperelliptic involution induces
  inversion. The curve itself can be twisted by that involution, so a
  sign twist can still be a Jacobian over the ground field.

## Lean scope and replay

Run `bash proofs/abstract_descent/check.sh` with Lean 4.35.0 on PATH.
The pin matches [crypto-lean at the workspace revision](https://github.com/aburan28/crypto-lean/blob/efef537ef5c3a63a9b70fcfbeb6281faa1562e8a/lean-toolchain).
Only bundled Init is imported. The script compiles in a temporary output
directory, compares all seven axiom reports with [axioms.txt](axioms.txt)
and replays the module with Lean's bundled checker in fresh mode.

[Descent.lean](Descent.lean) models a freely paired exhaustive set.
Each result about an identification quantifies over an element, so
geometric existence is external. The invariant hypothesis says a fixed
element forces equality. It does not prescribe the permutation.

| Declaration | Implication |
| --- | --- |
| involutive, action | The free pairing squares to identity and unequal invariants force the swap. |
| descent, oppositeTraces | The fixed powers are exactly even. Opposite nonzero traces give minimal positive degree two. |
| twistedFixed, traceSign | Twisting cancels the swap. The separate integer sign lemma distinguishes a negated nonzero trace. |
| uniquePullback | Two injective composition operations on Hom sets give uniqueness. The geometric cancellation arguments are above. |

The compiler reports only standard foundations (propext, Classical.choice
and Quot.sound) or no axioms. Neither Galois descent, geometric
existence, torsion calculations, the action on Tate modules nor Torelli
is formalized. No arithmetic experiment was run. An initial elaboration
failed because the pair parameter was implicit in the proof only.
Explicit inclusion fixed it. The cancellation lemma uses Hom sets
because a dual isogeny need not be injective on points.
