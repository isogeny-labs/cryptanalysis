"""Committed evaluator test binding the non-ecdlp implementation-verification
claim for the typed IR + seeded census (continuation lead 1, PR #2762).

Runs the full census end-to-end (3 development primes x 3 semantic classes x
2 instances): IR generation with seed manifests, propagator runs, and
agreement against the independent exhaustive ground truth. Asserts overall
PASS.

Prerequisites: the ca-icx suite binary and the receipted fp_trail_solver
binary. Skips with an explicit reason when a binary is missing; never passes
silently.
"""

from __future__ import annotations

import subprocess
import sys
from pathlib import Path

try:
    import pytest
except ImportError:  # standalone execution without pytest
    pytest = None

HERE = Path(__file__).resolve().parent
SUITE_BIN = HERE.parents[2] / "suite" / "target" / "release" / "ca-icx"
SOLVER_BIN = HERE / "fp_trail_solver"


def test_fp_m3_census_agreement():
    missing = [str(p) for p in (SUITE_BIN, SOLVER_BIN) if not p.is_file()]
    if missing:
        reason = f"census binaries not built: {', '.join(missing)}"
        if pytest is None:
            raise SystemExit(f"SKIP ({reason}); build both binaries first")
        pytest.skip(reason)
    result = subprocess.run(
        [sys.executable, str(HERE / "run_census.py")],
        capture_output=True, text=True, cwd=HERE, timeout=7200)
    assert result.returncode == 0, result.stdout + result.stderr
    assert "overall: PASS" in result.stdout, result.stdout
