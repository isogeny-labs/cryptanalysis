# NIST (3,3,3) destination Weil marking and dual correspondence

- **Status:** `investigating` [pcc:unverified]
- **Kind:** implementation gap; proof/certificate gap; access/tool limit
- **Affected work:** [NIST transfer report](../experiments/nist-333-transfer-20261120/report.md), [destination bridge protocol](../experiments/nist-333-transfer-20261120/DESTINATION_WEIL_BRIDGE_PROTOCOL.md), [signed lift protocol](../experiments/nist-333-transfer-20261120/SIGNED_LIFT_PROTOCOL.md), [polarized dual protocol](../experiments/nist-333-transfer-20261120/POLARIZED_DUAL_PROTOCOL.md), merged PRs #2145/#2155/#2160 and follow-up draft PR #2173
- **Next action owner:** Codex / NIST transfer task
- **Last updated:** 2026-11-29

## Problem

The fixed P-224/P-256 `(3,3,3)` quotient candidates do not yet have a
destination level-2 Weil basis tied to Tian's eight good functions, a signed
source-image divisor lift, or a NIST-specific global correspondence whose
transpose can execute and check `pi^dagger pi=[3]`.

The current construction fixes exact 27-element kernels, quotient theta data,
smooth descended plane quartics, rational divisor bases, and eight symmetric
good functions. These data determine Kummer-level and theorem-level objects,
but Kummer coordinates lose the divisor sign and the polarization theorem does
not implement the transpose map. The original acceptance criterion requires
an exact signed group map in both directions on the retained NIST instances.

## Evidence and uncertainty

- **Observed:** `artifacts/symmetric_lift_space.json` records rank 112 and
  nullity 8 for both curves. The P-256 artifacts retain all 28 labeled
  bitangents and the Hilbert-90 descent matrix. The P-224 descended-quartic
  artifact does not retain that matrix or all 28 descended labeled
  bitangents. The checkpoint helper's 2026-11-29 push and gate both failed
  because this environment has no `ecc-challenges-new` AWS profile,
  `CHECKPOINT_UPLOAD_TOKEN`, or token file; no new scientific run started.
  The supplied-root and backend-driven dual verifiers pass eleven focused
  developer tests, including both compositions on a toy order-27 kernel; no
  NIST root or NIST correspondence backend was supplied. The P-224 descent
  exporter now prints `M`, `B`, and `B^-1` on its next run and conditionally
  descends the seven marked lines, but the frozen theta artifact contains only
  seven pass booleans and no line coordinates, so it correctly reports the
  marking input unavailable. A generated Sage Khuri–Makdisi handoff pins the
  accepted quartic and `7P1` base divisor; Sage is absent, so no arithmetic
  receipt exists. [pcc:unverified]
- **Derived or proved:** conditional on the stated principal polarizations and
  quotient, the polarized dual has multiplier three. This implication does
  not construct an executable correspondence. The fixed P-192 control in the
  `crypto` repository executes both compositions, but has a different source,
  kernel, quartic, and correspondence.
- **Suspected explanation:** the P-256 bridge should be obtainable by porting
  the P-192 contact-algebra/even-Weil implementation. P-224 additionally needs
  recovery of its exact descended theta marking. This is a construction plan,
  not an observed outcome.
- **Missing capability:** a successful resumable checkpoint transport for new
  runs; P-224's labeled descent data; a NIST target-Weil implementation; an
  exact root solver or alternative correspondence for source-image divisors;
  and a NIST-specific global forward/transpose correspondence.
- **What this evidence does not establish:** it neither excludes such maps nor
  supplies an ECDLP reduction, performance advantage, universal map, or
  independent verification.

## What would unblock it

- [ ] Restore checkpoint upload and pass the gate, then produce a P-256 bridge
  certificate satisfying every identity and 16 held-out triples in the frozen
  destination protocol.
- [ ] Recover and bind P-224's 28 labeled descended bitangents and coordinate
  change, or independently reconstruct the same marking against the retained
  base-field quartic.
- [ ] Produce exact signed source-image roots of the eleven-polynomial system
  and pass them through the new exact equation/Kummer re-encoder; then verify
  the declared orientation with an actual destination group-law negation
  control.
- [ ] Construct the NIST global correspondence and its transpose, then check
  both multiplier-three compositions in the new hash-bound actual-group-law
  verifier.
- [ ] Execute `handoff/p224_jacobian_km.sage` and bind its successful
  arithmetic receipt before registering it as the destination group-law
  component of a correspondence backend.

These conditions are necessary for the requested executable transfer. Meeting
them would not by itself demonstrate an ECDLP speedup; subgroup preservation,
complete cost accounting, comparison with rho, and independent replay remain
separate obligations.
[pcc:unverified]

## Next discriminating step

- **Action or proof obligation:** execute the P-256 destination Weil-basis
  bridge exactly as frozen in `DESTINATION_WEIL_BRIDGE_PROTOCOL.md`.
- **Inputs and controls:** the retained P-256 theta, full-bitangent, Hilbert-90,
  divisor-prerequisite, and symmetric-lift artifacts; the P-192 implementation
  is a positive architecture control only. Require path-order, theta-null,
  torsion, held-out, and changed-matrix controls.
- **Execution limits and stop condition:** correctness-only deterministic run;
  no timing claim. Stop on any marking mismatch, failed bitangent, zero
  normalization, rank loss, failed held-out triple, or failed mutation. Do not
  start until the checkpoint gate succeeds.
- **Outcomes and next actions:** success opens the signed-lift stage; a
  mathematical mismatch localizes the marking or normalization defect; an
  implementation failure remains an implementation gap; checkpoint failure
  changes no mathematical conclusion.
- **Recheck trigger:** valid checkpoint transport or newly retained P-224
  labeled descent data.

A planned step is not a completed experiment. Apply the existing execution,
review, budget, and archival rules before acting on it.

## Resolution and history

2026-11-29: problem opened after reconciling the P-192 positive control with
the P-224/P-256 artifacts and freezing the three new protocols. Unresolved.

2026-11-29: added supplied-root and polarized-dual verification boundaries.
The former still needs an exact source-image root; the latter intentionally has
no NIST backend until the global correspondence and transpose exist.

2026-11-29: added a fail-closed P-224 descent exporter that retains all three
coordinate matrices and marked lines when present, plus an exact
Khuri–Makdisi arithmetic handoff. The frozen marking and executable Sage
receipt remain missing, so the problem is unresolved.

2026-12-15: the marked polarized quotient was identified geometrically in
draft PR #2929, with the negative central Frobenius cocycle. A new explicit
point-map attempt is tracked by draft PR #2932. Its proposed differential
sign selector compares the derivative of the coordinate-input source Kummer
map with the Abel differential at each Tian lift. The existing rank-six
Tian jets do not perform this comparison. The sign selector, generic root
extraction, exceptional charts, and dual remain unimplemented. See
`research/p224_gradient/REPORT.md` for the exact conditional identity and
the 23-pair acceptance gate. [pcc:unverified]
