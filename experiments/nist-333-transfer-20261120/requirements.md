# Requested scope

The request is to finish the open work identified in the 2026-11-19 status
review of the NIST genus-three `(3,3,3)` isogeny lead.

| Requirement | Acceptance evidence |
|---|---|
| Reproduce the NIST mod-3 eligibility claim | Exact NIST parameters, Frobenius action on `E[3]`, exhaustive Lagrangian enumeration, and negative controls for the other NIST prime curves |
| Produce explicit P-224 and P-256 kernels | Torsion-field definitions, exact 3-torsion basis points, three kernel generators, 27-element/rank/isotropy/transversality checks, and Frobenius-stability checks |
| Establish subgroup preservation | Proof that the prime-order NIST subgroup has trivial intersection with a 3-primary kernel and a conditional dual-isogeny recovery certificate |
| Construct the genus-3 quotient and explicit point map | Plane-quartic equation over the working field, executable `(3,3,3)` isogeny, homomorphism tests, dual-composition test, and exceptional-point accounting |
| Audit the repeated-product specialization | Complete scalar-diagonal subgroup census, stronger candidate selection where available, bounded complex-fiber theta controls, and an explicit statement of the remaining `End(E)`-linear/finite-field gap |
| Assess computational advantage | Pollard-rho comparison, Tian destination-cost model, construction/transfer/recovery accounting, and explicit separation of measured from modeled evidence |
| Preserve a reproducible handoff | Commands, inputs, outputs, tests, source links, environment manifest, obligation table, and every remaining blocker |

No production key-recovery or discrete-logarithm campaign is in scope. Public
curve structure, bounded algebraic checks, and cost modeling are in scope.

## Owner continuation, 2026-11-29

The following six requirements are additive and are not discharged by the
existing Kummer-level or theorem-level evidence.

| # | Requested deliverable | Acceptance evidence | Starting state |
|---:|---|---|---|
| 1 | Construct the P-224 map `E^3 -> J_C` on the accepted quartic | Exact Tian theta-function basis match; source-image roots; signed effective divisors; interpolated global formulas; held-out and mutation checks | `partial`: 23 source fixtures have 276 verified ordered roots and 46 divisor candidates. Both lifts of every retained fixture replay the localized eleven-equation system and Kummer image with exact destination-Jacobian rank six. All 23 selected classes reconstruct from three basis images, and a fresh translated-Kummer replay evaluates both source signs against both neighbor signs on every anchored edge. Independently of those finite root counts, the chart identity, Riemann--Roch, and retained level-2 bridge certify the generic unordered fiber as exactly `{D,-D}`. A fixed-minor rational translated-class atlas covers the 24 retained `+P` candidate translations with 22 `Q`-chart rows, a secondary `P:selected` chart, and an exact `P:alternate` identity branch; all 12 selected rows match their frozen neighbors. A dedicated exceptional branch also maps all 27 selected-kernel elements to exact destination zero. The atlas still consumes an already recovered Tian divisor candidate. The fixture root census remains producer-supplied, and source-only divisor recovery/sign selection, the remaining exceptional charts, and a global signed identity remain open |
| 2 | Verify the correspondence end to end | Actual-group-law homomorphism checks; exceptional/projective/closed-point cases; exact selected 27-element kernel; executable `pi^dagger pi=[3]` and `pi pi^dagger=[3]` | `partial`: direct evaluation of every selected-kernel element reaches the base quotient fiber and strict signed lookup returns exact Khuri--Makdisi zero; zero laws pass by actual class equality and a transverse 3-torsion control is distinguished. The conditional polarization theorem, generic unordered `{D,-D}` theorem, inverse-orbit checks, 23-fixture three-basis actual-group-law replay, all 23 finite translated-Kummer decisions, candidate-consuming rational translated-class atlas, and one executable identity exception also pass. No source-only signed correspondence, global exceptional coverage, transpose, or executable composition exists |
| 3 | Build practical quartic-Jacobian arithmetic and NIST-subgroup retraction | Rational reference divisor; signed divisor encoding; addition/negation/scalar multiplication; map evaluation; inverse/retraction on fixed NIST-subgroup fixtures | `partial`: an explicit conic base divisor and local exact Khuri–Makdisi backend encode all 46 interpolation candidates at rank 14, execute the 18-relation orientation graph, reconstruct all 23 retained classes plus their negatives from three basis images, freshly execute 46 candidate-plus-anchor additions with 92 neighbor-sign comparisons, and evaluate a rational candidate-plus-anchor atlas including the identity. Source-only generic map evaluation, the remaining exceptional charts, scalar subgroup fixtures, and retraction remain open |
| 4 | Reconstruct P-256 separately | Independent non-scalar-Frobenius theta reconstruction, descent, marking, bridge, signed roots, and map checks; no P-224 marking reuse | `partial`: local quartic/28-bitangent descent and portable marking-receipt replay pass; exact admitted bridge run and signed map are open |
| 5 | Search only complexity-changing mechanisms | Either a rigorously typed smaller-base-field transfer preserving the NIST subgroup, or a genus-3 relation algorithm with complete modeled exponent `<1/2`; matched full-cost controls before any performance claim | `open`: standard same-field Tian/Diem route is already refuted against rho |
| 6 | Independently certify the quotient | Frobenius polynomial of the descended quartic's Jacobian computed independently of theta reconstruction and matched coefficientwise to the polynomial of `E^3` | `partial`: expected polynomial is recorded; independent quartic point counts are open |

Every row remains [pcc:unverified]. A developer test, generated polynomial
system, local descent, or merged PR advances only its named interface; it does
not by itself satisfy the corresponding row.

The signed-fixture ladder now extends to 23 exact source inputs. Eighteen
destination additions orient all nineteen non-retained signs without
interpolation, including both sets of four held-out signs. The weight-three
rational, weight-four polynomial, and shared-denominator weight-four rational
models are each rejected by all 24 applicable held-out coordinates after exact
training replay. Empirical degree escalation has stopped. The symbolic source
pass supplies factored weight-at-most-54 coordinates and a localized Tian graph
presentation. Exact replay now shows 23 reduced two-lift finite fibers and a
single finite separator. A separate three-basis replay reconstructs all 23
selected destination classes and their inverse lifts by exact group arithmetic
and rejects two prospective mutations. The anchored-Kummer follow-up gives a
conditional generic uniqueness lemma and covers all 23 finite fixtures with
coefficient-derived translated edges while rejecting three more mutations. A
fresh exact replay now implements those 23 finite translated-Kummer decisions,
testing both source candidates against both neighbor signs and rejecting three
arithmetic controls. The exact chart identity, Riemann--Roch argument, and
retained rank-eight destination bridge now certify the generic unordered
degree as `{D,-D}` without using that finite census as the proof. A fixed-minor
experiment then retained the honest 22/24 single-chart boundary and closed its
two `P` rows with a secondary selected chart plus the exact identity branch.
It still consumes a Tian divisor candidate and does not independently
recompute the fixture Gröbner census or recover/select that divisor from source
coordinates. That source-only recovery is the next discriminating gate,
followed by the remaining exceptional/projective fibers and the transpose with
both multiplier-three compositions. The selected kernel is now exact only in
its dedicated strict signed-backend branch; that does not supply the generic
source map.
