#!/usr/bin/env python3
"""Frozen scheduler/receipt writer for the Track 26 replay.

All elliptic-curve arithmetic is in the pinned C binaries. This script only
schedules existing executables, enforces resources, and validates emitted JSON.
"""
from __future__ import annotations

import argparse
import hashlib
import json
import os
from pathlib import Path
import resource
import signal
import subprocess
import time

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]
BUILD = Path("/tmp/opencode/track26-two-lp-replay-build")
ORIGINAL = BUILD / "track26_original"
REPLAY = BUILD / "track26_replay"
PANEL = HERE / "public_targets.jsonl"
MANIFEST = HERE / "seed_manifest.json"
ARMS = ["rho", "0lp", "1lp", "2lp", "embed2lp"]
CGROUP = Path("/sys/fs/cgroup/user.slice/user-1000.slice/session-5.scope")


def sha256(path: Path) -> str | None:
    if not path.is_file():
        return None
    h = hashlib.sha256()
    with path.open("rb") as f:
        for chunk in iter(lambda: f.read(1 << 20), b""):
            h.update(chunk)
    return h.hexdigest()


def cgroup_state() -> dict:
    out = {}
    for name in ["cpu.stat", "memory.events", "memory.peak"]:
        path = CGROUP / name
        if path.is_file():
            out[name] = path.read_text()
    return out


def child_setup() -> None:
    os.sched_setaffinity(0, set(range(12)))
    limit = 12 * 1024**3
    resource.setrlimit(resource.RLIMIT_AS, (limit, limit))


def parse_time(path: Path) -> dict:
    if not path.is_file():
        return {}
    out = {}
    for line in path.read_text(errors="replace").splitlines():
        if ": " not in line:
            continue
        key, value = line.strip().split(": ", 1)
        out[key.strip()] = value.strip()
    return out


def load_panel() -> dict[tuple[int, int], dict]:
    rows = [json.loads(line) for line in PANEL.read_text().splitlines() if line.strip()]
    return {(r["curve_index"], r["target_index"]): r for r in rows}


def validate_rows(output: Path, stage: str, curve_index: int | None,
                  panel: dict[tuple[int, int], dict]) -> dict:
    if not output.is_file():
        return {"valid": False, "reason": "missing output", "rows": 0}
    try:
        rows = [json.loads(line) for line in output.read_text().splitlines() if line.strip()]
    except (ValueError, UnicodeDecodeError) as exc:
        return {"valid": False, "reason": f"JSON parse: {exc}", "rows": 0}
    if stage == "historical-r0":
        engines = {}
        for row in rows:
            engines[row.get("engine", "missing")] = engines.get(row.get("engine", "missing"), 0) + 1
        valid = len(rows) == 88 and all(int(r.get("verified_targets", 0)) > 0 for r in rows)
        return {"valid": valid, "rows": len(rows), "engines": engines,
                "verification_scope": "original embedded assertions only; coordinates/scalars absent"}
    applicable = [r for r in rows if r.get("status") != "not_applicable"]
    skips = [r for r in rows if r.get("status") == "not_applicable"]
    reasons = []
    if skips:
        if len(rows) != 1:
            reasons.append("applicability skip mixed with other rows")
    elif len(rows) != 5:
        reasons.append(f"expected five target rows, got {len(rows)}")
    for row in applicable:
        key = (curve_index, row.get("target_index"))
        public = panel.get(key)
        if public is None:
            reasons.append(f"unknown target {key}")
            continue
        if row.get("curve_index") != curve_index:
            reasons.append("wrong curve index")
        if row.get("x") != public["x"] or row.get("y") != public["y"]:
            reasons.append(f"target coordinate mismatch at {key}")
        if row.get("verified") is not True:
            reasons.append(f"unverified/failed target at {key}")
        if row.get("status") != "completed":
            reasons.append(f"non-completed target at {key}")
    return {"valid": not reasons, "rows": len(rows), "completed": len(applicable),
            "not_applicable": len(skips), "reasons": reasons,
            "verification_scope": "coordinate-only [x]G=Q asserted by C solver; evaluator scalar comparison deferred to analysis"}


