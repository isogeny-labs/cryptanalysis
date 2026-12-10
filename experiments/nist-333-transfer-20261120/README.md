# NIST `(3,3,3)` genus-three lead

Repository integration note: this is a retrospective bounded reproduction
imported on 2026-11-20. Its producer tests and artifacts are preserved, but
they do not have signed PCC standing; mathematical and empirical statements
remain [pcc:unverified]. The sibling canonical native study is
`crypto:research/nist_cover_three_tests_20261116/`.

This directory is a standalone, reproducible continuation of the NIST
genus-three isogeny lead. It does not solve discrete logarithms.

Start with [report.md](report.md). The principal machine-readable outputs are:

- `artifacts/evidence.json` — exact torsion fields, points, kernels, exhaustive
  Lagrangian census, controls, and cost-model numbers [pcc:unverified];
- `artifacts/assessment.json` — obligation-by-obligation transfer assessment;
- `artifacts/complex_theta_diagnostic.json` — bounded complex-period
  theta-null controls for the repeated-product specialization;
- `artifacts/p224_finite_field_theta.json` — exact P-224 normal-Weil and
  64-characteristic calculations plus the corrected quartic over `F_(p^6)`;
- `artifacts/p224_descended_quartic.json` — the explicit 15-term nonsingular
  P-224 plane quartic over `F_p` and its descent validation record;
- `artifacts/p224_point_map_status.json` — the exact 64-coordinate Kummer map,
  kernel-generator fiber checks, transverse control, and signed-map obstacle;
- `artifacts/p224_jacobian_prerequisites.json` — rational bitangent contacts,
  canonical divisor, and basepoint encoding;
- `artifacts/p224_frobenius_certificate.json` — exact expected `E^3`
  L-polynomial and independent-evidence boundary;
- `artifacts/p256_finite_field_theta.json` — the exact P-256 `F_(p^3)` quartic
  candidate with its theta and bitangent checks;
- `artifacts/p256_full_bitangents.json` — all 28 lines and labels, Frobenius
  cocycle, Hilbert-90 matrices, smooth `F_p` quartic, and coordinate round trip;
- `artifacts/p256_jacobian_prerequisites.json` — rational contact points,
  canonical divisor, and degree-three divisor encoding;
- `artifacts/symmetric_lift_space.json` — the rank-112 diagonal restrictions
  and eight exact good symmetric lift functions for P-224 and P-256;
- `artifacts/p256_descent_status.json` — completed local descent ledger and
  independent-replay/signed-map boundary;
- `artifacts/p256_aronhold_frobenius.json` — all 28 odd-characteristic
  Frobenius orbits and the exact obstruction to a seven-bitangent descent;
- `artifacts/follow_on_status.json` — aggregate status of requested items 1–6;
- `artifacts/p224_destination_weil_bridge.json` — rank-eight P-224 generic
  Kummer-to-good-function bridge with retained training/held-out digests;
- `artifacts/p224_signed_root.json` and
  `artifacts/p224_signed_root_verification.json` — exact quadratic-field Tian
  root extraction and one descended effective divisor replayed through the
  original eleven equations and destination Kummer encoding;
- `artifacts/p224_jacobian_km.json` — executed local Khuri–Makdisi receipt for
  that generic divisor class, including identity, inverse, sign-distinction,
  doubling-rank, and measured reference-backend timings;
- `artifacts/p224_signed_divisor_orbits.json` and
  `artifacts/p224_signed_orientation.json` — one exact descended divisor per
  six-permutation Tian orbit and the executed destination-group certificate
  that the two orbit classes are inverses, fixing the selected fixture sign;
- `artifacts/p224_additive_source_fixtures.json`,
  `artifacts/p224_additive_tian_systems.json`, and the four
  `artifacts/p224_additive_root_*.json` files — coordinate-only `P`, `Q`,
  `P+Q`, and `2P` inputs, four exact 11-polynomial systems, and 48 roots
  verified as eight six-permutation divisor orbits;
- `artifacts/p224_additive_ladder.json` — executed Khuri–Makdisi certificate
  selecting unique signs for `2P` and `(Q,P+Q)` and verifying both finite
  destination group relations; global interpolation and exceptional charts
  remain open;
- `artifacts/p224_symmetric_ladder.json` — all eight selected/inverse ladder
  divisors replayed in the six permutation-invariant coefficients of
  `U(X),V(X)`, with the current exceptional locus
  `disc(U)*v2*good_pivot=0` made explicit;
- `artifacts/p224_interpolation_status.json` — exact working-field rank audit:
  four selected samples do not identify the first sign-sensitive rational model; the frozen
  next rung requires 13 generic training and four held-out fixtures;
