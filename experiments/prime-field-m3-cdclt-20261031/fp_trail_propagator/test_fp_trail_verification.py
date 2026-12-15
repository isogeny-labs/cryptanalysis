"""Committed evaluator test binding the non-ecdlp implementation-verification
claim for the dev-scale F_p trail propagator.

Runs the full exhaustive verification end-to-end (three disclosed development
fixtures: p=7 oracle parity, p=11, p=61) and asserts overall PASS.

Prerequisites: the receipted solver binary (``make all`` in this directory)
and the ca-icx suite binary (``cargo build --release --bin ca-icx`` in
``suite/``). When a binary is missing the test skips with an explicit reason;
it never passes silently.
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


def test_fp_trail_exhaustive_verification():
    missing = [str(p) for p in (SUITE_BIN, SOLVER_BIN) if not p.is_file()]
    if missing:
        reason = f"verification binaries not built: {', '.join(missing)}"
        if pytest is None:
            raise SystemExit(f"SKIP ({reason}); build both binaries first")
        pytest.skip(reason)
    result = subprocess.run(
        [sys.executable, str(HERE / "run_verification.py")],
        capture_output=True, text=True, cwd=HERE, timeout=3600)
    assert result.returncode == 0, result.stdout + result.stderr
    assert "overall: PASS" in result.stdout, result.stdout
