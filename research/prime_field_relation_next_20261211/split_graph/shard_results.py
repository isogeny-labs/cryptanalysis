#!/usr/bin/env python3
"""Serialize a degree-preserving lane-1 receipt into deterministic <64 KiB shards.

This is storage glue only. It does not compute roots, witnesses, ranks, costs, or
any other mathematical quantity. All values come from the Rust-produced receipt.
"""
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


def write_shard(directory: Path, stem: str, value: dict, metadata: dict):
    raw = canonical(value)
    compressed = lzma.compress(raw, format=lzma.FORMAT_XZ, preset=6)
    if len(compressed) >= LIMIT:
        raise ValueError(f"shard {stem} is {len(compressed)} bytes; split it further")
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
        raise SystemExit("usage: shard_results.py RAW_RESULTS.json OUTPUT_SUMMARY.json")
    source = Path(sys.argv[1]).resolve()
    summary_path = Path(sys.argv[2]).resolve()
    lane = summary_path.parent
    directory = lane / f"{summary_path.stem}-evidence"
    directory.mkdir(exist_ok=True)
    source_bytes = source.read_bytes()
    data = json.loads(source_bytes)
    shards = []
    for cell in data["cells"]:
        cell_id = cell["cell"]
        runs = cell.get("target_runs", [])
        geometries = sorted({run["geometry"] for run in runs})
        for geometry in geometries:
            geometry_runs = [run for run in runs if run["geometry"] == geometry]
            replay = [r for r in cell.get("replay_records", []) if r["geometry"] == geometry]
            chunk_size = 16
            chunk = 0
            while chunk * chunk_size < len(geometry_runs) or (chunk == 0 and not geometry_runs):
                start = chunk * chunk_size
                selected = geometry_runs[start : start + chunk_size]
                value = {
                    "schema": "lane1.split-graph-degree-preserving-evidence-shard/v1",
                    "source_receipt_sha256": sha(source_bytes),
                    "cell": cell_id,
                    "geometry": geometry,
                    "target_runs": selected,
                    "replay_records": replay if chunk == 0 else [],
                }
                stem = f"{cell_id}-{geometry}-{chunk:03d}"
                try:
                    record = write_shard(
                        directory,
                        stem,
                        value,
                        {
                            "cell": cell_id,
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
    cap_value = {
        "schema": "lane1.split-graph-historical-cap-shard/v1",
        "source_receipt_sha256": sha(source_bytes),
        "historical_extraction_caps": data["historical_extraction_caps"],
    }
    shards.append(write_shard(directory, "historical-caps", cap_value, {"historical_cap_count": 26}))
    aggregate_value = {
        "schema": "lane1.split-graph-aggregate-shard/v1",
        "source_receipt_sha256": sha(source_bytes),
        "cells": [
            {key: value for key, value in cell.items() if key != "target_runs"}
            for cell in data["cells"]
        ],
        "historical_cap_statuses": data["historical_extraction_caps"],
    }
    shards.append(write_shard(directory, "aggregate-arms", aggregate_value, {"kind": "aggregate_arms_and_cap_details"}))
    summary = {
        "schema": "lane1.split-graph-degree-preserving-evidence-index/v1",
        "source_receipt_sha256": sha(source_bytes),
        "protocol_sha256": data["protocol_sha256"],
        "seed_manifest_sha256": data["seed_manifest_sha256"],
        "input_manifest_sha256": data["input_manifest_sha256"],
        "source_archive_sha256": data["source_archive_sha256"],
        "summand_count": data["summand_count"],
        "higher_arity": data["higher_arity"],
        "coordinate_cube_enumeration": data["coordinate_cube_enumeration"],
        "pair_table_recovery": data["pair_table_recovery"],
        "degree_preserving_sign_products_formed": data["degree_preserving_sign_products_formed"],
        "predictions_sha256": data["predictions_sha256"],
        "summary": data["summary"],
        "cells": [
            {
                key: value
                for key, value in cell.items()
                if key in {"cell", "role", "target_count", "setup_evidence", "comparisons"}
            }
            for cell in data["cells"]
        ],
        "historical_cap_statuses": [
            {key: cap[key] for key in ["cell", "id", "lane1_status"]}
            for cap in data["historical_extraction_caps"]
        ],
        "shards": shards,
        "raw_retention": "deterministic xz-compressed JSON shards, each below 64 KiB; no S3 availability claimed",
    }
    encoded = json.dumps(summary, indent=2, sort_keys=True).encode() + b"\n"
    if len(encoded) >= LIMIT:
        raise SystemExit(f"summary is {len(encoded)} bytes, above the in-Git shard policy")
    summary_path.write_bytes(encoded)
    print(json.dumps({"summary": str(summary_path), "shards": len(shards), "max_shard_bytes": max(s["bytes"] for s in shards), "summary_bytes": len(encoded)}))


if __name__ == "__main__":
    main()
