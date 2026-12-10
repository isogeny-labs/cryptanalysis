import importlib.util
import json
import sys
import unittest
from pathlib import Path


ROOT = Path(__file__).parents[1]
SPEC = importlib.util.spec_from_file_location(
    "p224_rational_translated_atlas",
    ROOT / "src" / "p224_rational_translated_atlas.py",
)
atlas = importlib.util.module_from_spec(SPEC)
assert SPEC.loader is not None
sys.modules[SPEC.name] = atlas
SPEC.loader.exec_module(atlas)


class RationalTranslatedAtlasTests(unittest.TestCase):
    def test_frozen_v3_boundary_hash_is_exact(self):
        self.assertEqual(
            atlas.v2.sha256(atlas.V3_ARTIFACT),
            atlas.V3_ARTIFACT_SHA256,
        )

    def test_frozen_boundary_has_only_the_two_P_rows(self):
        result = json.loads(atlas.V3_ARTIFACT.read_text())
        failed = {
            (row["fixture"], row["orientation"], row["error_message"])
            for row in result["strict_replay"]["rows"]
            if not row["chart_defined"]
        }
        self.assertEqual(
            failed,
            {
                (
                    "P",
                    "selected",
                    "fixed minor determinant vanished at column 29",
                ),
                (
                    "P",
                    "alternate",
                    "fixed minor determinant vanished at column 27",
                ),
            },
        )

    def test_atlas_result_covers_all_24_rows(self):
        result = json.loads(
            (
                ROOT
                / "artifacts"
                / "p224_rational_translated_atlas.json"
            ).read_text()
        )
        self.assertEqual(
            result["format"],
            "nist-p224-rational-translated-atlas-v1",
        )
        self.assertTrue(result["passed"])
        self.assertTrue(all(result["checks"].values()))
        rows = result["routed_panel"]["rows"]
        self.assertEqual(len(rows), 24)
        self.assertEqual(
            sum(row["atlas_route"] == "Q_fixed_minor_chart" for row in rows),
            22,
        )
        self.assertEqual(
            sum(
                row["atlas_route"] == "P_selected_fixed_minor_chart"
                for row in rows
            ),
            1,
        )
        self.assertEqual(
            sum(row["atlas_route"] == "identity_exception" for row in rows),
            1,
        )
        self.assertEqual(
            sum(row["selected_neighbor_equal"] is True for row in rows),
            12,
        )

    def test_identity_branch_is_sign_sensitive(self):
        result = json.loads(
            (
                ROOT
                / "artifacts"
                / "p224_rational_translated_atlas.json"
            ).read_text()
        )
        identity = result["P_alternate_identity"]
        self.assertTrue(identity["ordinary_sum_equals_identity"])
        self.assertFalse(identity["selected_two_P_neighbor_equals_identity"])
        secondary = result["secondary_P_selected"]
        self.assertEqual(secondary["schedule_entry_count"], 14)
        self.assertTrue(secondary["ordinary_backend_equal"])
        self.assertTrue(secondary["selected_neighbor_equal"])


if __name__ == "__main__":
    unittest.main()
