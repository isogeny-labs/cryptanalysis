"""Committed evaluator test binding the non-ecdlp implementation-verification
claim for the checked UNSAT proof-log machinery (continuation lead 1,
PR #2764).

Runs the full proof-check harness end-to-end (UNSAT fixtures: solver proof
tracing -> drat-trim offline verification -> independent Rust lemma replay ->
proof/lemma mutation controls) and asserts overall PASS.

Prerequisites: the ca-icx suite binary, the receipted fp_trail_solver binary
and drat-trim on PATH. Skips with an explicit reason when a prerequisite is
missing; never passes silently.
"""

from __future__ import annotations

import shutil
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


def test_fp_m3_proof_check():
    missing = [str(p) for p in (SUITE_BIN, SOLVER_BIN) if not p.is_file()]
    if shutil.which("drat-trim") is None:
        missing.append("drat-trim (not on PATH)")
    if missing:
        reason = f"proof-check prerequisites missing: {', '.join(missing)}"
        if pytest is None:
            raise SystemExit(f"SKIP ({reason}); build the binaries first")
        pytest.skip(reason)
    result = subprocess.run(
        [sys.executable, str(HERE / "run_proof_check.py")],
        capture_output=True, text=True, cwd=HERE, timeout=3600)
    assert result.returncode == 0, result.stdout + result.stderr
    assert "overall: PASS" in result.stdout, result.stdout
