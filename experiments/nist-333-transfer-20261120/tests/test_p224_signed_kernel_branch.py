import importlib.util
import itertools
import json
import sys
import unittest
from dataclasses import dataclass
from pathlib import Path


ROOT = Path(__file__).parents[1]
SPEC = importlib.util.spec_from_file_location(
    "p224_signed_kernel_branch",
    ROOT / "src" / "p224_signed_kernel_branch.py",
)
kernel = importlib.util.module_from_spec(SPEC)
assert SPEC.loader is not None
sys.modules["p224_signed_kernel_branch"] = kernel
SPEC.loader.exec_module(kernel)


@dataclass(frozen=True)
class FakeValue:
    value: str

    def as_json(self):
        return self.value


def fake_product(coefficients):
    label = "".join(map(str, coefficients))
    return ((FakeValue(f"x-{label}"), FakeValue(f"y-{label}")), None, None)


class SignedKernelBranchTests(unittest.TestCase):
    def test_protocol_and_bound_inputs_are_exact(self):
        observed = kernel.bound_input_hashes()
        self.assertEqual(observed, kernel.BOUND_INPUTS)

    def test_actual_kernel_evidence_schema_is_qualified(self):
        evidence = json.loads((ROOT / "artifacts" / "evidence.json").read_text())
        retained = kernel.p224_kernel_record(evidence)
        self.assertEqual(retained["cardinality"], 27)
        self.assertEqual(len(retained["generators"]), 3)
        self.assertEqual(
            retained["generator_matrix_mod_3"],
            kernel.ft.nist.P224_ZERO_DIAGONAL_INCIDENCE_KERNEL_MATRIX,
        )

    def test_strict_lookup_covers_exactly_f3_cubed(self):
        rows = {
            coefficients: fake_product(coefficients)
            for coefficients in itertools.product(range(3), repeat=3)
        }
        table = kernel.build_reverse_table(rows)
        self.assertEqual(len(table), 27)
        zero = object()
        for coefficients, product in rows.items():
            recovered, output = kernel.signed_kernel_lookup(product, table, zero)
            self.assertEqual(recovered, coefficients)
            self.assertIs(output, zero)

    def test_missing_entry_is_rejected(self):
        rows = {
            coefficients: fake_product(coefficients)
            for coefficients in itertools.product(range(3), repeat=3)
        }
        table = kernel.build_reverse_table(rows)
        table.pop(kernel.source_key(rows[(2, 2, 2)]))
        with self.assertRaisesRegex(ValueError, "incomplete"):
            kernel.require_complete_table(table)

    def test_outside_point_is_rejected(self):
        rows = {
            coefficients: fake_product(coefficients)
            for coefficients in itertools.product(range(3), repeat=3)
        }
        table = kernel.build_reverse_table(rows)
        with self.assertRaisesRegex(ValueError, "outside"):
            kernel.signed_kernel_lookup(
                ((FakeValue("outside-x"), FakeValue("outside-y")), None, None),
                table,
                object(),
            )

    def test_digest_mutation_is_rejected(self):
        observed = dict(kernel.BOUND_INPUTS)
        expected = dict(kernel.BOUND_INPUTS)
        expected["artifacts/evidence.json"] = "0" * 64
        with self.assertRaisesRegex(ValueError, "evidence.json"):
            kernel.validate_bound_hashes(expected, observed)

    def test_zero_laws_use_class_equality_not_matrix_digest(self):
        receipt = {
            "zero_plus_zero_equal": True,
            "negative_zero_equal": True,
            "zero_plus_zero_sha256": "1" * 64,
            "negative_zero_sha256": "2" * 64,
        }
        self.assertTrue(kernel.zero_laws_pass(receipt))
        receipt["negative_zero_equal"] = False
        self.assertFalse(kernel.zero_laws_pass(receipt))


if __name__ == "__main__":
    unittest.main()