- `artifacts/p224_interpolation_root_acquisition.json` and the thirteen
  `artifacts/p224_interpolation_root_*.json` files — 156 exact roots grouped
  into 26 six-permutation divisor-sign candidates for the frozen 13+4 batch;
- `artifacts/p224_interpolation_destination_orientation.json` — twelve exact
  destination additions select all thirteen new signs, including all four
  held-out signs before interpolation;
- `artifacts/p224_weight_three_interpolation.json` and
  `artifacts/p224_weight_four_polynomial_interpolation.json` — durable
  rejection certificates: both frozen models replay all 78 training
  coordinates and fail all 24 held-out coordinates;
- `artifacts/p224_weight_four_rational_root_acquisition.json`,
  `artifacts/p224_weight_four_rational_destination_orientation.json`, and
  `artifacts/p224_weight_four_rational_interpolation.json` — six fresh Tian
  solves add 72 verified roots and 12 divisor candidates; six exact additions
  orient all signs before fitting; the rank-90/nullity-one shared-denominator
  model replays all 90 training coordinates and fails all 24 fresh-heldout
  coordinates;
- `artifacts/p224_symbolic_tian_graph.json` — compact exact source-side
  certificate: 54 line numerators yield eight 112-term theta numerators of
  source weight 18; projective denominator cancellation gives eight factored
  Kummer coordinates and eight bridged good coordinates of weight at most 54.
  The localized seven-relation Tian graph replays all nineteen selected
  source/divisor pairs. Expanded Gröbner saturation/elimination, generic sign
  selection, and every exceptional chart remain open [pcc:unverified];
- `artifacts/p224_tian_sign_obstruction.json` — exact finite-fiber replay of
  all 23 retained P-224 fixtures: the 276 reported ordered roots partition
  into 46 divisor representatives, all 46 satisfy the localized eleven-equation
  system and destination Kummer replay, and every local destination Jacobian
  has rank six. The coordinate `s1` separates all 23 already oriented pairs,
  but is only a finite separator; no global odd section or generic sign rule is
  inferred [pcc:unverified];
- `artifacts/p224_tian_sign_execution_receipt.json` — producer-unverified,
  hash-bound receipt for the 4,597.82-second diagnostic run whose 46
  source-theta and destination-Kummer comparisons completed before a
  post-check finalizer error. The certificate imports only those expensive
  comparisons and separately recomputes every local equation, chart factor,
  rank, separator, and mutation check [pcc:unverified];
- `artifacts/p224_basis_homomorphism.json` — exact finite destination-group
  replay: all 23 retained classes reconstruct from only `pi(P)`, `pi(Q)`, and
  `pi(R)`; every explicit negative uniquely matches the alternate Tian lift,
  and basis-sign and source-coefficient mutations match neither candidate.
  The 12,530.28-second certificate has SHA-256
  `45ca874e689680c8ca621f09f0a451be90a09f03644a5e8a63d58670d466ddc9`.
  This is a finite-lattice certificate, not a generic signed map
  [pcc:unverified];
- `artifacts/p224_anchored_kummer_chart.json` — derived, hash-bound signed
  anchor atlas: the Kummer collision argument reduces sign ambiguity to
  `2D=0` or `2A=0`, and coefficient-derived translated edges cover all 23
  retained fixtures (`+P`: 12, `-P`: 8, `-Q`: 2,
  `-(P+Q+R)`: 1). All 18 prior exact relation endpoints replay and three
  frozen mutations fail. No fresh destination arithmetic, generic two-lift
  proof, or exceptional chart is claimed [pcc:unverified];
- `artifacts/p224_translated_kummer_replay.json` — fresh finite execution of
  the anchored rule in the exact destination group: all 46 Tian source
  candidates are added to their oriented anchors and compared against both
  neighbor signs. All 23 edges uniquely select the frozen source and selected
  neighbor signs, the isolated edge executes under `-(P+Q+R)`, and all three
  arithmetic mutations fail. The 16,415.70-second clean run used 52 cache
  misses and no hits. This is not a generic two-lift theorem, rational
  translated-Kummer formula, exceptional chart, selected-kernel certificate,
  transpose, or composition [pcc:unverified];
- `artifacts/p224_generic_two_lift.json` — theorem-backed generic unordered
  fiber certificate, independent of the finite Groebner root counts: exact
  expansion proves `omega^2=v2^2*disc(U)`, the decoded destination bridge has
  rank eight, and Riemann--Roch plus the level-2 Kummer quotient give exactly
  `{D,-D}` on a dense main-chart intersection (two invariant divisors, twelve
  ordered roots). The artifact does not select a rational sign or cover an
  exceptional chart [pcc:unverified];
