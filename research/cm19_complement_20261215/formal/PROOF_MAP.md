# CM19 formal coverage plan

1. **Structure above.** Init.Grind.Ring.Basic supplies Lean.Grind.CommRing and IsCharP for the universal polynomial laws, with Fin 7 from Init.GrindInstances.Ring.Fin. Init.Grind.Module.Basic supplies Lean.Grind.IntModule on each of the two additive groups. Use ordinary functions with explicit additivity and subtraction equations. No replacement group or geometric structure.
2. **Law.** Use ring normalization in characteristic seven, then additive normalization and rewriting of the given projections. No ready CM19 composite theorem in the local core files inspected. The shared crypto-lean checkout pin 74f8e91395ec7dddc457f858b7aca9b34fe1a7a4 uses 4.35.0 with Mathlib cfc55fc58714a59dc06e6e79edc6d1d95140d3c2. This self-contained cryptanalysis project uses its repository pin 4.34.1 and imports no shared-library declarations.
3. **Object.** F,G,N,R are the exact polynomials of DERIVATION.md evaluated in any characteristic-seven commutative ring, including polynomial rings. The group component concerns d,c,p1 push,p2 push,H3 push,w,b on points. It is conditional on the prior push–pull equations, the norm and additivity. Do not assume the new retraction or kernel.
4. **Assembly.** Check Fin 7 instances and the universal equations first. Then derive the retraction and two cross projections by expansion. Read off the exact graph on arbitrary points by applying p1, p2 and H3 pushes to the zero equality and cancelling. Conversely substitute the graph and map the triple through c.
5. **Unresolved bridge.** No formal smooth model, divisors, duality, geometric point instance, degree, ramification or finite flat kernel identification is supplied. Ring identities alone do not certify these. The written and native checks are separate.
6. **Order and fidelity.** Audit every declaration. The additive implications must hold without assuming coprimality, divisibility or absence of torsion. Only the coefficient equations use characteristic seven. No change to any existing source disposition.

## Declaration scope

| Lean declaration | Coverage | Missing bridge |
|---|---|---|
| CM19.sextic, target | Multiplication and target polynomial equations for every x in every characteristic-seven commutative ring | Local charts and smooth proper models |
| CM19.differentialNumerator, doubleFibre | Explicit derivative expression and factorization at x-coordinate four | Differential and ramification interpretation |
| CM19.mapTriple, projection | Additive maps and expansion of the complementary image | Geometric pushforwards |
| CM19.retraction, annihilation, firstProjection | Consequences of prior pairings, additivity and b composed with w being multiplication by five | Prior geometric pairings |
| CM19.graph | Exact equivalence on points for arbitrary groups satisfying the displayed laws | Identification of the group schemes |
| CM19.scalarRelation | Both directions of scalar equality for every natural scalar and every pair of inputs | Realization of c, d, w, b and r on the given models |

The group variables are E and J with additive module structure. The names l, r, h denote the first, second and H3 pushes. No evaluator, smooth model or computational advantage is formalized. The four coordinate equations are unconditional in their stated ring class. The remaining declarations are conditional algebraic implications. [pcc:unverified]

From the repository root use the pinned Lean 4.34.1 release and run

```sh
bash tools/lean/proof-gate.sh --out /tmp/cm19-audit research/cm19_complement_20261215/formal
python3 -m unittest tools.lean.test_current_corpus_gate.CoreLeanProjectControls
```

The native [audit](../lean-evidence/audit.log) includes eleven explicit declarations and the generated equation for delta. The [focused corpus gate](../lean-evidence/cm19-core.log) rebuilt the project and checked each explicit axiom listing. The twelve core-project checker controls passed. The only project registration change adds the library and its exact toolchain to CORE_LEAN_PROJECTS. No full historical corpus rerun is claimed. [pcc:unverified]

## Affine chart extension

CM19.poleUnits gives explicit multiplicative inverses of N, R (called V in Lean) and G when F vanishes. CM19.affineImage evaluates the exact target cubic for any point of the affine source and inverse t of F. Both live in the same characteristic-seven ring class as the first four identities. Neither result asserts the existence of a local parameter, a proper extension of the map or the group-scheme bridge. The first receipt above concerns the earlier module in d43ec6f3. See the [expanded audit](../lean-evidence-2/audit.log) and [expanded registration check](../lean-evidence-2/core.log). [pcc:unverified]

## H certificate reduction

The same characteristic-seven ring interface handles the conjugation of two base digits, the seventh-power twist, its squared multiplier, the norm scaling and the vanishing fixed component. The general module argument derives the sign of the solution from injectivity, equivariance and the sign of the data. Rank and equivariance for the particular fibre matrices still require the written argument and the finite controls. No field construction or geometric torsion instance is imported.

## J generic kernel certificate

[Generic.lean](CM19/Generic.lean) works uniformly in any commutative ring of characteristic seven. In particular take the polynomial ring in W over F7[X]/m. The displayed equations hold as polynomial identities including repeated factors, because the variable W is unrestricted in every such ring. The tangent calculation uses a unit 2Y. Results still require the conventional geometric interpretation of the elliptic group law and of the principal divisor.

