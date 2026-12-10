#!/usr/bin/env python3
import json
from pathlib import Path


ROOT = Path(__file__).parents[1]
evidence = json.loads((ROOT / "artifacts" / "evidence.json").read_text())
theta_diagnostic = json.loads((ROOT / "artifacts" / "complex_theta_diagnostic.json").read_text())
finite_theta = json.loads((ROOT / "artifacts" / "p224_finite_field_theta.json").read_text())
p256_theta = json.loads((ROOT / "artifacts" / "p256_finite_field_theta.json").read_text())
point_map = json.loads((ROOT / "artifacts" / "p224_point_map_status.json").read_text())
p256_status = json.loads((ROOT / "artifacts" / "p256_descent_status.json").read_text())
complexity_status = json.loads(
    (ROOT / "artifacts" / "complexity_mechanism_status.json").read_text()
)
p224_bitangents = json.loads(
    (ROOT / "artifacts" / "p224_unlabelled_bitangents.json").read_text()
)
p224_marking = json.loads(
    (ROOT / "artifacts" / "p224_marking_descent_verification.json").read_text()
)
p224_bridge = json.loads(
    (ROOT / "artifacts" / "p224_destination_weil_bridge.json").read_text()
)
p224_signed_root = json.loads(
    (ROOT / "artifacts" / "p224_signed_root_verification.json").read_text()
)
p224_jacobian = json.loads(
    (ROOT / "artifacts" / "p224_jacobian_km.json").read_text()
)
p224_orientation = json.loads(
    (ROOT / "artifacts" / "p224_signed_orientation.json").read_text()
)
p224_additive = json.loads(
    (ROOT / "artifacts" / "p224_additive_ladder.json").read_text()
)
p224_symmetric = json.loads(
    (ROOT / "artifacts" / "p224_symmetric_ladder.json").read_text()
)
p224_interpolation = json.loads(
    (ROOT / "artifacts" / "p224_interpolation_status.json").read_text()
)
p224_interpolation_orientation = json.loads(
    (
        ROOT
        / "artifacts"
        / "p224_interpolation_destination_orientation.json"
    ).read_text()
)
p224_weight_three = json.loads(
    (ROOT / "artifacts" / "p224_weight_three_interpolation.json").read_text()
)
p224_weight_four_polynomial = json.loads(
    (
        ROOT
        / "artifacts"
        / "p224_weight_four_polynomial_interpolation.json"
    ).read_text()
)
p224_weight_four_rational_acquisition = json.loads(
    (
        ROOT
        / "artifacts"
        / "p224_weight_four_rational_root_acquisition.json"
    ).read_text()
)
p224_weight_four_rational_orientation = json.loads(
    (
        ROOT
        / "artifacts"
        / "p224_weight_four_rational_destination_orientation.json"
    ).read_text()
)
p224_weight_four_rational = json.loads(
    (
        ROOT
        / "artifacts"
        / "p224_weight_four_rational_interpolation.json"
    ).read_text()
)
p224_symbolic_graph = json.loads(
    (ROOT / "artifacts" / "p224_symbolic_tian_graph.json").read_text()
)
p224_sign_obstruction = json.loads(
    (ROOT / "artifacts" / "p224_tian_sign_obstruction.json").read_text()
)
p224_basis_homomorphism = json.loads(
    (ROOT / "artifacts" / "p224_basis_homomorphism.json").read_text()
)
p224_anchored_chart = json.loads(
    (ROOT / "artifacts" / "p224_anchored_kummer_chart.json").read_text()
)
p224_translated_kummer = json.loads(
    (ROOT / "artifacts" / "p224_translated_kummer_replay.json").read_text()
)
p224_generic_two_lift = json.loads(
    (ROOT / "artifacts" / "p224_generic_two_lift.json").read_text()
)
p224_rational_chart = json.loads(
    (ROOT / "artifacts" / "p224_rational_translated_chart.json").read_text()
)
p224_rational_atlas = json.loads(
    (ROOT / "artifacts" / "p224_rational_translated_atlas.json").read_text()
)
p224_signed_kernel = json.loads(
    (ROOT / "artifacts" / "p224_signed_kernel_branch.json").read_text()
)


