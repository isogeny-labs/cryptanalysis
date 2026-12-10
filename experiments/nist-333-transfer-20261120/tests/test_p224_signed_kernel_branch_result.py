import hashlib
import itertools
import json
import unittest
from pathlib import Path


ROOT = Path(__file__).parents[1]


def sha256(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


class SignedKernelBranchResultTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.result = json.loads(
            (ROOT / "artifacts" / "p224_signed_kernel_branch.json").read_text()
        )

    def test_artifact_is_bound_to_exact_producer_protocol_and_inputs(self):
        result = self.result
        self.assertEqual(result["format"], "nist-p224-signed-kernel-branch-v1")
        self.assertEqual(
            result["producer_sha256"],
            sha256(ROOT / "src" / "p224_signed_kernel_branch.py"),
        )
        self.assertEqual(
            result["protocol_sha256"],
            sha256(ROOT / "P224_SIGNED_KERNEL_BRANCH_PROTOCOL_V3.md"),
        )
        for relative, expected in result["input_sha256"].items():
            self.assertEqual(sha256(ROOT / relative), expected, relative)
        self.assertEqual(
            result["admitted_v2_producer_sha256"],
            "fcd7cf8738101ad3d267b054c4f7316538066c20ab90dc07a0f5a04c600f6a00",
        )
        self.assertEqual(
            result["admitted_v2_state_sha256"],
            "11b74c03dc6d66ebda48f17db4f2ab98d7c10e04c288fd7a5f5978425b794173",
        )

    def test_all_selected_kernel_elements_replay_to_signed_zero(self):
        result = self.result
        source = result["source_kernel"]
        branch = result["signed_destination_branch"]
        direct_rows = source["direct_fiber_rows"]
        lookup_rows = branch["lookup_rows"]
        triples = set(itertools.product(range(3), repeat=3))

        self.assertEqual(source["cardinality"], 27)
        self.assertEqual(len(direct_rows), 27)
        self.assertEqual(len(lookup_rows), 27)
        self.assertEqual(
            {tuple(row["coefficients"]) for row in direct_rows}, triples
        )
        self.assertEqual(
            {tuple(row["coefficients"]) for row in lookup_rows}, triples
        )
        self.assertEqual(
            len({row["source_product_sha256"] for row in direct_rows}), 27
        )
        self.assertTrue(all(row["exact_base_image_equal"] for row in direct_rows))
        self.assertEqual(
            {row["image_sha256"] for row in direct_rows},
            {source["generic_guard_image_sha256"]},
        )
        self.assertTrue(
            all(
                row["recovered_coefficients"] == row["coefficients"]
                and row["output_is_exact_zero_matrix"]
                and row["output_matrix_sha256"]
                == branch["destination_zero_matrix_sha256"]
                for row in lookup_rows
            )
        )

    def test_actual_group_zero_laws_use_equality_not_matrix_normal_form(self):
        laws = self.result["signed_destination_branch"]["zero_group_laws"]
        self.assertTrue(laws["admitted_prior_state"])
        self.assertTrue(laws["zero_plus_zero_equal"])
        self.assertTrue(laws["negative_zero_equal"])
        self.assertNotEqual(
            laws["negative_zero_sha256"], laws["zero_plus_zero_sha256"]
        )

    def test_transverse_and_mutation_controls_reject(self):
        controls = self.result["negative_controls"]
        transverse = controls["transverse_three_torsion"]
        source_digests = {
            row["source_product_sha256"]
            for row in self.result["source_kernel"]["direct_fiber_rows"]
        }
        self.assertTrue(controls["transverse_branch_rejected"])
        self.assertTrue(transverse["image_differs_from_selected_kernel_fiber"])
        self.assertNotIn(transverse["source_product_sha256"], source_digests)
        self.assertTrue(controls["bound_input_digest_mutation_rejected"])
        self.assertTrue(controls["missing_222_entry_rejected"])
        self.assertTrue(controls["wrong_output_rejected"])

    def test_claim_boundary_remains_narrow(self):
        result = self.result
        self.assertTrue(result["passed"])
        self.assertTrue(result["selected_kernel_in_signed_backend_verified"])
        self.assertTrue(all(result["checks"].values()))
        self.assertFalse(result["source_only_generic_signed_map_verified"])
        self.assertFalse(result["global_exceptional_atlas_verified"])
        self.assertFalse(result["polarized_dual_composition_verified"])
        self.assertFalse(result["complexity_reduction_established"])
        self.assertEqual(result["standing"], "producer-unverified")


if __name__ == "__main__":
    unittest.main()