| Declaration | Polynomial content |
|---|---|
| tangentCriterion, simpleDivisorRoots | The doubling abscissa test is equivalent to m(X)=0 under the slope and curve laws. The derivative of m is a unit on its zero scheme. |
| graphUnits | Inverses of f, the secant denominator, both leading coefficients, the norm multiplier and the ordinate factor |
| graphSecant, graphOnCurve | The secant through πQ and −Q gives these coordinates, which satisfy the target equation |
| firstCongruence, secondCongruence | Explicit cubic quotients before monic normalization |
| normCertificate | The full norm after clearing the two unit leading coefficients |

The [second Rust receipt](../generic-j2/tests.stdout) prints the quotient polynomials and inverses. Lean checks the values directly with ring normalization. No native Rust arithmetic is trusted by the proof.

## K mixed product

CM19.mixedInverse derives the left inverse from the original pairing data, additivity and bw = 5. CM19.triangularChange factors the two-cubic map into a shear, a triple and the mixed map. CM19.mixedRecompose derives the opposite inverse conditional on surjectivity. The equal-dimension geometric argument for surjectivity and the pullback polarization remain written mathematics.

## L iterates

[Chain.lean](CM19/Chain.lean) gives the geometric sum identity, the exact power of the triangular map, the kernel equivalence for every depth, the conserved linear combination and the fifth return on groups of exponent dividing eleven. The identification with the conjugated Jacobian map uses the pairing and surjectivity arguments in K. Degree and separability rely on the geometric interpretation.

## M kernel fields

[CM19/Lift.lean](CM19/Lift.lean) proves the fourth-power factorization and norm, the exact cubing formula, its iteration, invertibility of the normalized factor in characteristic three and the residual exponent expansion. The argument that a lifted endomorphism is invertible on E[3ⁿ] by its reduction, the rank-two description, and counting the kernel are external. [pcc:unverified]

## N primitive lines

[Lines.lean](CM19/Lines.lean) checks anisotropy for every pair in Fin 3 by kernel reduction, the norm identity and the integral decoder identity in a commutative ring. The existence of the two integer Bézout pairs and the specialization to the endomorphism ring are justified separately in the text.

## O endomorphism slopes

The slopeIdeal lemma checks both ideal inclusions by explicit linear combinations. exceptionalResidue characterizes the vanishing class in characteristic three. slopeDecoder converts the two Bézout identities into a left inverse. Neither local chart enumeration nor the rank-two torsion identification is assumed to be formalized.

## P quartic projection

Trace.lean derives the trace scalar from the characteristic equation. On imposing the quartic fixed-point relation it derives an annihilator and checks both complementary idempotents, their orders as annihilation bounds and the Frobenius-fixed image. The counts and eigenspace identification are external.

## Q alternating chain

Alternate.lean checks the iterated matrix coefficients using formal ring elements for both inputs, the determinant recurrence, the modulo-three coefficient pair and the elimination identity. To read off the matrix columns one may take the two basis vectors. The passage to geometric torsion and the inverse second projection relies on the written argument.

## R kernel histories

History.lean verifies the two graph preimage rules, the next second coordinate, first common digit, separating digit and exact difference identities. The induction with valuations, identification of geometric kernels and surjectivity cancellation use the written argument. [pcc:unverified]

## T collision

Collision.lean expands both words in the original coordinates, proves the scaled difference and square of its factor, checks the graph criterion under annihilation by nine and factors the characteristic polynomial modulo eleven. The companion identification and coprime torsion decomposition are written arguments. [pcc:unverified]

## U and V first collisions

Boundary.lean verifies the adjugate step, the complementary letter law and its generalization to an arbitrary list. It checks all four final products, handles coordinate subtraction and derives equality of the two boundary words in every ring satisfying the displayed modulus. The argument that no earlier collision exists and the necessity of the prefix rule remain external. [pcc:unverified]

## W joint action

Boundary.lean proves both length-five differences and propagates their factors through an arbitrary prefix, its mirrored complement and two last letters. Classifying all possible middle blocks uses S. The precision bound and the valuation comparison use the written argument. [pcc:unverified]

## X original coordinates

Boundary.lean proves the complementary-pair identity, the four terminal factorizations and their explicit inverses using only wb=5. Applying the ring identities in the commutative Frobenius subring, iterating the pair identity and identifying the geometric kernel are written steps. [pcc:unverified]

## Z retraction

Trace.lean formalizes preservation of repeated addition and the obstruction from a nonzero divisible input for arbitrary zero-preserving additive maps. It also checks the scaled trace identity in a commutative ring. Irreducibility, point arithmetic, field inclusions and the Frobenius interpretation remain computational or written. [pcc:unverified]

## AA valuation step

Trace.lean checks the exact binomial factorization for a single lift and the correction factor modulo eleven. Hensel lifting, point counts, cyclicity, the subgroup argument and the relative trace construction remain written. [pcc:unverified]