def assessment(label):
    curve = evidence["curves"][label]
    params = curve["parameters"]
    is_p224 = label == "P-224"
    return {
        "format": "correspondence-assessment-draft-v1",
        "assessment_state": "draft",
        "authority": "companion artifact; not a ledger record or independent certificate",
        "curve": label,
        "source": {
            "object_uid": f"nist-{label.lower()}-cube",
            "representation_uid": "short-weierstrass-product-with-explicit-3-torsion-basis",
            "equations": f"E: y^2=x^3+({params['a']})x+({params['b']}); source E^3",
            "field": f"F_p, p={params['p']}",
            "dimension": 3,
            "subgroup_order": params["n"],
        },
        "destination": {
            "object_uid": f"quotient-{label.lower()}-cube-by-lambda",
            "representation_uid": "p224-descended-plane-quartic-v1" if is_p224 else "p256-descended-plane-quartic-v1",
            "equations": "artifacts/p224_descended_quartic.json" if is_p224 else "artifacts/p256_full_bitangents.json",
            "field": f"F_p, p={params['p']}; direct Frobenius/Hilbert-90 descent verified locally",
            "dimension": 3,
            "ambient_group_order": None,
        },
        "transformation": {
            "kind": "principally-polarized quotient isogeny candidate",
            "family": "(3,3,3)-isogeny / Tian normal-Weil-set reconstruction",
            "degree": 27,
            "field_of_definition": "kernel and descended plane quartic are F_p-rational",
            "formulas": (
                "artifacts/p224_symbolic_tian_graph.json: exact factored polynomial source-Kummer and bridged good-coordinate formulas"
                if is_p224
                else None
            ),
            "exceptional_cases": [
                "scalar diagonal subgroups of repeated E^3 are audited, but non-scalar End(E)-linear elliptic subvarieties remain",
                ("signed divisor-map twist compatibility remains unverified" if is_p224 else "the local Frobenius/Hilbert-90 descent needs independent replay; signed divisor-map twist compatibility remains unverified"),
                (
                    "the factorized main-chart graph is available, but disc(U)=0, v2=0, h_pivot=0, and G_pivot=0 remain uncovered"
                    if is_p224
                    else "point-map exceptional divisors remain unavailable"
                ),
            ],
            "normalization": "product principal polarization; standard symplectic E[3] basis",
        },
        "obligations": {
            "existence": {
                "state": "supported",
                "evidence": [
                    "artifacts/evidence.json: exact 27-element F_p-rational maximal isotropic kernel",
                    "factor intersections all have cardinality one",
                    "artifacts/complex_theta_diagnostic.json: 36 nonzero even theta constants on three sampled complex fibers",
                ],
                "scope": ("explicit nonsingular P-224 plane quartic closes the ppav-to-Jacobian existence/descent gate" if is_p224 else "an explicit nonsingular P-256 plane quartic over F_p closes the local ppav-to-Jacobian existence/descent gate; independent replay remains open"),
            },
            "explicit_construction": {
                "state": "supported",
                "evidence": ([
                    "artifacts/p224_finite_field_theta.json: corrected quartic with exact 28/36 theta pattern and seven bitangents",
                    "artifacts/tian_523_control_validation.txt: corrected implementation reproduces Tian's published control quartic",
                    "artifacts/p224_magma_validation.txt: Frobenius-rational moduli and direct Hilbert-90 descent pass",
                    "artifacts/p224_descended_quartic.json: explicit nonsingular 15-term F_p quartic",
                    "artifacts/p224_unlabelled_bitangents.json: 28 distinct unlabelled F_(p^3) bitangents, all directly reverified",
                ] if is_p224 else [
                    "artifacts/p256_finite_field_theta.json: exact 28/36 theta pattern, 15-term quartic, and seven bitangent checks",
                    "artifacts/p256_full_bitangents.json: all 28 bitangents, their Frobenius permutation, an exact projective cocycle, matrix Hilbert 90, and a smooth 15-term F_p quartic",
                    "artifacts/p256_descent_status.json: exact coordinate round trip and local descent checks pass",
                    "artifacts/p256_jacobian_prerequisites.json: the rational bitangent splits at two distinct smooth F_p contacts and supplies canonical base data",
                ]),
                "scope": (
                    "quotient plane-quartic construction, descent, and destination level-2 marking/bridge; "
                    "a global signed source point map remains open"
                    if is_p224
                    else "quotient plane-quartic construction and descent; destination Weil-basis bridge and signed point map remain open"
                ),
            },
            "map_correctness": {
                "state": "partial",
                "evidence": ([
                    "artifacts/p224_point_map_status.json: exact 64-coordinate Kummer map",
                    "all three kernel generators collapse and a transverse 3-torsion control is distinguished",
                    f"artifacts/p224_marking_descent_verification.json: all {p224_marking['line_count']} theta labels recovered and replayed through descent",
                    f"artifacts/p224_destination_weil_bridge.json: exact generic bridge fit rank {p224_bridge['fit_rank']} with sixteen held-out triples",
                    "artifacts/p224_signed_root_verification.json: one exact descended effective degree-three root passes eleven equations and Kummer replay",
                    "artifacts/p224_jacobian_km.json: local actual-group-law identity, inverse, sign-distinction, and doubling-rank checks pass",
                    f"artifacts/p224_signed_orientation.json: two-orbit destination inverse check={p224_orientation['checks']['orbits_are_destination_group_inverses']} and selected fixture sign fixed",
                    f"artifacts/p224_additive_ladder.json: all {len(p224_additive['checks'])} exact P/Q/P+Q/2P destination group checks pass with unique signs",
                    f"artifacts/p224_symmetric_ladder.json: all {p224_symmetric['sample_count']} signed/inverse divisor samples replay in permutation-invariant (U,V) coordinates",
                    f"artifacts/p224_interpolation_status.json: exact rank audit finds {p224_interpolation['selected_sample_count']} selected samples underdetermine the first sign-sensitive rational rung and preregisters {p224_interpolation['next_falsification_rung']['required_generic_training_samples']} training plus {p224_interpolation['next_falsification_rung']['required_independent_heldout_samples']} held-out fixtures",
                    f"artifacts/p224_interpolation_destination_orientation.json: {len(p224_interpolation_orientation['relations'])} exact relations uniquely orient {len(p224_interpolation_orientation['orientation']['selected_divisor_sha256'])} fixtures, with held-out signs selected before interpolation",
                    f"artifacts/p224_weight_three_interpolation.json: rank-13/nullity-one fits replay all training coordinates but reject all {p224_weight_three['rejection']['failure_count']} held-out coordinates",
                    f"artifacts/p224_weight_four_polynomial_interpolation.json: full-rank unique fits replay all training coordinates but reject all {p224_weight_four_polynomial['rejection']['failure_count']} held-out coordinates",
                    f"artifacts/p224_weight_four_rational_root_acquisition.json: all {p224_weight_four_rational_acquisition['verified_root_count']} fresh-rung roots replay and form {p224_weight_four_rational_acquisition['divisor_sign_candidate_count']} divisor-sign candidates",
                    f"artifacts/p224_weight_four_rational_destination_orientation.json: {len(p224_weight_four_rational_orientation['relations'])} more exact relations uniquely orient {len(p224_weight_four_rational_orientation['orientation']['selected_divisor_sha256'])} total fixtures before fitting",
                    f"artifacts/p224_weight_four_rational_interpolation.json: one rank-{p224_weight_four_rational['constraint_rank']}/nullity-{p224_weight_four_rational['constraint_nullity']} shared-denominator model replays all training coordinates but rejects all {p224_weight_four_rational['rejection']['failure_count']} fresh held-out coordinates",
                    f"artifacts/p224_symbolic_tian_graph.json: eight exact factored polynomial source-Kummer coordinates have source weight at most {p224_symbolic_graph['source_kummer_coordinates']['profiles'][0]['source_weighted_degree_upper_bound']} and the localized seven-relation Tian graph replays all {p224_symbolic_graph['fixture_replay']['sample_count']} selected divisors",
                    f"artifacts/p224_tian_sign_obstruction.json: all {p224_sign_obstruction['finite_fiber_certificate']['signed_lift_count']} representatives in {p224_sign_obstruction['finite_fiber_certificate']['fixture_count']} retained fibers replay with destination-Jacobian rank six; {p224_sign_obstruction['finite_orientation_separator']['name']} is a finite separator only",
                    f"artifacts/p224_basis_homomorphism.json: all {p224_basis_homomorphism['finite_homomorphism_certificate']['fixture_count']} retained fixtures reconstruct from the three frozen basis images in the actual destination group, their negatives match the alternate lifts, and both mutations are rejected",
                    f"artifacts/p224_anchored_kummer_chart.json: the conditional anchored-Kummer uniqueness lemma covers all {p224_anchored_chart['finite_atlas']['fixture_count']} retained fixtures by coefficient-derived translated edges and rejects all three mutations; this is a derived finite atlas, not fresh destination arithmetic or a generic two-lift proof",
                    f"artifacts/p224_translated_kummer_replay.json: fresh exact candidate-plus-anchor arithmetic executes all {p224_translated_kummer['translated_kummer_certificate']['fixture_count']} retained edges, selects the frozen source and neighbor signs uniquely, and rejects all three mutations; no generic two-lift theorem, rational translated formula, or exceptional chart is claimed",
                    f"artifacts/p224_generic_two_lift.json: exact chart identity and the retained rank-{p224_generic_two_lift['destination_bridge_gate']['decoded_bridge_rank']} level-2 bridge certify a dense generic symmetric fiber of {p224_generic_two_lift['generic_fiber_proof']['generic_symmetric_divisor_fiber_cardinality']} inverse classes ({p224_generic_two_lift['generic_fiber_proof']['generic_ordered_root_fiber_cardinality']} ordered roots) without using the finite root census to infer degree; no rational sign or exceptional chart is claimed",
                    f"artifacts/p224_signed_kernel_branch.json: all {p224_signed_kernel['source_kernel']['cardinality']} exact selected-kernel elements evaluate to the direct base fiber and return the actual-group-law destination zero under the strict signed-backend branch; the transverse 3-torsion control is rejected",
                    f"artifacts/p224_unlabelled_bitangents.json: {p224_bitangents['distinct_projective_line_count']} recovered lines",
                ] if is_p224 else [
                    "artifacts/symmetric_lift_space.json: exact rank-112/nullity-8 diagonal kernel supplies eight signed-lift candidate functions",
                    "no executable P-256 source-to-Jacobian divisor map exists",
                ]),
                "scope": (
                    "the source Kummer map has exact factored polynomial coordinates of weight at most 54, a localized graph presentation, a theorem-backed generic unordered {D,-D} fiber on the dense main-chart intersection, 23 reduced finite fibers, a 23-fixture three-basis homomorphism/sign replay, a fresh finite translated-Kummer replay over the complete retained lattice, and an exact selected-kernel-to-zero branch; a source-only rational sign formula, the remaining exceptional points, transpose, and dual composition remain untested"
                    if is_p224
                    else "signed divisor recovery, homomorphism, exceptional points, and dual composition remain untested"
                ),
            },
            "subgroup_preservation": {
                "state": "supported",
                "evidence": [
                    "gcd(n,3)=1",
                    "ker(pi)=Lambda is killed by 3",
                    "conditional polarized-dual certificate pi^dagger o pi=[3]",
                ],
                "scope": "theorem conditional on constructing the polarized quotient isogeny",
            },
            "computational_advantage": {
                "state": "refuted",
                "evidence": [
                    f"published Tian destination substitution is 2^{curve['cost_model']['destination_minus_rho_log2']:.6f} above the rho operation scale before polylogs and transfer costs",
                    f"artifacts/complexity_mechanism_status.json: full-stage exponent gate rejects the accepted same-field route at exponent {complexity_status['accepted_route']['complete_exponent_in_p']:g} in p",
                ],
                "scope": "only the published genus-3 index-calculus route with q=p; new relation mechanisms remain unknown",
            },
            "scaling_support": {
                "state": "supported",
                "evidence": [
                    "Tian: soft-O(q) for a source E(F_{q^3})",
                    "prime-field substitution q=p gives soft-O(p), versus rho O(sqrt(n)) with n approximately p",
                ],
                "scope": "modeled asymptotics, not measured end-to-end timings",
            },
        },
        "preservation_certificate": {
            "identity": "pi^dagger o pi = [3] for a polarized (3,3,3)-isogeny",
            "kernel_intersection": "Lambda intersect Delta(E[n]) is trivial because Lambda is 3-primary and gcd(n,3)=1",
            "recovery_map": "[3^{-1} mod n] o pi^dagger on the image subgroup",
            "scalar_multiplier": 3,
            "composed_diagonal_identity": "Sum o pi^dagger o pi o Delta = [9], since Sum o Delta=[3]",
            "composed_recovery_to_E": "[9^{-1} mod n] o Sum o pi^dagger",
            "composed_recovery_scalar": params["composed_diagonal_recovery_scalar_9_inverse_mod_n"],
            "proof_artifact": "report.md, Subgroup-preservation certificate",
        },
        "mechanism": {
            "proposed_benefit": "genus-3 factor-base/index-calculus geometry",
            "prediction": "the published Tian route does not beat rho after replacing a cubic-extension source by a prime-field NIST subgroup",
            "falsification_condition": "an explicit NIST transfer plus complete relation collection, linear algebra, descent, and recovery below the matched rho cost",
            "assumptions": [
                "the destination is a genus-3 Jacobian over F_p",
                "the published soft-O(p) relation machinery is the destination solver",
            ],
        },
        "cost_comparison": {
            "workload": "single discrete logarithm in the prime-order NIST subgroup",
            "baseline": curve["cost_model"]["baseline"],
            "units": "modeled log2 group/field scale; no wall-time equivalence claimed",
            "construction": (
                f"one reference-backend destination arithmetic receipt measured {p224_jacobian['measured_wall_seconds']:.6f} wall seconds; not an end-to-end transfer benchmark"
                if is_p224
                else "unmeasured"
            ),
            "transfer": "unmeasured",
            "destination": curve["cost_model"]["published_tian_destination_model"],
            "recovery": "unmeasured",
            "verification": ("kernel and normal-Weil identities measured; Tian source control, Frobenius moduli, cocycle, Hilbert-90 descent, smoothness, descended-moduli equality, and Kummer kernel-fiber checks pass" if is_p224 else "kernel and finite-field theta checks measured; all 28 bitangents, Frobenius correspondence, projective cocycle, Hilbert-90 descent, exact coordinate round trip, and smoothness checks pass locally"),
            "failed_attempts_and_duplicates": "see attempts.md",
            "memory_and_data": "unmeasured for quotient and destination solver",
            "setup_reuse": "not credited",
            "uncertainty": "soft-O factors and field/group-operation conversion omitted; omission favors the candidate",
            "evidence_label": "modeled",
        },
        "controls": [
            "P-192, P-384, and P-521 mod-3 profiles: zero admissible kernels",
            "exhaustive 1120-Lagrangian census",
            "27 distinct kernel elements and three trivial factor intersections",
            "OpenSSL recomputation of all five p,t mod-3 profiles",
            "complete 13-line scalar-diagonal incidence census for every admissible kernel",
            "three complex periods per kernel with all 36 even theta constants nonzero",
            "729 exact kernel and 4096 exact quotient normal-Weil multiplication identities",
            "Tian q=523 published-quartic source control (passes after unique two-sign correction)",
            "Magma 2.29 Dixmier-Ohno Frobenius-moduli control (P-224 passes)",
            "P-224 exact Kummer images for three kernel generators and one transverse control",
            "P-224 exact Kummer sign collision: the test point and its negative have identical 64-coordinate digests",
            "P-224 exact 28-line unlabelled bitangent recovery, direct restriction checks, and Frobenius-closure replay",
            "P-224 exact 28-line theta marking recovery and coordinate/descent replay",
            "P-224 rank-eight destination bridge with eight generic training and sixteen generic held-out triples",
            "P-224 exact twelve-root quotient extraction and one original-system/Kummer-verified effective divisor",
            "P-224 local Khuri-Makdisi group-law receipt: nonzero, sign distinction, identity, inverse sum, and doubling rank",
            "P-224 exact destination-group check that the two six-permutation Tian lift orbits are inverse classes",
            "P-224 four-fixture signed ladder: 48 exact roots, eight rank-14 divisor classes, unique doubling sign, and unique P+Q sign pair",
            "P-224 invariant divisor bridge: eight signed/inverse samples pass the symmetric eleven-equation system and expose disc(U)*v2*good_pivot as the current exceptional locus",
            "P-224 interpolation identifiability: four selected samples have exact evaluation rank four and do not uniquely determine any of six rational coefficient maps at weighted degree three",
            "P-224 interpolation orientation: 12 exact destination additions select all 13 new signs, including four held-out signs before interpolation",
            "P-224 frozen-rung rejection: both the weight-three rational and weight-four polynomial models replay 78 training coordinates but fail all 24 held-out coordinates",
            "P-224 fresh-rung acquisition/orientation: 72 more roots form 12 divisor candidates and six exact additions select all six new signs, including four fresh heldouts before fitting",
            "P-224 shared-denominator rejection: the joint weight-four matrix has rank 90/nullity one, replays all 90 training coordinates, and fails all 24 fresh-heldout coordinates",
            "P-224 symbolic source graph: 54 exact line numerators produce eight 112-term theta numerators of source weight 18; canceled projective coordinates have weight at most 54 and replay 19 selected source/divisor pairs through all seven factorized Tian relations",
            f"P-224 localized sign obstruction: {p224_sign_obstruction['finite_fiber_certificate']['fixture_count']} retained fibers replay as {p224_sign_obstruction['finite_fiber_certificate']['signed_lift_count']} rank-six divisor lifts with identical pairwise Kummer images; {p224_sign_obstruction['finite_orientation_separator']['name']} separates every already oriented finite pair",
            f"P-224 finite basis-homomorphism replay: all {p224_basis_homomorphism['finite_homomorphism_certificate']['fixture_count']} retained fixtures and their negatives match exactly one selected/alternate Tian class after reconstruction from pi(P), pi(Q), and pi(R); both frozen mutations match neither candidate",
            f"P-224 anchored-Kummer chart: all {p224_anchored_chart['finite_atlas']['fixture_count']} retained fixtures have a coefficient-derived translated-anchor edge, the abstract sign collision reduces to 2D=0 or 2A=0, all three mutations are rejected, and no fresh destination arithmetic or generic two-lift theorem is claimed",
            f"P-224 translated-Kummer replay: {p224_translated_kummer['translated_kummer_certificate']['source_candidate_translation_count']} fresh candidate-plus-anchor additions and {p224_translated_kummer['translated_kummer_certificate']['neighbor_sign_comparison_count']} exact neighbor-sign comparisons execute all 23 retained edges with one selected-source/selected-neighbor match each; all three mutations are rejected",
            f"P-224 generic two-lift certificate: omega^2=v2^2*disc(U), the destination bridge has exact rank {p224_generic_two_lift['destination_bridge_gate']['decoded_bridge_rank']}, and Riemann--Roch plus the level-2 Kummer quotient give exactly {p224_generic_two_lift['generic_fiber_proof']['generic_symmetric_divisor_fiber_cardinality']} inverse divisor classes and {p224_generic_two_lift['generic_fiber_proof']['generic_ordered_root_fiber_cardinality']} ordered roots on a dense open; the finite root census is not used as the degree proof",
            f"P-224 rational translated-class atlas: the single Q chart honestly fails on {24 - sum(row['chart_defined'] for row in p224_rational_chart['strict_replay']['rows'])} P rows, while the routed atlas passes all {p224_rational_atlas['routed_panel']['row_count']} translations using 22 Q-chart rows, a secondary P:selected chart, and an exact P:alternate identity branch; this consumes a Tian divisor candidate and is not source-only recovery",
            f"P-224 signed selected-kernel branch: all {p224_signed_kernel['source_kernel']['cardinality']} direct quotient-fiber evaluations equal the base image and all strict signed lookups return exact Khuri--Makdisi zero; zero laws pass by class equality, a transverse 3-torsion control is distinguished, and no generic signed map or composition is claimed",
            "P-256 exact 28/36 theta pattern and seven Aronhold bitangents",
            "P-256 exact 28-bitangent Frobenius orbit audit (one fixed line, nine 3-cycles)",
            "P-256 exact projective cocycle, matrix Hilbert-90 descent, coordinate round trip, and smoothness checks",
            "P-224/P-256 symmetric-lift diagonal restriction has rank 112 and nullity eight",
            "independent Frobenius verifier reconstructs all seven coefficients from supplied degree-1/2/3 curve counts; actual NIST counts remain absent",
            "P-224 Sage Khuri-Makdisi handoff generator has developer controls; actual Sage receipt remains absent",
            "Q1/Q2 symplectic-pair relabeling changes candidate moduli (failed invariance control)",
            "constant-free and displayed two-Weil-constant candidates have equal moduli (positive scaling control)",
            "all 64 squared theta nulls are invariant under Q1/Q2 relabeling after characteristic permutation",
        ],
        "protocol": {
            "parameter_scope": "NIST P-224 and P-256; ell=3; direct product E^3 over F_p",
            "sample_selection": "complete Lagrangian enumeration, not random sampling",
            "stopping_rules": "construction is complete only after a quartic, map, and dual-composition certificate exist",
            "invalidation_rules": "non-rational kernel, nontrivial factor intersection, singular/non-descending quartic, failed homomorphism, or lost subgroup invalidates the path",
            "hardware_manifest": evidence["environment"],
            "execution_route": "python src/nist_333.py --out artifacts/evidence.json; python src/complex_theta_diagnostic.py --out artifacts/complex_theta_diagnostic.json; python src/finite_field_theta.py --out artifacts/p224_finite_field_theta.json; SYMPY_GROUND_TYPES=python CHECKPOINT_TRANSPORT=git python src/p224_bitangent_recovery.py --execute --out artifacts/p224_unlabelled_bitangents.json; SYMPY_GROUND_TYPES=python python src/p224_weight_four_rational_fit.py --out artifacts/p224_weight_four_rational_interpolation.json; SYMPY_GROUND_TYPES=python python src/p224_symbolic_tian_graph.py --out artifacts/p224_symbolic_tian_graph.json; SYMPY_GROUND_TYPES=python python src/p224_tian_sign_obstruction.py --replay-receipt artifacts/p224_tian_sign_execution_receipt.json --local-cache-dir runs/tian-sign-obstruction/local-cache --out artifacts/p224_tian_sign_obstruction.json; SYMPY_GROUND_TYPES=python python src/p224_basis_homomorphism.py --jobs 6 --out artifacts/p224_basis_homomorphism.json; python src/p224_anchored_kummer_chart.py --out artifacts/p224_anchored_kummer_chart.json; SYMPY_GROUND_TYPES=python python src/p224_translated_kummer_replay.py --jobs 6 --local-cache-dir runs/translated-kummer/local-cache --out artifacts/p224_translated_kummer_replay.json; SYMPY_GROUND_TYPES=python python src/p224_generic_two_lift.py --out artifacts/p224_generic_two_lift.json; SYMPY_GROUND_TYPES=python python src/p224_rational_translated_chart_v3.py --jobs 6 --out artifacts/p224_rational_translated_chart.json; SYMPY_GROUND_TYPES=python python src/p224_rational_translated_atlas.py --out artifacts/p224_rational_translated_atlas.json; SYMPY_GROUND_TYPES=python python src/p224_signed_kernel_branch.py --execute --jobs 6 --local-cache-dir runs/signed-kernel-branch/local-cache --out artifacts/p224_signed_kernel_branch.json; python src/p256_full_bitangents.py; python src/p256_jacobian_prerequisites.py; python src/symmetric_lift_space.py; python src/complexity_mechanism_status.py; python src/export_p224_sage_jacobian.py; SYMPY_GROUND_TYPES=python python -m unittest discover -s tests -p 'test_*.py' -v",
        },
        "exploration_boundary": {
            "families": ["direct E^3 (3,3,3) gluing", "Tian normal-Weil-set reconstruction"],
            "parameters": "ell=3 on NIST P-224/P-256",
            "completed_scope": ("torsion fields, exact kernel, finite-field normal-Weil audits, explicit P-224 quartic/descent and 28-line marking, Kummer point map, generic destination bridge, a theorem-backed generic unordered two-lift fiber on the dense main chart, 23 signed effective-divisor fibers with 46 rank-six localized lifts, 18 exact orientation relations, a three-basis destination-group reconstruction, coefficient-derived anchored sign atlas, fresh finite translated-Kummer replay for all 23 retained fixtures, a candidate-consuming rational translated-class atlas over the 24-row +P panel with one exact identity branch, an exact selected-kernel-to-zero signed-backend branch, three frozen interpolation-rung falsifications, exact factored weight-54 source coordinates and localized Tian graph presentation, generic destination group-law fixtures, kernel-fiber controls, preservation proof, symmetric lift space, and asymptotic cost substitution" if is_p224 else "torsion fields, exact kernel, scalar-diagonal census, all 28 bitangents, exact F_p quartic descent, rational Jacobian base data, symmetric lift space, preservation proof, and asymptotic cost substitution"),
            "completeness_claim": ("P-224 plane-quartic/descent/marking, Kummer and generic destination bridge, a generic unordered {D,-D} theorem on the dense chart intersection, 23 reduced finite two-lift fibers, a finite three-basis homomorphism/sign replay, a fresh finite translated-Kummer replay, a candidate-consuming rational translated-class atlas with one identity branch, an exact selected-kernel exceptional branch, three exact low-weight interpolation rejections, and a factored localized symbolic graph presentation only; none for source-only Tian divisor recovery/sign selection, the global exceptional atlas, transpose, or new destination solver" if is_p224 else "P-256 plane-quartic construction/descent, rational base data, and eight-function lift space only; none for the signed divisor map or new destination solvers"),
        },
        "composition": {
            "edge_ids": (["diagonal-embedding", "quotient-by-lambda", "p224-ppav-to-jacobian-descended", "source-to-kummer-map", "generic-effective-divisor-lift", "candidate-consuming-translated-class-atlas", "selected-kernel-signed-zero-branch", "global-signed-divisor-map-unconstructed"] if is_p224 else ["diagonal-embedding", "quotient-by-lambda", "p256-ppav-to-jacobian-descended", "signed-lift-space", "signed-divisor-map-unconstructed"]),
            "junction_compatibility": ("P-224 quotient curve/descent/marking, exact factored weight-54 source coordinates, localized Tian graph presentation, generic bridge, a theorem-backed generic unordered {D,-D} fiber, 23 reduced finite fibers, their finite three-basis destination-group reconstruction, complete finite translated-Kummer replay, a candidate-consuming rational translated-class atlas with one identity branch, and the exact selected-kernel zero branch are explicit; source-only Tian divisor recovery/sign selection, the remaining exceptional fibers, and the transpose are missing" if is_p224 else "P-256 quotient curve/descent and the eight-function lift space are explicit; the exact bridge run and signed divisor representation are missing"),
            "weakest_open_obligation": ("derive source-only Tian divisor recovery/sign selection and cover the remaining exceptional/addition charts before implementing the transpose; the selected kernel is already exact in its dedicated signed-backend branch" if is_p224 else "run the P-256 destination bridge, recover a source-image signed divisor, and implement forward/transpose actual-group-law correspondences"),
        },
        "sources": [
            "https://doi.org/10.1007/s00145-023-09474-2",
            "https://arxiv.org/abs/2012.07173",
            "https://csrc.nist.gov/pubs/fips/186-5/final",
            "https://www.secg.org/sec2-v2.pdf",
            "https://doc.sagemath.org/html/en/reference/function_fields/sage/rings/function_field/jacobian_khuri_makdisi.html",
            "https://eprint.iacr.org/2005/119",
            "https://eprint.iacr.org/2014/346",
        ],
        "open_obligations": [
            ("promote the candidate-consuming rational translated-class atlas to source-only Tian divisor recovery/sign selection and cover the remaining exceptional/addition charts" if is_p224 else "independently replay the P-256 quartic/descent certificate"),
            ("implement the actual-group-law polarized transpose" if is_p224 else "recover and verify a signed source-to-Jacobian divisor map"),
            "check pi^dagger o pi=[3] in the executable representation",
            "supply independent degree-1/2/3 point counts and verify the descended quartic L-polynomial coefficientwise",
            "measure a complete destination workload only if a mechanism different from the already-refuted published substitution is proposed",
        ],
        "recommended_next_action": ("derive source-only Tian divisor recovery/sign selection on the candidate-consuming rational atlas, extend the identity branch across disc(U)*v2*h_pivot*G_pivot=0 and remaining addition poles while reusing the verified selected-kernel branch, then implement the transpose and check pi-dagger*pi=[3]" if is_p224 else "after checkpoint admission, run the retained P-256 destination bridge, solve and verify a source-image signed lift, then attach the actual-group-law forward/transpose backend"),
        "official_status_change": "none",
    }


out = [assessment("P-224"), assessment("P-256")]
(ROOT / "artifacts" / "assessment.json").write_text(json.dumps(out, indent=2) + "\n")
