#!/usr/bin/env python3
"""Check fresh-receipt shard retention only; mathematical gates stay in Rust."""
from __future__ import annotations

import hashlib
import json
import lzma
import sys
from pathlib import Path


def sha(data: bytes) -> str:
    return hashlib.sha256(data).hexdigest()


def main() -> None:
    if len(sys.argv) != 4:
        raise SystemExit("usage: validate_fresh_evidence.py RAW.json SUMMARY.json OUTPUT.json")
    raw_path, summary_path, output = map(Path, sys.argv[1:])
    raw_bytes = raw_path.read_bytes()
    raw = json.loads(raw_bytes)
    summary_bytes = summary_path.read_bytes()
    summary = json.loads(summary_bytes)
    assert summary["source_receipt_sha256"] == sha(raw_bytes)
    assert summary["summary"] == raw["summary"]
    reconstructed = {
        cell["cell"]: {**cell, "target_runs": [], "replay_records": []}
        for cell in raw["cells"]
    }
    aggregate_cells = None
    construction = {}
    for record in summary["shards"]:
        path = Path(record["path"])
        compressed = path.read_bytes()
        assert len(compressed) == record["bytes"] < 64 * 1024
        assert sha(compressed) == record["sha256"]
        unpacked = lzma.decompress(compressed)
        assert len(unpacked) == record["uncompressed_bytes"]
        assert sha(unpacked) == record["uncompressed_sha256"]
        value = json.loads(unpacked)
        assert value["source_receipt_sha256"] == sha(raw_bytes)
        if "target_runs" in value:
            cell = reconstructed[value["cell"]]
            cell["target_runs"].extend(value["target_runs"])
            cell["replay_records"].extend(value["replay_records"])
        elif "cells" in value:
            aggregate_cells = value["cells"]
        elif value.get("schema") == "lane1.split-graph-fresh-ablation-construction/v1":
            construction[value["cell"]] = value["setup_evidence"]
        else:
            raise AssertionError(f"unknown shard schema in {path}")
    for cell in raw["cells"]:
        restored = reconstructed[cell["cell"]]
        target_order = {
            (run["geometry"], run["target_index"]): index
            for index, run in enumerate(cell["target_runs"])
        }
        restored["target_runs"].sort(key=lambda run: target_order[(run["geometry"], run["target_index"])])
        replay_order = {run["geometry"]: index for index, run in enumerate(cell["replay_records"])}
        restored["replay_records"].sort(key=lambda run: replay_order[run["geometry"]])
        assert restored == cell
    restored_aggregate = []
    for cell in aggregate_cells:
        cell = dict(cell)
        if cell["cell"] in construction:
            cell["setup_evidence"] = construction[cell["cell"]]
        restored_aggregate.append(cell)
    assert restored_aggregate == [
        {key: value for key, value in cell.items() if key != "target_runs"}
        for cell in raw["cells"]
    ]
    validation = {
        "schema": "lane1.fresh-ablation-storage-validation/v1",
        "status": "passed",
        "source_receipt_sha256": sha(raw_bytes),
        "source_receipt_bytes": len(raw_bytes),
        "summary_sha256": sha(summary_bytes),
        "summary_bytes": len(summary_bytes),
        "shard_count": len(summary["shards"]),
        "max_shard_bytes": max(row["bytes"] for row in summary["shards"]),
        "all_shards_below_64_kib": True,
        "target_runs_reconstructed_exactly": True,
        "aggregate_arms_reconstructed_exactly": True,
        "mathematical_guards": raw["summary"],
        "note": "Storage validation only; mathematical and ablation guards were produced by the Rust run. [pcc:unverified]",
    }
    output.write_text(json.dumps(validation, indent=2, sort_keys=True) + "\n")
    print(json.dumps({"status": "passed", "shards": len(summary["shards"]), "validation": str(output)}))


if __name__ == "__main__":
    main()
