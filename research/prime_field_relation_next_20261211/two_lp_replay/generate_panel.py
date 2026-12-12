#!/usr/bin/env python3
"""Generate the frozen public target panel through the C evaluator only."""
from __future__ import annotations

import hashlib
import json
import os
from pathlib import Path
import subprocess

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]
BINARY = Path("/tmp/opencode/track26-two-lp-replay-build/track26_replay")
MANIFEST = HERE / "seed_manifest.json"
PUBLIC = HERE / "public_targets.jsonl"
EVALUATOR_DIR = Path(os.environ.get(
    "TRACK26_EVALUATOR_DIR", "/tmp/opencode/track26-two-lp-replay-evaluator"))


def sha256(path: Path) -> str:
    return hashlib.sha256(path.read_bytes()).hexdigest()


def main() -> None:
    manifest = json.loads(MANIFEST.read_text())
    target_streams = manifest["target_streams"]
    rho_streams = {r["stream_id"]: r for r in manifest["rho_walk_streams"]}
    EVALUATOR_DIR.mkdir(parents=True, exist_ok=True)
    private = EVALUATOR_DIR / "scalar_witnesses.jsonl"
    public_rows = []
    private_rows = []
    for t in target_streams:
        r = rho_streams["rho-walk/" + t["stream_id"].removeprefix("target/")]
        cmd = [
            str(BINARY), "make-target", str(t["curve_index"]),
            str(t["target_index"]), t["derived_seed_hex"], r["derived_seed_hex"],
        ]
        proc = subprocess.run(cmd, text=True, capture_output=True, timeout=30, check=False)
        if proc.returncode != 0:
            raise SystemExit(f"fixture generation failed: {cmd}: {proc.returncode}: {proc.stderr}")
        public = json.loads(proc.stdout)
        witness = json.loads(proc.stderr)
        assert public["curve_index"] == t["curve_index"]
        assert public["target_index"] == t["target_index"]
        assert witness["curve_index"] == t["curve_index"]
        assert witness["target_index"] == t["target_index"]
        assert witness["target_seed"] == t["derived_seed_hex"]
        assert set(public) == {"curve_index", "target_index", "x", "y", "rho_seed"}
        public_rows.append(public)
        private_rows.append(witness)
    assert len(public_rows) == 130
    assert len({(r["curve_index"], r["target_index"]) for r in public_rows}) == 130
    PUBLIC.write_text("".join(json.dumps(r, separators=(",", ":")) + "\n" for r in public_rows))
    private.write_text("".join(json.dumps(r, separators=(",", ":")) + "\n" for r in private_rows))
    os.chmod(private, 0o600)
    metadata = {
        "schema": "track26-public-target-panel/v1",
        "seed_manifest": "seed_manifest.json",
        "seed_manifest_sha256": sha256(MANIFEST),
        "public_targets": "public_targets.jsonl",
        "public_targets_sha256": sha256(PUBLIC),
        "curve_count": 26,
        "targets_per_curve": 5,
        "target_count": len(public_rows),
        "solver_input_rule": "coordinates only; no scalar or target-generation seed appears in public rows",
        "evaluator_private_path": str(private),
        "evaluator_private_sha256": sha256(private),
        "evaluator_binary_sha256": sha256(BINARY),
        "fixture_checks": "C evaluator checked on-curve, [n]Q=O, and Q=[d]G by construction for all 130 targets",
        "pcc_standing": "unverified",
    }
    (HERE / "PANEL.json").write_text(json.dumps(metadata, indent=2, sort_keys=True) + "\n")
    print(json.dumps({"public_targets": len(public_rows), "sha256": sha256(PUBLIC),
                      "evaluator_private": str(private)}))


if __name__ == "__main__":
    main()
