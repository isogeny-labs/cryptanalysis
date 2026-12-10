import importlib.util
import sys
import unittest
from pathlib import Path


MODULE = Path(__file__).parents[1] / "src" / "build_follow_on_status.py"
SPEC = importlib.util.spec_from_file_location("build_follow_on_status", MODULE)
status = importlib.util.module_from_spec(SPEC)
assert SPEC.loader is not None
sys.modules["build_follow_on_status"] = status
SPEC.loader.exec_module(status)


class FollowOnStatusTests(unittest.TestCase):
    def test_no_owner_obligation_is_overclaimed(self):
        result = status.build_status()
        self.assertEqual(result["summary"]["fully_closed_items"], [])
        self.assertTrue(result["items"]["1_p224_source_to_jacobian_map"]["retained_p224_marking_available"])
        self.assertTrue(result["items"]["1_p224_source_to_jacobian_map"]["source_image_effective_divisor_verified"])
        self.assertTrue(result["items"]["1_p224_source_to_jacobian_map"]["additive_fixture_ladder_verified"])
        self.assertTrue(result["items"]["1_p224_source_to_jacobian_map"]["permutation_invariant_samples_ready"])
        self.assertEqual(result["items"]["1_p224_source_to_jacobian_map"]["selected_interpolation_sample_count"], 4)
        self.assertEqual(result["items"]["1_p224_source_to_jacobian_map"]["first_rational_rung_training_target"], 13)
        self.assertEqual(
            result["items"]["1_p224_source_to_jacobian_map"][
                "fresh_rung_verified_root_count"
            ],
            72,
        )
        self.assertEqual(
            result["items"]["1_p224_source_to_jacobian_map"][
                "total_oriented_fixture_count"
            ],
            23,
        )
        self.assertTrue(
            result["items"]["1_p224_source_to_jacobian_map"][
                "weight_four_rational_rung_rejected"
            ]
        )
        self.assertEqual(
            result["items"]["1_p224_source_to_jacobian_map"][
                "localized_two_lift_fixture_count"
            ],
            23,
        )
        self.assertEqual(
            result["items"]["1_p224_source_to_jacobian_map"][
                "localized_reduced_lift_count"
            ],
            46,
        )
        self.assertEqual(
            result["items"]["1_p224_source_to_jacobian_map"][
                "finite_orientation_separator"
            ],
            "s1",
        )
        self.assertFalse(
            result["items"]["1_p224_source_to_jacobian_map"][
                "generic_sign_selected"
            ]
        )
        self.assertTrue(
            result["items"]["1_p224_source_to_jacobian_map"][
                "finite_translated_kummer_replay_verified"
            ]
        )
        self.assertEqual(
            result["items"]["1_p224_source_to_jacobian_map"][
                "finite_translated_kummer_fixture_count"
            ],
            23,
        )
        self.assertTrue(
            result["items"]["1_p224_source_to_jacobian_map"][
                "fresh_destination_arithmetic_executed"
            ]
        )
        self.assertTrue(
            result["items"]["1_p224_source_to_jacobian_map"][
                "generic_two_lift_structure_verified"
            ]
        )
        self.assertEqual(
            result["items"]["1_p224_source_to_jacobian_map"][
                "generic_symmetric_divisor_fiber_cardinality"
            ],
            2,
        )
        self.assertEqual(
            result["items"]["1_p224_source_to_jacobian_map"][
                "generic_ordered_root_fiber_cardinality"
            ],
            12,
        )
        self.assertFalse(
            result["items"]["1_p224_source_to_jacobian_map"][
                "rational_translated_kummer_formula_verified"
            ]
        )
        self.assertFalse(
            result["items"]["1_p224_source_to_jacobian_map"][
                "single_Q_chart_full_panel_verified"
            ]
        )
        self.assertTrue(
            result["items"]["1_p224_source_to_jacobian_map"][
                "candidate_consuming_rational_translated_class_atlas_verified"
            ]
        )
        self.assertEqual(
            result["items"]["1_p224_source_to_jacobian_map"][
                "rational_translated_atlas_row_count"
            ],
            24,
        )
        self.assertTrue(
            result["items"]["1_p224_source_to_jacobian_map"][
                "identity_exception_branch_verified"
            ]
        )
        self.assertTrue(
            result["items"]["1_p224_source_to_jacobian_map"][
                "selected_kernel_in_signed_backend_verified"
            ]
        )
        self.assertTrue(
            result["items"]["2_end_to_end_correspondence"][
                "finite_translated_kummer_mutations_rejected"
            ]
        )
        self.assertTrue(
            result["items"]["2_end_to_end_correspondence"][
                "generic_two_lift_structure_verified"
            ]
        )
        self.assertTrue(
            result["items"]["2_end_to_end_correspondence"][
                "candidate_consuming_rational_translated_class_atlas_verified"
            ]
        )
        self.assertTrue(
            result["items"]["2_end_to_end_correspondence"][
                "identity_exception_branch_verified"
            ]
        )
        self.assertTrue(
            result["items"]["2_end_to_end_correspondence"][
                "selected_kernel_in_signed_backend_verified"
            ]
        )
        self.assertEqual(
            result["items"]["2_end_to_end_correspondence"][
                "selected_kernel_cardinality"
            ],
            27,
        )
        self.assertFalse(result["items"]["2_end_to_end_correspondence"]["executable_signed_dual_composition_complete"])
        self.assertTrue(result["items"]["3_practical_jacobian_arithmetic"]["executed_generic_group_law_receipt"])
        self.assertTrue(
            result["items"]["3_practical_jacobian_arithmetic"][
                "rational_translated_atlas_verified"
            ]
        )
        self.assertTrue(
            result["items"]["3_practical_jacobian_arithmetic"][
                "identity_exception_branch_verified"
            ]
        )
        self.assertTrue(
            result["items"]["3_practical_jacobian_arithmetic"][
                "selected_kernel_zero_branch_verified"
            ]
        )
        self.assertGreater(
            result["items"]["3_practical_jacobian_arithmetic"]["additive_ladder_measured_wall_seconds"],
            0,
        )
        self.assertFalse(result["items"]["5_complexity_changing_mechanisms"]["same_field_route_admitted"])
        self.assertFalse(result["items"]["6_independent_quotient_certification"]["full_independent_certification"])


if __name__ == "__main__":
    unittest.main()
