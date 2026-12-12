#!/usr/bin/env python3
"""Non-arithmetic comparison of baseline and instrumented PKM JSONL rows."""
import json
import sys
from pathlib import Path

FIELDS = ("max_cols", "n_vars", "solving_degree_max", "x_r", "planted_ok", "timed_out")
KEYS = ("kind", "m", "t", "control", "presentation", "target", "target_index", "x_r")


def load(path):
    rows = {}
    with Path(path).open() as handle:
        for line in handle:
            if not line.strip():
                continue
            row = json.loads(line)
            key = tuple(row.get(k) for k in KEYS)
            if key in rows:
                raise ValueError(f"duplicate row key {key}")
            rows[key] = row
    return rows


def main():
    if len(sys.argv) != 4:
        raise SystemExit("usage: compare_pkm.py BASELINE.jsonl INSTRUMENTED.jsonl OUT.json")
    baseline = load(sys.argv[1])
    instrumented = load(sys.argv[2])
    mismatches = []
    for key in sorted(set(baseline) | set(instrumented), key=str):
        left = baseline.get(key)
        right = instrumented.get(key)
        if left is None or right is None:
            mismatches.append({"key": key, "reason": "missing row"})
            continue
        for field in FIELDS:
            if left.get(field) != right.get(field):
                mismatches.append({"key": key, "field": field, "baseline": left.get(field), "instrumented": right.get(field)})
    levels = []
    for key, row in sorted(instrumented.items(), key=str):
        history = row.get("level_max_cols")
        if not isinstance(history, list) or not history:
            levels.append({"key": key, "error": "missing level_max_cols"})
            continue
        global_max = max(int(cols) for _, cols in history)
        if global_max != row.get("max_cols"):
            levels.append({"key": key, "error": "global max differs", "global": row.get("max_cols"), "level_max": global_max})
            continue
        peak_degree, peak_cols = max(history, key=lambda item: int(item[1]))
        levels.append({
            "kind": row.get("kind"), "m": row.get("m"), "t": row.get("t"),
            "control": row.get("control"), "presentation": row.get("presentation"),
            "target": row.get("target"), "target_index": row.get("target_index"), "x_r": row.get("x_r"),
            "peak_degree": peak_degree, "peak_cols": peak_cols,
            "level_max_cols": history,
        })
    result = {
        "schema": "prime-field-relation-lane2-pkm-level-replay/v1",
        "baseline_rows": len(baseline),
        "instrumented_rows": len(instrumented),
        "global_replay_mismatches": mismatches,
        "level_rows": levels,
        "jobs1_verdict": "unchanged_and_unresolved; this is a serial per-level diagnostic only",
    }
    Path(sys.argv[3]).write_text(json.dumps(result, indent=2) + "\n")
    if mismatches or any("error" in row for row in levels):
        raise SystemExit(1)


if __name__ == "__main__":
    main()
