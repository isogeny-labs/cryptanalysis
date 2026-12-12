"""CLI negative controls. Set POLYNOMIAL_WORKER to the release break_even path."""

import os
from pathlib import Path
import subprocess
from tempfile import TemporaryDirectory
import unittest


@unittest.skipUnless("POLYNOMIAL_WORKER" in os.environ, "no Rust worker supplied")
class WorkerTests(unittest.TestCase):
    def test_cancelling_answer_errors_and_ambiguous_batch_lengths(self):
        with TemporaryDirectory() as folder:
            fixture = Path(folder) / "corrupt.tsv"
            # P(x) = x at -1 and +1. Both answers are false but their sum is right.
            fixture.write_text("1 1 1 2\n1\t1\n0\t-1\n0\t1\n" + "0 1 " * 4096 + "\n")
            for arm in ("horner", "taylor", "select"):
                command = [os.environ["POLYNOMIAL_WORKER"], fixture, "batch-" + arm]
                for arg, error in (("2", "mismatch at query 0"), ("1,2", "single query count")):
                    result = subprocess.run([*command, arg], capture_output=True, text=True, timeout=5)
                    with self.subTest(arm=arm, arg=arg):
                        self.assertNotEqual(result.returncode, 0)
                        self.assertIn(error, result.stderr)
