import importlib.util
import sys
import unittest
from pathlib import Path


ROOT = Path(__file__).parents[1]
SPEC = importlib.util.spec_from_file_location(
    "p224_rational_translated_chart_v3",
    ROOT / "src" / "p224_rational_translated_chart_v3.py",
)
chart = importlib.util.module_from_spec(SPEC)
assert SPEC.loader is not None
sys.modules[SPEC.name] = chart
SPEC.loader.exec_module(chart)


class RationalTranslatedChartV3Tests(unittest.TestCase):
    def test_admitted_v2_source_hash_is_exact(self):
        self.assertEqual(
            chart.v2.sha256(chart.V2_SOURCE),
            chart.LEGACY_V2_SOURCE_SHA256,
        )

    def test_structural_comparison_ignores_reference_determinant_metadata(self):
        base = {
            "operation": "kernel",
            "label": "control",
            "input_row_count": 3,
            "width": 4,
            "rank": 2,
            "selected_row_indices": [0, 2],
            "pivot_columns": [1, 3],
            "reference_minor_determinant_sha256": "a" * 64,
            "evaluation_row_swaps": 0,
        }
        alternate = dict(base)
        alternate["reference_minor_determinant_sha256"] = "b" * 64
        alternate["evaluation_row_swaps"] = 1
        self.assertEqual(
            chart.structural_schedule([base]),
            chart.structural_schedule([alternate]),
        )

    def test_frozen_missing_panel_is_exact(self):
        self.assertEqual(
            chart.FROZEN_V2_MISSING,
            {
                ("two_Q", "alternate"),
                ("two_R", "selected"),
                ("two_R", "alternate"),
            },
        )


if __name__ == "__main__":
    unittest.main()
