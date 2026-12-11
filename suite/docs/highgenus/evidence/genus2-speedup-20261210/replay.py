#!/usr/bin/env python3
"""Replay the frozen 24/28-bit r0 baseline/candidate pairs semantically."""
import argparse
import datetime as dt
import hashlib
import json
from pathlib import Path
import subprocess

TIME_KEYS = ("seconds", "wall", "elapsed", "duration")


def scrub(value):
    if isinstance(value, dict):
        return {
            k: scrub(v) for k, v in value.items()
            if not any(token in k.lower() for token in TIME_KEYS)
            and k not in {"git_commit", "git_dirty", "field_ops", "fast_places", "restart_comb", "c_j"}
            and "group_ops" not in k.lower()
        }
    if isinstance(value, list):
        return [scrub(v) for v in value]
    return value


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("raw", type=Path)
    ap.add_argument("--out", type=Path, required=True)
    args = ap.parse_args()
    rows = [json.loads(line) for line in args.raw.read_text().splitlines()]
    results = []
    cases = [(24, rows), (28, rows)]
    for nbits, source in cases:
      for arm in ("baseline", "candidate"):
        original = next(r for r in source if r["requested_nbits"] == nbits and r["replicate"] == "r0" and r["repetition"] == 0 and r["arm"] == arm)
        proc = subprocess.run(original["argv"], capture_output=True, text=True, timeout=300)
        try:
            report = json.loads(proc.stdout)
        except Exception as e:
            report = {"parse_error": str(e), "stdout": proc.stdout}
        expected = scrub(original["report"])
        actual = scrub(report)
        results.append({
            "requested_nbits": nbits,
            "arm": arm,
            "argv": original["argv"],
            "exit": proc.returncode,
            "stderr": proc.stderr,
            "semantic_match": actual == expected,
            "verified": isinstance(report, dict) and report.get("index_calculus", {}).get("verified") is True,
            "expected_semantic_sha256": hashlib.sha256(json.dumps(expected, sort_keys=True).encode()).hexdigest(),
            "actual_semantic_sha256": hashlib.sha256(json.dumps(actual, sort_keys=True).encode()).hexdigest(),
        })
    doc = {
        "schema": "genus2-walk-fast-comb-replay/v1",
        "at_utc": dt.datetime.now(dt.timezone.utc).isoformat(),
        "timing_comparison": "excluded by pre-registration; semantic reports and deterministic counts must match",
        "results": results,
        "all_match": all(r["semantic_match"] and r["verified"] and r["exit"] == 0 for r in results),
        "pcc": "unverified",
    }
    args.out.write_text(json.dumps(doc, indent=2) + "\n")
    print(json.dumps(doc, indent=2))
    if not doc["all_match"]:
        raise SystemExit(2)


if __name__ == "__main__":
    main()
