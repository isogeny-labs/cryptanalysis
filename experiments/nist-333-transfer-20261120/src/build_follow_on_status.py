#!/usr/bin/env python3
"""Aggregate the six owner obligations without promoting interface work."""

from __future__ import annotations

import json
from pathlib import Path


ROOT = Path(__file__).parents[1]


def read(name):
    return json.loads((ROOT / "artifacts" / name).read_text())


def build_status():
    point_map = read("p224_point_map_status.json")
    prerequisites = read("p224_jacobian_prerequisites.json")
    p256 = read("p256_descent_status.json")
    frobenius = read("p224_frobenius_certificate.json")
    complexity = read("complexity_mechanism_status.json")
    retained_theta = read("p224_finite_field_theta.json")
    recovered_bitangents = read("p224_unlabelled_bitangents.json")
    marking = read("p224_marking_descent_verification.json")
    destination_bridge = read("p224_destination_weil_bridge.json")
    signed_root = read("p224_signed_root_verification.json")
    jacobian = read("p224_jacobian_km.json")
    signed_orbits = read("p224_signed_divisor_orbits.json")
    signed_orientation = read("p224_signed_orientation.json")
    additive_ladder = read("p224_additive_ladder.json")
    symmetric_ladder = read("p224_symmetric_ladder.json")
    interpolation = read("p224_interpolation_status.json")
    interpolation_orientation = read(
        "p224_interpolation_destination_orientation.json"
    )
    weight_three = read("p224_weight_three_interpolation.json")
    weight_four_polynomial = read(
        "p224_weight_four_polynomial_interpolation.json"
    )
    weight_four_rational_acquisition = read(
        "p224_weight_four_rational_root_acquisition.json"
    )
    weight_four_rational_orientation = read(
        "p224_weight_four_rational_destination_orientation.json"
    )
    weight_four_rational = read(
        "p224_weight_four_rational_interpolation.json"
    )
    symbolic_graph = read("p224_symbolic_tian_graph.json")
    sign_obstruction = read("p224_tian_sign_obstruction.json")
    basis_homomorphism = read("p224_basis_homomorphism.json")
    anchored_chart = read("p224_anchored_kummer_chart.json")
    translated_kummer = read("p224_translated_kummer_replay.json")
    generic_two_lift = read("p224_generic_two_lift.json")
    rational_chart = read("p224_rational_translated_chart.json")
    rational_atlas = read("p224_rational_translated_atlas.json")
    signed_kernel = read("p224_signed_kernel_branch.json")
    return {
        "format": "nist-333-six-owner-obligations-v2",
        "standing": "producer audit; every item remains [pcc:unverified]",
        "items": {
            "1_p224_source_to_jacobian_map": {
                "status": "partial",
                "completed": [
                    "exact 64-coordinate source-to-quotient Kummer map",
                    "eleven-polynomial signed-root verifier and destination re-encoding boundary",
                    "theta producer and retained artifact serialize all seven Aronhold lines",
                    "hash-bound 28-line marking/descent receipt verifier and P-224 destination-bridge loader",
                    "exact P-256 control census showing two Aronhold completions of the first four anchors",
                    "all 28 unlabelled P-224 bitangents recovered exactly over F_(p^3) and directly reverified",
                    "all 28 theta labels recovered and replayed through the marking/descent verifier",
                    "rank-eight destination Weil bridge fitted on eight generic triples and checked on sixteen held-out triples",
                    "twelve exact ordered Tian roots extracted in two six-permutation divisor orbits",
                    "one descended effective degree-three source-image divisor passes all eleven equations and Kummer replay",
                    "the two descended lift orbits are exact destination-group inverses and the selected orbit fixes the one-fixture sign convention",
                    "four coordinate-input Tian lifts orient uniquely under exact destination doubling and addition for P, Q, P+Q, and 2P",
                    "all eight signed/inverse ladder divisors replay in six permutation-invariant (U,V) coordinates",
                    "exact interpolation-rank audit rejects identification from four samples and preregisters 13 training plus four held-out fixtures for the first sign-sensitive rational rung",
                    "thirteen new Tian systems yield 156 exact roots and 26 divisor-sign candidate orbits",
                    "twelve exact destination additions orient all thirteen new signs, including all four held-out signs before interpolation",
                    "the frozen weight-three rational and weight-four polynomial rungs both fit all 78 training coordinates and fail all 24 held-out coordinates",
                    "six fresh Tian systems yield 72 exact roots and 12 divisor-sign candidate orbits",
                    "six more exact destination additions orient all six fresh fixtures, including four fresh heldout signs before interpolation",
                    "the joint weight-four shared-denominator model has rank 90/nullity one, fits all 90 training coordinates, and fails all 24 fresh-heldout coordinates",
                    "54 exact source line numerators give eight 112-term theta numerators of weight 18 and exact factored projective source coordinates of weight at most 54",
                    "the seven-relation localized Tian graph presentation replays all nineteen selected source/divisor pairs with nonzero disc(U)*v2*h_pivot*G_pivot",
                    "all 23 retained localized fibers replay as two distinct rank-six divisor lifts with the same destination Kummer image",
                    "the coordinate s1 separates all 23 already oriented finite pairs and orientation swap negates every centered value",
                    "all 23 retained fixtures reconstruct from pi(P), pi(Q), and pi(R) in the actual destination group; every negative matches the alternate lift and both frozen mutations are rejected",
                    "the conditional anchored-Kummer collision lemma reduces ambiguity to 2D=0 or 2A=0, and a coefficient-derived signed-anchor atlas covers all 23 retained fixtures while rejecting three frozen mutations",
                    "fresh exact candidate-plus-anchor destination arithmetic executes all 23 anchored edges, uniquely selects the frozen source and neighbor signs, and rejects three arithmetic mutations",
                    "the exact chart identity omega^2=v2^2*disc(U), rank-eight destination bridge, Riemann--Roch uniqueness, and the level-2 Kummer quotient certify the generic unordered fiber as exactly {D,-D} on a dense main-chart intersection without using finite root counts as the degree proof",
                    "fixed-minor rational translated-class formulas consume a Tian divisor candidate and cover all 24 retained +P translations through 22 Q-chart rows, one secondary P:selected chart, and an executable P:alternate identity branch; all 12 selected rows match their frozen neighbors",
                    "the exact selected 27-element source kernel is evaluated directly through the quotient fiber and returned as the Khuri--Makdisi zero by a strict signed-backend branch; a transverse 3-torsion control is rejected",
                ],
                "evidence": [
                    "artifacts/p224_point_map_status.json",
                    "src/signed_divisor_lift.py",
                    "src/finite_field_theta.py",
                    "src/marking_descent_receipt.py",
                    "src/bitangent_recovery.py",
                    "src/p224_bitangent_recovery.py",
                    "artifacts/p224_unlabelled_bitangents.json",
                    "artifacts/p224_marking_descent_verification.json",
                    "artifacts/p224_destination_weil_bridge.json",
                    "artifacts/p224_signed_root.json",
                    "artifacts/p224_signed_root_verification.json",
                    "artifacts/p224_signed_divisor_orbits.json",
                    "artifacts/p224_signed_orientation.json",
                    "artifacts/p224_additive_ladder.json",
                    "artifacts/p224_symmetric_ladder.json",
                    "artifacts/p224_interpolation_status.json",
                    "artifacts/p224_interpolation_root_acquisition.json",
                    "artifacts/p224_interpolation_destination_orientation.json",
                    "artifacts/p224_weight_three_interpolation.json",
                    "artifacts/p224_weight_four_polynomial_interpolation.json",
                    "artifacts/p224_weight_four_rational_root_acquisition.json",
                    "artifacts/p224_weight_four_rational_destination_orientation.json",
                    "artifacts/p224_weight_four_rational_interpolation.json",
                    "artifacts/p224_symbolic_tian_graph.json",
                    "artifacts/p224_tian_sign_obstruction.json",
                    "artifacts/p224_basis_homomorphism.json",
                    "artifacts/p224_anchored_kummer_chart.json",
                    "artifacts/p224_translated_kummer_replay.json",
                    "artifacts/p224_generic_two_lift.json",
                    "artifacts/p224_rational_translated_chart.json",
                    "artifacts/p224_rational_translated_atlas.json",
                    "artifacts/p224_signed_kernel_branch.json",
                ],
                "recovered_unlabelled_bitangent_count": recovered_bitangents[
                    "distinct_projective_line_count"
                ],
                "retained_p224_marking_available": (
                    "aronhold_lines" in retained_theta
                    and marking["line_count"] == 28
                    and marking["labels_recomputed_from_syzygetic_fingerprints"]
                ),
                "destination_bridge_fit_rank": destination_bridge["fit_rank"],
                "signed_divisor_orbit_count": len(signed_orbits["divisor_orbits"]),
                "signed_orientation_verified": signed_orientation[
                    "signed_orientation_verified"
                ],
                "additive_fixture_ladder_verified": additive_ladder[
                    "additive_fixture_ladder_verified"
                ],
                "permutation_invariant_samples_ready": symmetric_ladder[
                    "permutation_invariant_samples_ready"
                ],
                "selected_interpolation_sample_count": interpolation[
                    "selected_sample_count"
                ],
                "first_rational_rung_training_target": interpolation[
                    "next_falsification_rung"
                ]["required_generic_training_samples"],
                "oriented_interpolation_fixture_count": len(
                    interpolation_orientation["orientation"][
                        "selected_divisor_sha256"
                    ]
                ),
                "weight_three_rung_rejected": weight_three[
                    "frozen_weight_three_rung_rejected"
                ],
                "weight_four_polynomial_rung_rejected": weight_four_polynomial[
                    "frozen_weight_four_polynomial_rung_rejected"
                ],
                "fresh_rung_verified_root_count": weight_four_rational_acquisition[
                    "verified_root_count"
                ],
                "total_oriented_fixture_count": len(
                    weight_four_rational_orientation["orientation"][
                        "selected_divisor_sha256"
                    ]
                ),
                "weight_four_rational_rung_rejected": weight_four_rational[
                    "frozen_weight_four_rational_rung_rejected"
                ],
                "symbolic_source_kummer_verified": symbolic_graph[
                    "symbolic_source_kummer_verified"
                ],
                "factorized_main_chart_graph_presented": symbolic_graph[
                    "factorized_main_chart_graph_presented"
                ],
                "symbolic_source_weighted_degree_upper_bound": symbolic_graph[
                    "source_kummer_coordinates"
                ]["profiles"][0]["source_weighted_degree_upper_bound"],
                "symbolic_graph_fixture_replay_count": symbolic_graph[
                    "fixture_replay"
                ]["sample_count"],
                "localized_two_lift_fixture_count": sign_obstruction[
                    "finite_fiber_certificate"
                ]["fixture_count"],
                "localized_reduced_lift_count": sign_obstruction[
                    "finite_fiber_certificate"
                ]["signed_lift_count"],
                "finite_orientation_separator": sign_obstruction[
                    "finite_orientation_separator"
                ]["name"],
                "generic_sign_selected": sign_obstruction["claims"][
                    "generic_sign_selected"
                ],
                "finite_basis_homomorphism_fixture_count": basis_homomorphism[
                    "finite_homomorphism_certificate"
                ]["fixture_count"],
                "finite_basis_homomorphism_mutations_rejected": all(
                    row["rejected"] and not row["matches"]
                    for row in basis_homomorphism["mutation_controls"].values()
                ),
                "finite_anchored_sign_atlas_verified": anchored_chart[
                    "finite_anchored_sign_atlas_verified"
                ],
                "finite_anchored_sign_atlas_fixture_count": anchored_chart[
                    "finite_atlas"
                ]["fixture_count"],
                "finite_translated_kummer_replay_verified": translated_kummer[
                    "finite_translated_kummer_replay_verified"
                ],
                "finite_translated_kummer_fixture_count": translated_kummer[
                    "translated_kummer_certificate"
                ]["fixture_count"],
                "fresh_destination_arithmetic_executed": translated_kummer[
                    "fresh_destination_arithmetic_executed"
                ],
                "generic_two_lift_structure_verified": generic_two_lift[
                    "generic_two_lift_structure_verified"
                ],
                "generic_symmetric_divisor_fiber_cardinality": generic_two_lift[
                    "generic_fiber_proof"
                ]["generic_symmetric_divisor_fiber_cardinality"],
                "generic_ordered_root_fiber_cardinality": generic_two_lift[
                    "generic_fiber_proof"
                ]["generic_ordered_root_fiber_cardinality"],
                "rational_translated_kummer_formula_verified": generic_two_lift[
                    "rational_translated_kummer_formula_verified"
                ],
                "single_Q_chart_full_panel_verified": rational_chart[
                    "single_reference_chart_full_panel_verified"
                ],
                "candidate_consuming_rational_translated_class_atlas_verified": rational_atlas[
                    "rational_translated_class_atlas_verified"
                ],
                "rational_translated_atlas_row_count": rational_atlas[
                    "routed_panel"
                ]["row_count"],
                "identity_exception_branch_verified": rational_atlas[
                    "identity_exception_branch_verified"
                ],
                "selected_kernel_in_signed_backend_verified": signed_kernel[
                    "selected_kernel_in_signed_backend_verified"
                ],
                "source_image_effective_divisor_verified": all(
                    signed_root[key]
                    for key in (
                        "divisor_descended_to_coefficient_field",
                        "good_image_reencoded",
                        "destination_kummer_reencoded",
                    )
                ),
                "open": (
                    "exact factored source coordinates, a theorem-backed generic unordered {D,-D} fiber, 23 reduced localized finite fibers, a finite three-basis destination-group reconstruction, a fresh translated-Kummer replay, and a candidate-consuming rational translated-class atlas with one identity branch are now available; "
                    "the fixture root census remains producer-supplied and source-only divisor recovery/sign selection, the remaining exceptional/projective charts, and a transpose remain open; the exact selected-kernel branch does not supply the generic map"
                ),
            },
            "2_end_to_end_correspondence": {
                "status": "partial",
                "completed": [
                    "selected kernel has order 27 in the exact source construction",
                    "three generators collapse at Kummer level and a transverse control is distinguished",
                    "hash-bound actual-group-law dual verifier interface exists",
                    "one generic source-image divisor is encoded in the destination Jacobian and its inverse/identity laws pass",
                    "both exact lift orbits are encoded and verified as opposite destination-group classes",
                    "the four-fixture additive ladder passes exact destination doubling and addition with unique signs",
                    "twelve additional exact destination relations orient thirteen more fixtures, including four held-out signs selected before interpolation",
                    "six additional exact destination relations orient six fresh fixtures, including four fresh-heldout signs selected before interpolation",
                    "the factored localized Tian graph replays all nineteen selected source/divisor pairs",
                    "23 retained localized fibers replay as reduced two-lift pairs and pass the finite orientation-swap mutation",
                    "all 23 retained fixtures and their negatives pass a three-basis actual-group-law reconstruction; basis-sign and source-coefficient mutations match neither Tian candidate",
                    "all 23 retained fixtures execute their coefficient-derived translated-anchor edge with fresh destination arithmetic and uniquely select the frozen source and neighbor signs; all three mutations are rejected",
                    "the generic symmetric Tian fiber is independently certified as exactly {D,-D} on the dense main-chart intersection, with twelve ordered roots before quotienting support permutations",
                    "the candidate-consuming rational translated-class atlas covers all 24 retained +P rows, including exact P:alternate identity arithmetic",
                    "all 27 elements of the selected quotient kernel evaluate to the direct base fiber and return exact destination zero under the strict signed-backend kernel branch; a transverse 3-torsion control is distinguished",
                ],
                "evidence": [
                    "artifacts/evidence.json",
                    "artifacts/p224_point_map_status.json",
                    "src/polarized_dual_verifier.py",
                    "artifacts/p224_jacobian_km.json",
                    "artifacts/p224_signed_orientation.json",
                    "artifacts/p224_additive_ladder.json",
                    "artifacts/p224_symmetric_ladder.json",
                    "artifacts/p224_interpolation_destination_orientation.json",
                    "artifacts/p224_weight_four_rational_destination_orientation.json",
                    "artifacts/p224_symbolic_tian_graph.json",
                    "artifacts/p224_tian_sign_obstruction.json",
                    "artifacts/p224_basis_homomorphism.json",
                    "artifacts/p224_anchored_kummer_chart.json",
                    "artifacts/p224_translated_kummer_replay.json",
                    "artifacts/p224_generic_two_lift.json",
                    "artifacts/p224_rational_translated_chart.json",
                    "artifacts/p224_rational_translated_atlas.json",
                    "artifacts/p224_signed_kernel_branch.json",
                ],
                "finite_basis_homomorphism_fixture_count": basis_homomorphism[
                    "finite_homomorphism_certificate"
                ]["fixture_count"],
                "finite_basis_homomorphism_measured_wall_seconds": basis_homomorphism[
                    "measured_wall_seconds"
                ],
                "finite_anchored_sign_atlas_fixture_count": anchored_chart[
                    "finite_atlas"
                ]["fixture_count"],
                "finite_anchored_sign_atlas_verified": anchored_chart[
                    "finite_anchored_sign_atlas_verified"
                ],
                "finite_translated_kummer_replay_verified": translated_kummer[
                    "finite_translated_kummer_replay_verified"
                ],
                "finite_translated_kummer_fixture_count": translated_kummer[
                    "translated_kummer_certificate"
                ]["fixture_count"],
                "finite_translated_kummer_measured_wall_seconds": translated_kummer[
                    "measured_wall_seconds"
                ],
                "finite_translated_kummer_mutations_rejected": translated_kummer[
                    "checks"
                ]["all_three_mutations_rejected"],
                "generic_two_lift_structure_verified": generic_two_lift[
                    "generic_two_lift_structure_verified"
                ],
                "candidate_consuming_rational_translated_class_atlas_verified": rational_atlas[
                    "rational_translated_class_atlas_verified"
                ],
                "identity_exception_branch_verified": rational_atlas[
                    "identity_exception_branch_verified"
                ],
                "selected_kernel_in_signed_backend_verified": signed_kernel[
                    "selected_kernel_in_signed_backend_verified"
                ],
                "selected_kernel_cardinality": signed_kernel["source_kernel"][
                    "cardinality"
                ],
                "selected_kernel_measured_wall_seconds": signed_kernel[
                    "timing"
                ]["measured_wall_seconds"],
                "executable_signed_dual_composition_complete": point_map[
                    "polarized_dual_certificate"
                ]["executable_signed_dual_composition_complete"],
                "open": (
                    "global signed correspondence beyond the generic unordered two-lift theorem and passing finite translated-Kummer replay, a source-only rational sign formula, the remaining exceptional charts, "
                    "and both multiplier-three compositions; the selected-kernel exceptional branch is now exact but is not a generic map"
                ),
            },
            "3_practical_jacobian_arithmetic": {
                "status": "generic_destination_arithmetic_executed",
                "completed": [
                    "two rational smooth contacts and [D3-3P1] encoding",
                    "exact accepted-quartic Sage Khuri-Makdisi handoff",
                    "receipt assertions for zero, addition, negation, scalar multiplication, addflip, and divisor round trip",
                    "local exact plane-quartic coordinate ring and Khuri-Makdisi large-model backend",
                    "canonical-origin conic gives an explicit degree-eight base divisor and degree-five residual",
                    "one generic source-image class passes nonzero, sign-distinction, identity, inverse-sum, and doubling-rank checks",
                    "the second Tian lift orbit is encoded and equals the first orbit's destination-group inverse",
                    "all eight P/Q/P+Q/2P candidate divisors encode at rank 14 and the selected signs pass exact doubling/addition",
                    "all 46 candidates for the 23-fixture interpolation batches encode at rank 14 and eighteen relations select one sign assignment each",
                    "all 23 selected classes are reconstructed from three basis images by exact destination addition/scalar multiplication, and all 23 explicit negatives recover the alternate classes",
                    "all 46 finite source candidates execute fresh candidate-plus-anchor destination additions and both neighbor-sign comparisons across the 23 anchored edges",
                    "a fixed-minor rational translated-class atlas routes 22 rows through the Q chart, P:selected through a secondary chart, and P:alternate through an exact identity branch",
                ],
                "evidence": [
                    "artifacts/p224_jacobian_prerequisites.json",
                    "src/export_p224_sage_jacobian.py",
                    "handoff/p224_jacobian_km.sage",
                    "src/p224_jacobian_km.py",
                    "artifacts/p224_jacobian_km.json",
                    "artifacts/p224_signed_divisor_orbits.json",
                    "artifacts/p224_signed_orientation.json",
                    "artifacts/p224_additive_ladder.json",
                    "artifacts/p224_symmetric_ladder.json",
                    "artifacts/p224_interpolation_destination_orientation.json",
                    "artifacts/p224_weight_four_rational_destination_orientation.json",
                    "artifacts/p224_basis_homomorphism.json",
                    "artifacts/p224_anchored_kummer_chart.json",
                    "artifacts/p224_translated_kummer_replay.json",
                    "artifacts/p224_rational_translated_chart.json",
                    "artifacts/p224_rational_translated_atlas.json",
                    "artifacts/p224_signed_kernel_branch.json",
                ],
                "rational_base_checks_pass": prerequisites["verification"]["all_checks_pass"],
                "executed_generic_group_law_receipt": all(
                    jacobian["group_law_checks"].values()
                ),
                "reference_backend_measured_wall_seconds": jacobian[
                    "measured_wall_seconds"
                ],
                "additive_ladder_measured_wall_seconds": additive_ladder[
                    "measured_wall_seconds"
                ],
                "translated_kummer_replay_measured_wall_seconds": translated_kummer[
                    "measured_wall_seconds"
                ],
                "rational_translated_atlas_verified": rational_atlas[
                    "rational_translated_class_atlas_verified"
                ],
                "identity_exception_branch_verified": rational_atlas[
                    "identity_exception_branch_verified"
                ],
                "selected_kernel_zero_branch_verified": signed_kernel[
                    "selected_kernel_in_signed_backend_verified"
                ],
                "open": (
                    "derive source-only Tian divisor recovery/sign selection on top of the candidate-consuming rational translated-class atlas, extend divisor encoding across the remaining exceptional charts, certify the global forward map, "
                    "and implement pi-dagger retraction"
                ),
            },
            "4_p256_separate_reconstruction": {
                "status": "partial",
                "completed": [
                    "P-256-specific non-scalar-Frobenius theta reconstruction",
                    "all 28 labeled bitangents, projective cocycle, Hilbert-90 descent, and smooth F_p quartic",
                    "retained P-256 marking/descent replay through the portable receipt verifier",
                    "P-256 destination bridge/root/dual verifier implementations",
                ],
                "evidence": [
                    "artifacts/p256_finite_field_theta.json",
                    "artifacts/p256_full_bitangents.json",
                    "artifacts/p256_descent_status.json",
                    "src/marking_descent_receipt.py",
                    "src/destination_weil_bridge.py",
                    "src/signed_divisor_lift.py",
                    "src/polarized_dual_verifier.py",
                ],
                "all_local_descent_checks_pass": all(
                    p256["descent_diagnostic"]["local_python_checks"].values()
                ),
                "open": "checkpoint-admitted exact bridge run, source-image signed root, and P-256 correspondence backend",
            },
            "5_complexity_changing_mechanisms": {
                "status": "bounded_screen_complete_no_qualifying_mechanism",
                "completed": "primary-source exponent screen and executable full-stage exponent admission function",
                "evidence": [
                    "artifacts/complexity_mechanism_status.json",
                    "src/complexity_mechanism_status.py",
                ],
                "same_field_route_admitted": complexity["accepted_route"]["admitted"],
                "same_field_complete_exponent_in_p": complexity["accepted_route"][
                    "complete_exponent_in_p"
                ],
                "open": (
                    "no smaller-field subgroup-preserving transfer and no fixed-genus-three complete "
                    "relation algorithm below exponent 1/2 was identified"
                ),
                "nonclaim": complexity["nonclaim"],
            },
            "6_independent_quotient_certification": {
                "status": "verifier_ready_counts_missing",
                "completed": [
                    "exact expected (1-t*T+p*T^2)^3 polynomial",
                    "independent-count verifier reconstructing c1,c2,c3 by Newton identities and c4,c5,c6 by the functional equation",
                    "hash-bound degree-1/2/3 count certificate schema and mutation controls",
                ],
                "evidence": [
                    "artifacts/p224_frobenius_certificate.json",
                    "src/independent_frobenius_verifier.py",
                ],
                "full_independent_certification": frobenius["certification_status"][
                    "full_independent_certification"
                ],
                "open": "produce independent #C(F_p), #C(F_(p^2)), and #C(F_(p^3)) receipts",
            },
        },
        "summary": {
            "fully_closed_items": [],
            "interface_or_evidence_advanced_items": [1, 2, 3, 4, 5, 6],
            "weakest_open_obligation": (
                    "global signed P-224 correspondence and transpose: the generic unordered fiber is {D,-D}, the finite replay selects all retained signs, the candidate-consuming rational translated-class atlas covers its 24-row +P panel including the identity, and the exact 27-element kernel branch returns destination zero, so derive the source-only divisor/sign formula and cover the remaining exceptional fixtures, "
                "then verify pi-dagger*pi=[3] with actual group laws"
            ),
            "scientific_execution_blocker": (
                    "the factored weight-54 source formula, generic unordered {D,-D} theorem, 23 reduced localized finite fibers, their finite three-basis homomorphism/sign replay, complete finite translated-Kummer execution, candidate-consuming rational translated-class atlas, and exact selected-kernel zero branch are available, but the fixture root census remains producer-supplied and source-only divisor recovery/sign selection, "
                "remaining exceptional-chart coverage, and an executable transpose correspondence are unavailable"
            ),
        },
    }


def main():
    result = build_status()
    output = ROOT / "artifacts" / "follow_on_status.json"
    output.write_text(json.dumps(result, indent=2, sort_keys=True) + "\n")
    print(output)


if __name__ == "__main__":
    main()
