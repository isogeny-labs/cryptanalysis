#!/usr/bin/env python3
"""Exploratory genus-2 lever screen on historical seed 1 only."""
import datetime as dt
import json
from pathlib import Path
import subprocess
import time

ROOT = Path(__file__).resolve().parents[5]
BIN = ROOT / "suite/target/release/ca-ic"
OUT = Path(__file__).with_name("pilot-runs.jsonl")
ARMS = {
    "walk": ["--relations", "walk"],
    "comb": ["--relations", "walk", "--restart-comb", "8"],
    "fast": ["--relations", "walk", "--fast-places"],
    "decomp": ["--relations", "decomposition"],
    "decompfold": ["--relations", "decomposition", "--decomp-fold"],
}

with OUT.open("w") as raw:
    for nb in (16, 20, 24, 28):
        for arm, extra in ARMS.items():
            argv = [str(BIN), "hec", "run", "--model", "hyperelliptic", "--genus", "2",
                    "--source", "jacobi", "--n-bits", f"{nb},56", "--seed", "1",
                    "--run-seed", "1001", "--fb-cap", "30000", "--json", *extra]
            start = dt.datetime.now(dt.timezone.utc).isoformat()
            t0 = time.monotonic_ns()
            try:
                p = subprocess.run(argv, capture_output=True, text=True, timeout=120)
                code, stdout, stderr, timeout = p.returncode, p.stdout, p.stderr, False
            except subprocess.TimeoutExpired as e:
                code, stdout, stderr, timeout = None, "", str(e), True
            wall = (time.monotonic_ns() - t0) / 1e9
            try:
                report = json.loads(stdout)
            except Exception:
                report = {"parse_error": True, "stdout": stdout}
            row = {"schema": "genus2-lever-pilot/v1", "nb": nb, "arm": arm,
                   "argv": argv, "started_utc": start, "exit": code,
                   "timed_out": timeout, "external_wall_seconds": wall,
                   "stderr": stderr, "report": report}
            raw.write(json.dumps(row, separators=(",", ":")) + "\n")
            raw.flush()
            if isinstance(report, dict) and "index_calculus" in report:
                ic = report["index_calculus"]
                print(nb, arm, "exit", code, "verified", ic.get("verified"),
                      "Nbits", report.get("group", {}).get("n_bits"),
                      "wall", round(wall, 4), "engine", report.get("seconds_total"),
                      "rows", report.get("relations", {}).get("total"),
                      "ops", ic.get("group_ops"),
                      "LA", report.get("linear_algebra", {}).get("stats", {}).get("mulmods"), flush=True)
            else:
                print(nb, arm, "exit", code, "error", report.get("message"), flush=True)
print(OUT)
