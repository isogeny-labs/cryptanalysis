from collections import Counter
from itertools import pairwise, permutations
from pathlib import Path
import random
import os
import subprocess
from tempfile import TemporaryDirectory
import unittest

from compare import passes, schedule, summarize_batch
from fixtures import ARMS, ORDERS, SHAPES, supports


class PanelTests(unittest.TestCase):
    def test_order_balance(self):
        self.assertEqual(ORDERS[-1], ["select"] * 2)
        for position in zip(*ORDERS[:-1]):
            self.assertEqual(Counter(position), dict.fromkeys(ARMS, 2))
        neighbors = Counter(pair for row in ORDERS[:-1] for pair in pairwise(row))
        self.assertEqual(neighbors, dict.fromkeys(permutations(ARMS, 2), 2))

    def test_matched_supports(self):
        for dim, degree, n in SHAPES:
            layouts = supports(dim, degree, n, 1, lambda role: random.Random(13))
            for powers in layouts.values():
                self.assertEqual(sorted(set(powers)), powers)
                self.assertEqual(len(powers), n)
                self.assertEqual(powers[0], (0,) * dim)
                self.assertEqual(powers[-1], (degree,) * dim)
            self.assertEqual([p[:-1] for p in layouts["adjacent"]],
                             [p[:-1] for p in layouts["spaced"]])
            self.assertNotEqual(layouts["spaced"], layouts["adjacent"])

    def test_loss_and_rejection_of_bad_records(self):
        routes = {"select": "horner", "cutoff": "taylor", "gaps": "taylor"}
        case = dict(id="example", routes={"1024": routes}, layout="uniform", dimension=3, radius=1)
        events = []
        for item in schedule(case, 1024):
            arm = item["arm"]
            method = routes.get(arm, arm)
            d = 12 if arm == "gaps" else 1
            warm = 150 if method == "horner" else 80
            text = f"batch\t1024\t{method}\t{d}\t19\t{warm}\t1000\t3\n"
            events.append(dict(item, status=0, stdout=text))
        row = summarize_batch(case, 1024, iter(events))
        self.assertTrue(row["primary"] and row["clear"])
        self.assertEqual((row["select_loss"], row["gaps_loss"], row["gaps_excess"]), (70, 0, 11))
        for bad in (events[:-1], events[::-1], [dict(events[0], status=1), *events[1:]],
                    [dict(events[0], stdout=events[0]["stdout"].replace("horner", "taylor")), *events[1:]]):
            with self.assertRaises(ValueError):
                summarize_batch(case, 1024, iter(bad))

    def test_criterion_needs_lower_loss_and_every_seed(self):
        totals = dict(select_ms=100, gaps_ms=95, select_loss_ms=7, gaps_loss_ms=3)
        self.assertTrue(passes(totals, [totals] * 3, "select"))
        self.assertFalse(passes(dict(totals, gaps_loss_ms=7), [totals] * 3, "select"))
        self.assertFalse(passes(totals, [totals] * 2 + [dict(totals, gaps_ms=101)], "select"))

    @unittest.skipUnless("POLYNOMIAL_WORKER" in os.environ, "set path to break_even")
    def test_worker_checks_individual_answers_even_if_the_sum_is_correct(self):
        with TemporaryDirectory() as folder:
            path = Path(folder) / "bad.tsv"
            path.write_text("1 1 1 2\n1\t1\n0\t-1\n0\t1\n" + "0 1 " * 4096 + "\n")
            for arm in ARMS:
                result = subprocess.run([os.environ["POLYNOMIAL_WORKER"], path, "batch-" + arm, "2"],
                                        capture_output=True, text=True, timeout=5)
                self.assertNotEqual(result.returncode, 0)
                self.assertIn("mismatch at query 0", result.stderr)