def run_cell(stage: str, cell_id: str, command: list[str], output: Path,
             timeout_s: int, curve_index: int | None, panel: dict,
             stdout_path: Path | None = None) -> dict:
    directory = HERE / "raw" / stage / cell_id
    directory.mkdir(parents=True, exist_ok=True)
    receipt_path = directory / "receipt.json"
    if receipt_path.exists() or output.exists():
        raise SystemExit(f"refusing to overwrite existing cell: {directory}")
    stderr_path = directory / "stderr.log"
    time_path = directory / "time.txt"
    if stdout_path is None:
        stdout_path = output
    started = time.strftime("%Y-%m-%dT%H:%M:%SZ", time.gmtime())
    before = cgroup_state()
    t0 = time.monotonic()
    timed_out = False
    with stdout_path.open("wb") as stdout_fp, stderr_path.open("wb") as stderr_fp:
        wrapped = ["/usr/bin/time", "-v", "-o", str(time_path), *command]
        proc = subprocess.Popen(wrapped, cwd=ROOT, stdout=stdout_fp, stderr=stderr_fp,
                                start_new_session=True, preexec_fn=child_setup)
        try:
            returncode = proc.wait(timeout=timeout_s)
        except subprocess.TimeoutExpired:
            timed_out = True
            os.killpg(proc.pid, signal.SIGKILL)
            returncode = proc.wait()
    wall_s = time.monotonic() - t0
    after = cgroup_state()
    validation = validate_rows(output, stage, curve_index, panel)
    receipt = {
        "schema": "track26-cell-receipt/v1",
        "stage": stage,
        "cell_id": cell_id,
        "curve_index": curve_index,
        "command": command,
        "wrapped_command": ["/usr/bin/time", "-v", "-o", str(time_path), *command],
        "cwd": str(ROOT),
        "started_utc": started,
        "wall_s": wall_s,
        "returncode": returncode,
        "timed_out": timed_out,
        "timeout_s": timeout_s,
        "affinity": "0-11",
        "worker_cap": 12,
        "address_space_bytes": 12 * 1024**3,
        "cgroup_before": before,
        "cgroup_after": after,
        "output": str(output.relative_to(ROOT)),
        "output_sha256": sha256(output),
        "stdout_path": str(stdout_path.relative_to(ROOT)),
        "stdout_sha256": sha256(stdout_path),
        "stderr_sha256": sha256(stderr_path),
        "time_receipt_sha256": sha256(time_path),
        "time": parse_time(time_path),
        "validation": validation,
        "source_sha256": sha256(HERE / "src/track26_replay.c"),
        "panel_sha256": sha256(PANEL),
        "seed_manifest_sha256": sha256(MANIFEST),
        "original_binary_sha256": sha256(ORIGINAL),
        "replay_binary_sha256": sha256(REPLAY),
        "rho_library_sha256": sha256(BUILD / "libcryptanalysis.a"),
        "isolation": "L0 shared host; affinity only; no reserved cores",
        "pcc_standing": "unverified",
    }
    receipt["success"] = returncode == 0 and not timed_out and validation["valid"]
    receipt_path.write_text(json.dumps(receipt, indent=2, sort_keys=True) + "\n")
    print(json.dumps({"stage": stage, "cell": cell_id, "success": receipt["success"],
                      "returncode": returncode, "wall_s": round(wall_s, 3),
                      "rows": validation.get("rows")}), flush=True)
    return receipt


def curves_from_manifest() -> list[str]:
    manifest = json.loads(MANIFEST.read_text())
    seen = []
    for row in manifest["target_streams"]:
        if row["curve"] not in seen:
            seen.append(row["curve"])
    assert len(seen) == 26
    return seen


def main() -> None:
    parser = argparse.ArgumentParser()
    parser.add_argument("--stage", choices=["historical-r0", "fresh-r0", "replay-r1"], required=True)
    args = parser.parse_args()
    panel = load_panel()
    curves = curves_from_manifest()
    receipts = []
    if args.stage == "historical-r0":
        output = HERE / "raw" / args.stage / "original" / "track26_original.jsonl"
        receipts.append(run_cell(args.stage, "original",
                                 [str(ORIGINAL), str(output), "42"], output,
                                 3600, None, panel,
                                 stdout_path=HERE / "raw" / args.stage / "original" / "stdout.log"))
    elif args.stage == "fresh-r0":
        for ci, curve in enumerate(curves):
            order = ARMS if ci % 2 == 0 else list(reversed(ARMS))
            for arm in order:
                output = HERE / "raw" / args.stage / f"{curve}/{arm}.jsonl"
                receipts.append(run_cell(args.stage, f"{curve}/{arm}",
                                         [str(REPLAY), "run", arm, str(ci), str(PANEL), args.stage],
                                         output, 300, ci, panel))
                if curve == "nist_a3_L30" and arm in {"2lp", "rho"}:
                    aa_stage = "aa-r1"
                    aa_output = HERE / "raw" / aa_stage / f"{curve}/{arm}.jsonl"
                    receipts.append(run_cell(aa_stage, f"{curve}/{arm}",
                                             [str(REPLAY), "run", arm, str(ci), str(PANEL), aa_stage],
                                             aa_output, 300, ci, panel))
    else:
        ci = curves.index("nist_a3_L30")
        for arm in ["0lp", "1lp", "2lp", "embed2lp", "rho"]:
            output = HERE / "raw" / args.stage / f"{curves[ci]}/{arm}.jsonl"
            receipts.append(run_cell(args.stage, f"{curves[ci]}/{arm}",
                                     [str(REPLAY), "run", arm, str(ci), str(PANEL), args.stage],
                                     output, 300, ci, panel))
    summary = {
        "schema": "track26-stage-summary/v1",
        "stage": args.stage,
        "cells": len(receipts),
        "successful_cells": sum(r["success"] for r in receipts),
        "failed_cells": [r["cell_id"] for r in receipts if not r["success"]],
        "receipts": [str((HERE / "raw" / r["stage"] / r["cell_id"] / "receipt.json").relative_to(ROOT))
                     for r in receipts],
        "pcc_standing": "unverified",
    }
    summary_path = HERE / "raw" / args.stage / "summary.json"
    if summary_path.exists():
        raise SystemExit(f"refusing to overwrite {summary_path}")
    summary_path.write_text(json.dumps(summary, indent=2, sort_keys=True) + "\n")
    print(json.dumps(summary), flush=True)
    raise SystemExit(0 if not summary["failed_cells"] else 1)


if __name__ == "__main__":
    main()
