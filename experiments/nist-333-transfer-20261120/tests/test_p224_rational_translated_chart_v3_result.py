import json
import unittest
from pathlib import Path


ROOT = Path(__file__).parents[1]


class RationalTranslatedChartV3ResultTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.result = json.loads(
            (
                ROOT
                / "artifacts"
                / "p224_rational_translated_chart.json"
            ).read_text()
        )

    def test_single_q_chart_failure_is_retained_exactly(self):
        self.assertEqual(
            self.result["format"],
            "nist-p224-rational-translated-chart-v3",
        )
        self.assertFalse(self.result["passed"])
        failed = {
            (row["fixture"], row["orientation"], row["error_message"])
            for row in self.result["strict_replay"]["rows"]
            if not row["chart_defined"]
        }
        self.assertEqual(
            failed,
            {
                (
                    "P",
                    "alternate",
                    "fixed minor determinant vanished at column 27",
                ),
                (
                    "P",
                    "selected",
                    "fixed minor determinant vanished at column 29",
                ),
            },
        )

    def test_other_22_rows_pass_exactly(self):
        defined = [
            row
            for row in self.result["strict_replay"]["rows"]
            if row["chart_defined"]
        ]
        self.assertEqual(len(defined), 22)
        self.assertTrue(
            all(
                row["all_recorded_minors_nonzero"]
                and row["output_rank"] == 14
                and row["ordinary_backend_equal"]
                for row in defined
            )
        )
        self.assertEqual(
            sum(row["selected_neighbor_equal"] is True for row in defined),
            11,
        )

    def test_mandatory_mutations_reject(self):
        controls = self.result["mutation_controls"]
        self.assertTrue(
            controls["duplicate_column_schedule_mutation_rejected"]
        )
        self.assertTrue(controls["divisor_coefficient"]["rejected"])
        self.assertTrue(controls["anchor_sign"]["rejected"])
        self.assertFalse(
            self.result["structural_schedule_comparison"][
                "structurally_differ"
            ]
        )


if __name__ == "__main__":
    unittest.main()
