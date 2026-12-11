#!/usr/bin/env python3
"""Structural and mathematical validation of the genus-2 walk campaign."""
import argparse
import hashlib
import json
from pathlib import Path


def sha256(path):
    return hashlib.sha256(Path(path).read_bytes()).hexdigest()


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--raw", type=Path, required=True)
    ap.add_argument("--summary", type=Path, required=True)
    ap.add_argument("--replay", type=Path, required=True)
    ap.add_argument("--out", type=Path, required=True)
    args = ap.parse_args()
    rows = [json.loads(line) for line in args.raw.read_text().splitlines()]
    summary = json.loads(args.summary.read_text())
    replay = json.loads(args.replay.read_text())
    checks = []

    def check(name, ok, detail):
        checks.append({"name": name, "pass": bool(ok), "detail": detail})

    keys = [(r["requested_nbits"], r["replicate"], r["repetition"], r["arm"]) for r in rows]
    check("rows_120", len(rows) == 120, len(rows))
    check("unique_cells", len(set(keys)) == 120, len(set(keys)))
    check("exit_zero", all(r["exit"] == 0 and not r["timed_out"] for r in rows), "120 processes")
    check("logs_verified", all(r["report"]["index_calculus"]["verified"] is True and r["report"]["index_calculus"]["matches_planted"] is True for r in rows), "120 planted matches")
    paired = True
    deterministic = True
    flags = True
    fewer_ops = True
    for nb in (16, 20, 24, 28):
        for rep in ("r0", "r1", "r2"):
            cell = {}
            for arm in ("baseline", "candidate"):
                rs = [r for r in rows if r["requested_nbits"] == nb and r["replicate"] == rep and r["arm"] == arm]
                cell[arm] = rs
                if len(rs) != 5:
                    deterministic = False
                    continue
                reports = [r["report"] for r in rs]
                for path in (("group", "n"), ("relations", "total"), ("linear_algebra", "rounds")):
                    deterministic &= len({r[path[0]][path[1]] for r in reports}) == 1
                deterministic &= len({r["linear_algebra"]["stats"]["mulmods"] for r in reports}) == 1
                for r in reports:
                    rel = r["report"]["relations"]
                    flags &= rel["fast_places"] is (arm == "candidate")
                    flags &= rel["restart_comb"] == (8 if arm == "candidate" else 0)
            if all(len(cell[a]) == 5 for a in ("baseline", "candidate")):
                b, c = cell["baseline"][0]["report"], cell["candidate"][0]["report"]
                paired &= b["group"]["n"] == c["group"]["n"]
                paired &= b["instance"] == c["instance"]
                paired &= b["shape"] == c["shape"]
                paired &= b["index_calculus"]["recovered"] == c["index_calculus"]["recovered"]
                paired &= b["linear_algebra"]["stats"] == c["linear_algebra"]["stats"]
                fewer_ops &= c["index_calculus"]["group_ops"] < b["index_calculus"]["group_ops"]
    check("paired_instances_and_logs", paired, "same N, instance, curve, recovered log and LA stats")
    check("deterministic_counts", deterministic, "five repetitions per cell")
    check("arm_flags", flags, "baseline fast=false/comb=0; candidate fast=true/comb=8")
    check("candidate_group_ops", fewer_ops, "candidate fewer IC group operations in all 12 cells")
    check("summary_gate", summary.get("all_verified") is True and summary.get("raw_runs") == 120, summary.get("all_verified"))
    check("semantic_replays", replay.get("all_match") is True and len(replay.get("results", [])) == 4, "24/28-bit baseline/candidate pairs")
    doc = {
        "schema": "genus2-walk-fast-comb-validation/v1",
        "all_pass": all(c["pass"] for c in checks),
        "checks": checks,
        "pins": {"raw_sha256": sha256(args.raw), "summary_sha256": sha256(args.summary), "replay_sha256": sha256(args.replay)},
        "standing": "producer structural validation; not independent PCC verification",
        "pcc": "unverified",
    }
    args.out.write_text(json.dumps(doc, indent=2) + "\n")
    print(json.dumps(doc, indent=2))
    if not doc["all_pass"]:
        raise SystemExit(2)


if __name__ == "__main__":
    main()