- `artifacts/p224_rational_translated_chart.json` — retained negative result
  for the single `Q` fixed-minor chart: 22/24 candidate translations have
  nonzero determinants and exact ordinary-backend agreement; the two `P`
  rows are genuine determinant boundaries [pcc:unverified];
- `artifacts/p224_rational_translated_atlas.json` — passing candidate-consuming
  translated-class atlas: 22 rows route through the `Q` chart,
  `P:selected` routes through a secondary 14-minor chart matching `2P`, and
  `P:alternate` executes the identity branch `-P+P=0`. All 12 selected rows
  match their frozen neighbors. This is not source-only Tian divisor recovery
  or a global exceptional atlas [pcc:unverified];
- `artifacts/p224_signed_kernel_branch.json` — exact selected-kernel
  exceptional branch: all 27 source elements are evaluated directly through
  the quotient fiber, all images equal the base image, and strict source
  lookup returns the Khuri--Makdisi zero class. Actual-group-law zero checks
  pass by class equality and a transverse 3-torsion control is distinguished.
  This is not a generic signed map, transpose, composition, or speedup
  [pcc:unverified];
- `artifacts/complexity_mechanism_status.json` — full-stage exponent admission
  rule and bounded primary-source screen; the accepted same-field route is
  rejected at exponent one in `p`;
- `artifacts/theta_structure_diagnostic.txt` — exact Tian source controls that
  identify and close the two-sign reduced-characteristic defect;
- `requirements.md` — the requested scope and acceptance evidence;
- `attempts.md` — unsuccessful checks and the explicit reconstruction blocker.
- `DESTINATION_WEIL_BRIDGE_PROTOCOL.md` — frozen P-256 even-Weil and exact
  8-by-8 bridge contract, including the P-224 marking input gap.
- `SIGNED_LIFT_PROTOCOL.md` — Tian's saturated eleven-polynomial signed-lift
  contract and the distinction between known target roots and a source-image
  root.
- `POLARIZED_DUAL_PROTOCOL.md` — acceptance contract for an actual NIST
  forward/transpose correspondence and both multiplier-three compositions.
- `SYMBOLIC_GRAPH_PROTOCOL.md` — frozen next-goal contract for generic Tian
  graph elimination/saturation, invariant divisor formulas or a rigorous
  degree lower bound, and the three-component exceptional-chart atlas.
- `TIAN_SIGN_OBSTRUCTION_PROTOCOL.md` — frozen exact-replay contract for the
  retained localized fibers, their reducedness, and the finite orientation
  mutation control.
- `P224_BASIS_HOMOMORPHISM_PROTOCOL.md` — frozen three-basis actual-group-law
  reconstruction and mutation contract for the retained 23-fixture lattice.
- `P224_ANCHORED_KUMMER_SIGN_PROTOCOL.md` — frozen conditional generic lemma,
  finite signed-anchor coverage, exception boundary, and three-mutation
  contract.
- `P224_TRANSLATED_KUMMER_REPLAY_PROTOCOL.md` — frozen exact-arithmetic
  contract for evaluating both source candidates against both neighbor signs
  on every retained anchored edge and three mutations.
- `P224_GENERIC_TWO_LIFT_PROTOCOL.md` — frozen theorem-backed contract for the
  generic unordered `{D,-D}` fiber, exact chart identity, bridge/polarization
  gates, and fail-closed scope boundary.
- `P224_RATIONAL_TRANSLATED_CHART_PROTOCOL.md`, its v2/v3 follow-ups, and
  `P224_RATIONAL_TRANSLATED_ATLAS_PROTOCOL.md` — frozen fixed-minor rational
  translation experiments, retained single-chart failure, restart admission,
  secondary-chart routing, and the executable identity branch.
- `P224_SIGNED_KERNEL_BRANCH_PROTOCOL.md` and its v2/v3 follow-ups — frozen
  exact selected-kernel branch, the corrected quotient-kernel binding, and
  admission by actual divisor-class equality rather than noncanonical matrix
  digest equality.
- `src/marking_descent_receipt.py`, `src/destination_weil_bridge.py`,
  `src/signed_divisor_lift.py`, and `src/polarized_dual_verifier.py` —
  fail-closed producer/verifier
  implementations. The signed-lift tool can independently verify a supplied
  root against all eleven equations and destination Kummer re-encoding; the
  dual tool requires a hash-bound actual-group-law correspondence backend.
  The P-224 marking, generic bridge, exact orbit checks, 23-fixture signed
  acquisition/orientation, localized rank-six replay, and three low-weight
  interpolation falsification tests, derived finite anchored-sign atlas, and
  fresh finite translated-Kummer replay, generic unordered two-lift
  certificate, candidate-consuming rational translated-class atlas, and exact
  selected-kernel-to-zero branch have now run. Source-only Tian divisor
  recovery/sign selection, the remaining exceptional charts, and the
  forward/transpose NIST correspondence remain unimplemented. P-256 remains
  unrun.
