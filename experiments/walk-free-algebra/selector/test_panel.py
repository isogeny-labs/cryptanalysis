import unittest

from panel import schedule, summarize_batch


def events():
    for item in schedule("example", 112):
        method = "Taylor" if item["arm"] == "taylor" else "Horner"
        # The selector routes to Horner here even though Taylor is cheaper.
        setup = {"select": 103, "horner": 100, "taylor": 40}[item["arm"]]
        text = f"batch\t112\t{method}\t5\t{setup}\t25\t970\t-3\n"
        yield dict(item, status=0, stdout=text)


class PanelTests(unittest.TestCase):
    def summarize(self, rows):
        return summarize_batch({"id": "example"}, 112, iter(rows))

    def test_separate_selection_cost_from_observed_excess(self):
        result = self.summarize(events())
        self.assertEqual(result["select_total"], 133)
        self.assertEqual(result["best_total"], 70)
        self.assertEqual(result["miss_ns"], 60)
        self.assertEqual(result["select_minus_best_ns"], 63)
        self.assertEqual(result["clear"], "taylor")
        self.assertEqual(result["aa_1"], 1)

    def test_incomplete_reordered_and_failed(self):
        for change in ("missing", "reordered", "failed", "checksum", "choice"):
            rows = list(events())
            if change == "missing":
                rows.pop()
            elif change == "reordered":
                rows[1], rows[2] = rows[2], rows[1]
            elif change == "failed":
                rows[5]["status"] = "timeout"
            elif change == "checksum":
                rows[-1]["stdout"] = rows[-1]["stdout"].replace("-3", "3")
            else:
                rows[2]["stdout"] = rows[2]["stdout"].replace("Horner", "Taylor")
            with self.subTest(change=change), self.assertRaises(ValueError):
                self.summarize(rows)
