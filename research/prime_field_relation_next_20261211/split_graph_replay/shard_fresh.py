#!/usr/bin/env python3
"""Losslessly shard the Rust fresh-ablation receipt; no mathematical computation."""
from __future__ import annotations

import hashlib
import json
import lzma
import sys
from pathlib import Path

LIMIT = 64 * 1024


def canonical(value) -> bytes:
    return json.dumps(value, sort_keys=True, separators=(",", ":")).encode()


def sha(data: bytes) -> str:
    return hashlib.sha256(data).hexdigest()


def write_shard(directory: Path, stem: str, value: dict, metadata: dict) -> dict:
    raw = canonical(value)
    compressed = lzma.compress(raw, format=lzma.FORMAT_XZ, preset=6)
    if len(compressed) >= LIMIT:
        raise ValueError(f"shard {stem} is {len(compressed)} bytes")
    path = directory / f"{stem}.json.xz"
    path.write_bytes(compressed)
    return {
        **metadata,
        "path": str(path.relative_to(Path.cwd())) if path.is_relative_to(Path.cwd()) else str(path),
        "sha256": sha(compressed),
        "bytes": len(compressed),
        "uncompressed_sha256": sha(raw),
        "uncompressed_bytes": len(raw),
    }


def main() -> None:
    if len(sys.argv) != 3:
        raise SystemExit("usage: shard_fresh.py FRESH_RAW.json OUTPUT_SUMMARY.json")
    source = Path(sys.argv[1]).resolve()
    summary_path = Path(sys.argv[2]).resolve()
    directory = summary_path.parent / f"{summary_path.stem}-evidence"
    directory.mkdir(exist_ok=True)
    source_bytes = source.read_bytes()
    data = json.loads(source_bytes)
    if data["schema"] != "lane1.split-graph-fresh-ablation-results/v1":
        raise ValueError("not a fresh-ablation receipt")
    shards = []
    for cell in data["cells"]:
        runs = cell.get("target_runs", [])
        for geometry in sorted({run["geometry"] for run in runs}):
            geometry_runs = [run for run in runs if run["geometry"] == geometry]
            replay = [row for row in cell.get("replay_records", []) if row["geometry"] == geometry]
            chunk_size = 8
            chunk = 0
            while chunk * chunk_size < len(geometry_runs) or (chunk == 0 and not geometry_runs):
                selected = geometry_runs[chunk * chunk_size : (chunk + 1) * chunk_size]
                value = {
                    "schema": "lane1.split-graph-fresh-ablation-shard/v1",
                    "source_receipt_sha256": sha(source_bytes),
                    "cell": cell["cell"],
                    "geometry": geometry,
                    "target_runs": selected,
                    "replay_records": replay if chunk == 0 else [],
                }
                try:
                    record = write_shard(
                        directory,
                        f"{cell['cell']}-{geometry}-{chunk:03d}",
                        value,
                        {
                            "cell": cell["cell"],
                            "geometry": geometry,
                            "chunk": chunk,
                            "target_run_count": len(selected),
                            "first_target_index": selected[0]["target_index"] if selected else None,
                        },
                    )
                except ValueError:
                    if chunk_size == 1:
                        raise
                    chunk_size //= 2
                    chunk = 0
                    continue
                shards.append(record)
                chunk += 1
    aggregate_cells = []
    for cell in data["cells"]:
        aggregate_cell = {key: value for key, value in cell.items() if key != "target_runs"}
        evidence = aggregate_cell.get("setup_evidence")
        if isinstance(evidence, dict) and "graph_attempt_log" in evidence:
            construction = {
                "schema": "lane1.split-graph-fresh-ablation-construction/v1",
                "source_receipt_sha256": sha(source_bytes),
                "cell": cell["cell"],
                "setup_evidence": evidence,
            }
            shards.append(write_shard(directory, f"{cell['cell']}-construction", construction, {"cell": cell["cell"], "kind": "construction_journal"}))
            aggregate_cell["setup_evidence"] = {key: value for key, value in evidence.items() if key != "graph_attempt_log"}
        aggregate_cells.append(aggregate_cell)
    aggregate = {
        "schema": "lane1.split-graph-fresh-ablation-aggregate/v1",
        "source_receipt_sha256": sha(source_bytes),
        "cells": aggregate_cells,
    }
    shards.append(write_shard(directory, "aggregate-arms", aggregate, {"kind": "aggregate_arms_and_replays"}))
    summary = {
        "schema": "lane1.split-graph-fresh-ablation-index/v1",
        "source_receipt_sha256": sha(source_bytes),
        "source_receipt_bytes": len(source_bytes),
        "protocol_sha256": data["protocol_sha256"],
        "seed_manifest_sha256": data["seed_manifest_sha256"],
        "predictions_sha256": data["predictions_sha256"],
        "summand_count": 2,
        "higher_arity": data["higher_arity"],
        "degree_preserving_sign_products_formed": False,
        "summary": data["summary"],
        "cells": [
            {
                key: value
                for key, value in cell.items()
                if key in {"cell", "role", "curve", "target_count", "target_run_count", "generated_systems_sha256", "setup_evidence", "comparisons"}
            }
            for cell in data["cells"]
        ],
        "shards": shards,
        "raw_retention": "deterministic xz JSON shards below 64 KiB; no S3 availability claimed",
    }
    for cell in summary["cells"]:
        if "setup_evidence" in cell:
            cell["setup_evidence"].pop("graph_attempt_log", None)
    encoded = json.dumps(summary, indent=2, sort_keys=True).encode() + b"\n"
    if len(encoded) >= LIMIT:
        raise SystemExit(f"summary is {len(encoded)} bytes, above the in-Git limit")
    summary_path.write_bytes(encoded)
    print(json.dumps({"summary": str(summary_path), "shards": len(shards), "max_shard_bytes": max(row["bytes"] for row in shards), "summary_bytes": len(encoded)}))


if __name__ == "__main__":
    main()