- `src/p224_jacobian_km.py` — local exact large-model arithmetic specialized
  to the accepted plane quartic. It constructs a degree-eight conic base
  divisor through the canonical degree-three origin and executes exact
  inverse, doubling, and addition fixtures; it does not establish a global
  map or composition.
- `src/p224_signed_orientation.py` — binds both exact Tian divisor orbits to
  that large model, rejects a changed divisor coefficient, and verifies the
  second orbit is the selected class inverse; the positive source label is a
  fixed one-fixture convention pending a global additive map.
- `src/p224_additive_ladder.py` and `src/p224_additive_verify.py` — build four
  coordinate-input Tian systems, import exact solver transcripts fail-closed,
  and use actual destination arithmetic to select the unique additive signs.
  The result is finite interpolation evidence, not a global formula.
- `src/p224_symmetric_ladder.py` and `src/p224_interpolation_status.py` — remove
  the sixfold point-ordering ambiguity, replay the symmetric eleven-equation
  system, expose the affine-chart boundary, and reject underdetermined
  interpolation before a formula can be claimed.
- `src/bitangent_recovery.py` — reusable exact binary-quartic square-equation,
  Sylvester-resultant, finite-field-root, and direct line-verification engine.
  The retained P-256 certificate now consumes this module.
- `src/p224_bitangent_recovery.py` — cheap accepted-quartic and cubic-field
  preflight by default; `--execute` first runs `scripts/checkpoint.sh gate`
  and only then attempts the exact unlabelled 28-line recovery. The P-224
  factorization has not run, and unlabelled lines would not choose a theta
  marking.
- `handoff/nist_333_kernel_input.m` — generated Magma input that reconstructs
  and checks both exact kernels; it does not include the missing corrected
  theta reconstruction.
- `handoff/p224_quartic_descent.m` — generated input for the maintained
  Dixmier–Ohno checks and direct Frobenius/Hilbert-90 descent bundled with
  Magma; its next run prints the Frobenius and Hilbert-90 matrices, while the
  frozen theta artifact still lacks the seven line coordinates needed to
  emit a descended marking.
- `handoff/p224_jacobian_km.sage` — exact accepted-quartic Khuri–Makdisi
  arithmetic handoff. It exercises divisor encoding, addition, negation,
  scalar multiplication, add-flip, and divisor round-trip and emits a receipt
  when Sage is available; no such receipt exists in this environment.
  The independent local Python backend above supplies a separate executed
  generic receipt, not a Sage receipt.
- `handoff/p256_descent_diagnostic.m` — generated P-256 moduli,
  Frobenius-isomorphism, and order-three cocycle diagnostic.

Reproduce with:

```bash
python src/nist_333.py --out artifacts/evidence.json
python src/build_assessment.py
python src/export_magma_input.py
python src/finite_field_theta.py --out artifacts/p224_finite_field_theta.json
python src/finite_field_theta.py --curve P-256 --out artifacts/p256_finite_field_theta.json
python src/p224_jacobian_prerequisites.py --out artifacts/p224_jacobian_prerequisites.json
python src/p224_additive_verify.py --progress --out artifacts/p224_additive_ladder.json
python src/p224_symmetric_ladder.py --out artifacts/p224_symmetric_ladder.json
python src/p224_interpolation_status.py --out artifacts/p224_interpolation_status.json
SYMPY_GROUND_TYPES=python python src/p224_interpolation_fit.py --out artifacts/p224_weight_three_interpolation.json
SYMPY_GROUND_TYPES=python python src/p224_weight_four_polynomial_fit.py --out artifacts/p224_weight_four_polynomial_interpolation.json
SYMPY_GROUND_TYPES=python python src/p224_symbolic_tian_graph.py --out artifacts/p224_symbolic_tian_graph.json
SYMPY_GROUND_TYPES=python python src/p224_tian_sign_obstruction.py --progress --replay-receipt artifacts/p224_tian_sign_execution_receipt.json --local-cache-dir runs/tian-sign-obstruction/local-cache --out artifacts/p224_tian_sign_obstruction.json
SYMPY_GROUND_TYPES=python python src/p224_basis_homomorphism.py --jobs 6 --progress --out artifacts/p224_basis_homomorphism.json
python src/p224_anchored_kummer_chart.py --out artifacts/p224_anchored_kummer_chart.json
SYMPY_GROUND_TYPES=python python src/p224_translated_kummer_replay.py --jobs 6 --progress --local-cache-dir runs/translated-kummer/local-cache --out artifacts/p224_translated_kummer_replay.json
SYMPY_GROUND_TYPES=python python src/p224_generic_two_lift.py --out artifacts/p224_generic_two_lift.json
SYMPY_GROUND_TYPES=python python src/p224_rational_translated_chart_v3.py --jobs 6 --progress --out artifacts/p224_rational_translated_chart.json
SYMPY_GROUND_TYPES=python python src/p224_rational_translated_atlas.py --progress --out artifacts/p224_rational_translated_atlas.json
python src/p224_point_map_status.py --out artifacts/p224_point_map_status.json
python src/p224_frobenius_certificate.py --out artifacts/p224_frobenius_certificate.json
python src/p224_bitangent_recovery.py --out /tmp/p224-bitangent-preflight.json
python src/p256_aronhold_frobenius.py --out artifacts/p256_aronhold_frobenius.json
SYMPY_GROUND_TYPES=python python src/p256_full_bitangents.py --out artifacts/p256_full_bitangents.json
python src/p256_jacobian_prerequisites.py --out artifacts/p256_jacobian_prerequisites.json
python src/symmetric_lift_space.py --out artifacts/symmetric_lift_space.json
python src/p256_descent_status.py --out artifacts/p256_descent_status.json
python src/complexity_mechanism_status.py
python src/export_p224_sage_jacobian.py
python src/build_follow_on_status.py
python src/export_quartic_descent.py
python src/export_p256_descent_diagnostic.py
python src/marking_descent_receipt.py --control-p256
python tests/test_nist_333.py -v
python tests/test_complex_theta_diagnostic.py -v
python tests/test_finite_field_theta.py -v
python tests/test_destination_weil_bridge.py -v
python tests/test_marking_descent_receipt.py -v
```

Independent quotient certification consumes externally produced direct curve
counts and never consumes theta reconstruction data:

```bash
python src/independent_frobenius_verifier.py \
  --counts p224-independent-counts.json \
  --out artifacts/p224-independent-frobenius-verification.json
```

The required count certificate binds `#C(F_p)`, `#C(F_(p^2))`, and
`#C(F_(p^3))`, the accepted curve hash, counter program, and raw output. No
count certificate has been produced yet.

After checkpoint admission, the new stages run in order:

```bash
python src/destination_weil_bridge.py --curve P-256 --out artifacts/p256_destination_weil_bridge.json
python src/signed_divisor_lift.py \
  --bridge artifacts/p256_destination_weil_bridge.json \
  --out artifacts/p256_signed_lift_system.json
# After an external solver returns a bound seven-value root:
python src/signed_divisor_lift.py \
  --bridge artifacts/p256_destination_weil_bridge.json \
  --verify-source-root ROOT.json \
  --out ROOT.verification.json
# After a global NIST correspondence backend exists:
python src/polarized_dual_verifier.py \
  --certificate DUAL.json \
  --backend-module NIST_BACKEND.py \
  --out DUAL.verification.json
```

The P-224 bridge path is intentionally refused until the exact labelled
descent marking required by the protocol is supplied and verified.
[pcc:unverified]

After an admitted recovery produces the missing P-224 coordinate matrix,
ordered seven-line Aronhold anchors, and all 28 labelled source bitangents,
the hash-bound receipt is checked before the destination bridge consumes it:

```bash
# Exact factorization stage; this command runs the checkpoint gate first.
python src/p224_bitangent_recovery.py \
  --execute \
  --out artifacts/p224_unlabelled_bitangents.json
# A theta-derived discriminator or admitted theta rerun must label/select the
# recovered lines before constructing P224_MARKING_RECEIPT.json.
python src/marking_descent_receipt.py \
  --receipt P224_MARKING_RECEIPT.json \
  --out artifacts/p224_marking_descent_verification.json
python src/destination_weil_bridge.py \
  --curve P-224 \
  --marking-verification artifacts/p224_marking_descent_verification.json \
  --out artifacts/p224_destination_weil_bridge.json
```

The verifier recomputes labels from syzygetic fingerprints, checks both
quartics and all line round trips, records Frobenius orbits, enumerates every
completion of the first four Aronhold anchors, and rejects a changed
coordinate matrix. The P-256 control has two such completions, so four lines
do not uniquely recover the retained seven-line marking. The verifier does
not discover the missing P-224 receipt. [pcc:unverified]
