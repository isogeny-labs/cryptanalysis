# Lane 9b frozen protocol — global interfaces and scalar readout

Frozen 2026-12-10 before any Lean build, exact-check replay, or report generation.
This is a deterministic literature/proof study. No randomized experiment, timing
benchmark, cloud job, Sage job, or new numerical curve census is authorized by
this protocol.

## Question and acceptance criterion

Determine whether a public coordinate-only input $(E/\mathbb F_p,G,Q)$ admits a
uniform elliptic-surface/function-field, height/lattice, generalized-Jacobian,
or $p$-adic lifting interface whose specialization recovers $d\bmod r$ with
$Q=[d]G$. A positive answer must supply all of:

1. a surface or group extension and sections constructed only from public curve
   coordinates, with no scalar or generating endomorphism supplied;
2. exact good-specialization compatibility with the order-$r$ subgroup;
3. a target-link certificate: after quotienting by target-independent
   relations, a nonzero target coefficient modulo $r$;
4. explicit bounds on section heights, lattice dimension, candidate lifts and
   construction/selection cost; and
5. an independent $[d]G=Q$ check on a finite public control.

A planted global integer relation, a rank/count alone, or a known-scalar fixture
is not acceptance. If no such interface is found, the required output is the
precise missing target-link interface and its next proof obligation.

## Frozen predictions and falsification

- **P1 (literature).** July–December 2026 elliptic-surface and certified-lattice
  work supplies ranks, lattices, section moduli, or generators in special
  families, but not the coordinate-only target-link certificate above.
  Falsifier: a primary source supplying all five acceptance items.
- **P2 (best internal candidate).** Ulmer's marked Legendre trace gives a
  coordinate-driven target representation, but generic section identities do
  not read out the scalar. The missing object is a target-bearing row whose
  target column is outside the auxiliary column space after specialization.
  Falsifier: such a row constructed from coordinates with bounded cost.
- **P3 (generalized Jacobians).** Recent internal censuses count smooth
  divisors; they do not select an independent relation. A multiplicative-kernel
  scalar readout is MOV/Frey–Rück followed by a finite-field DLP, not a new
  selector. Falsifier: a prime-order relation not projecting faithfully to the
  elliptic curve and not reducing to the kernel DLP.
- **P4 ($p$-adic lifts).** A canonical ordinary-curve lift does not canonically
  lift an arbitrary point to a non-torsion global point. The prime-to-$p$
  torsion lift is homomorphic but has zero height and retains the original DLP.
  Falsifier: a target-dependent homomorphic non-torsion point lift with a
  compact jointly decodable defect family.
- **P5 (linear algebra).** For consistent equations $A x+k b=c$ over a field,
  the scalar $k$ is unique exactly when $b\notin\operatorname{range}(A)$.
  This is the selector criterion used in the report; it is not a speed claim.

## Frozen public inputs and controls

- Public toy control from `crypto:research/elliptic_surface_relations_20261208/NOTE.md`:
  $E/\mathbb F_{43}:y^2=x^3+7$, $P=(2,12)$ of order $31$, and public target
  coordinates $Q=(34,40)$. The archived scalar $14$ is evaluator-only grading
  material and is never a solver input. The transfer family has
  $S=(2,12+u)$, $T=(34,40)$ and $A(u),B(u)$ determined by
  $2A+B=(12+u)^2-8$ and $34A+B=40^2-34^3$.
- Existing exact records only: the same directory's `RECOVERY.md`, `ULMER.md`,
  `FOLLOWUP.md`, `SHARED_GEOMETRY.md`, and the two
  `generalized_jacobian_*` result directories. Their reported outcomes are
  attributed, not independently re-measured here.
- Negative control: target-free rows must have zero target-rank increment.
  Positive control: a supplied target-only row must recover and verify on the
  toy curve. Planted global relations are excluded from success evidence.
- Pairing-friendly panel reference: for $r\mid p^2+1$, $p^2\equiv-1\pmod r$,
  hence $\operatorname{ord}_r(p)=4$. Any such row must name MOV/Frey–Rück into
  $\mu_r\subset\mathbb F_{p^4}^{\times}$ and the remaining finite-field DLP in
  $\mathbb F_{p^4}^{\times}$; Pollard rho alone is not the correct reference.

## Mathematical check to be performed

Formalize P5 in Lean 4 as two directions: independence of $b$ from
$\operatorname{range}(A)$ implies uniqueness of $k$; membership of $b$ in that
range gives a second solution with $k+1$. Build with the shared crypto-lean
pins, audit `#print axioms`, and run `leanchecker --fresh` if the standalone
module can be built without modifying crypto-lean. No elliptic-surface geometry
is asserted in Lean; the proof map must state that boundary explicitly.

## Sources and search plan

Use research-kb first, including negative forms, then primary arXiv/ePrint
sources. Review DJPT certified Néron–Severi work, Elkies's explicit rank-17 K3
fibration, Park's section-moduli/rank-jump work, Bao's special-family generator
formula, generalized-Jacobian extension DLP work, internal DJPT/Ulmer records,
and canonical-lift limitations. Record source IDs and repository paths. A search
miss is not evidence of absence.

## Resource and stop rules

- No paid cloud, no Sage, no benchmark, no PCC claim, no PR, no branch push, and
  no edit outside the lane9b paths plus the gitignored resume file.
- Lean compilation is the only new executable mathematical check. Report and
  diagram generation is non-arithmetic glue.
- Stop after P5 is checked and each key question has a cited answer, or record
  the exact missing dependency. Do not turn a bounded literature search into an
  impossibility theorem.

## Administrative note

`conductor_check_conflicts` was called before edits. Initial attachment attempts
to T-171 reported the parent's own broad scopes. The coordinator then redirected
this lane to T-173 and to the execution-only paths
`research/prime_field_relation_execution_20261210/lanes/lane9b/` and
`research_notes/prime_field_relation_execution_20261210/lane9b.md`; the old
search paths are no longer used. The new conflict check returned `allow`.
`coord_start_work(attach_to="T-173")` was attempted twice but returned internal
error 500, so no valid lease is claimed. Writes remain restricted to those two
lane9b scopes and `.resume/RESUME.md`; no `docs/ACTIVE.md`, PR, or ordinary push.
