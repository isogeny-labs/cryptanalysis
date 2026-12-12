#!/usr/bin/env python3
"""Validate and summarize the frozen successor rows (analysis glue only)."""
from __future__ import annotations

import hashlib
import json
from collections import defaultdict
from pathlib import Path

HERE = Path(__file__).resolve().parent
RAW = HERE / "raw.jsonl"
REPLAY = HERE / "raw_replay_final.jsonl"


def sha(path: Path) -> str:
    return hashlib.sha256(path.read_bytes()).hexdigest()


def load(path: Path):
    return [json.loads(line) for line in path.read_text().splitlines()]


def main() -> None:
    rows = load(RAW)
    replay_equal = RAW.read_bytes() == REPLAY.read_bytes()
    assert replay_equal
    assert rows[-1]["kind"] == "successor_run_complete"
    assert rows[-1]["controls_valid"] is True
    header = rows[0]
    for key, filename in [
        ("protocol_sha256", "PROTOCOL.md"),
        ("inputs_sha256", "INPUTS.json"),
        ("seed_manifest_sha256", "SEED_MANIFEST.json"),
    ]:
        assert header[key] == sha(HERE / filename)

    exhaustive = [r for r in rows if r.get("kind") == "successor_exhaustive_comparison"]
    assert len(exhaustive) == 2
    assert all(r["controls_valid"] for r in exhaustive)
    assert all(r["generic_circuit_set_equal"] for r in exhaustive)
    assert all(r["direct_truth_set_equal"] for r in exhaustive)

    exhaustive_arms = [r for r in rows if r.get("kind") == "successor_exhaustive_arm"]
    rank = [r for r in rows if r.get("kind") == "successor_affine_rank_prefix"]
    assert len(rank) == 6
    for prefix in (1, 2, 3):
        pair = [r for r in rank if r["prefix"] == prefix]
        assert len(pair) == 2
        assert pair[0]["analysis"]["accepted"] == pair[1]["analysis"]["accepted"]
        assert pair[0]["analysis"]["recovered"] == pair[1]["analysis"]["recovered"]
        if prefix < 3:
            assert not pair[0]["analysis"]["matrix"]["target_unique"]
            assert not pair[1]["analysis"]["matrix"]["target_unique"]
        else:
            assert all(r["analysis"]["accepted"] for r in pair)
            assert all(r["analysis"]["recovered"] == 17 for r in pair)

    natural = [
        r for r in rows
        if r.get("kind") in ("successor_natural_cell", "successor_special_collision_cell")
    ]
    assert len(natural) == 10
    assert all(r["generic_circuit_set_equal"] for r in natural)
    assert all(r["rank_decision_equal"] for r in natural)
    assert all(r["resident_object_gate"] for r in natural)
    assert all(r["exact_miss_probe_gate"] for r in natural)
    assert all(r["exact_miss_charged_work_gate"] for r in natural)

    grouped = defaultdict(list)
    for row in natural:
        if row["kind"] == "successor_natural_cell":
            grouped[row["base_size"]].append(row)
    natural_summary = []
    for base_size in (12, 20, 28):
        cells = grouped[base_size]
        assert len(cells) == 3
        item = {
            "base_size": base_size,
            "cells": len(cells),
            "accepted_cells": sum(
                bool(r["arms"]["circuit_blocked"]["analysis"]["accepted"]) for r in cells
            ),
            "exact_misses": sum(r["exact_misses"] for r in cells),
            "witness_rows": sum(
                r["arms"]["circuit_blocked"]["analysis"]["witness_rows"] for r in cells
            ),
            "generic_probes": sum(r["arms"]["generic_full"]["stats"]["probes"] for r in cells),
            "circuit_probes": sum(r["arms"]["circuit_blocked"]["stats"]["probes"] for r in cells),
            "generic_group_ops": sum(
                r["arms"]["generic_full"]["stats"]["group_ops"] for r in cells
            ),
            "circuit_group_ops": sum(
                r["arms"]["circuit_blocked"]["stats"]["group_ops"] for r in cells
            ),
            "circuit_emissions": sum(
                r["arms"]["circuit_blocked"]["circuit"]["circuit_emissions"] for r in cells
            ),
            "circuit_charged_work": sum(
                r["arms"]["circuit_blocked"]["circuit"]["charged_target_work"] for r in cells
            ),
            "max_block_entries": max(
                r["arms"]["circuit_blocked"]["circuit"]["max_block_entries"] for r in cells
            ),
            "max_resident_entries": max(
                r["largest_resident_entries_including_output_and_rank_bound"] for r in cells
            ),
        }
        natural_summary.append(item)

    special = next(r for r in natural if r["kind"] == "successor_special_collision_cell")
    assert special["arms"]["circuit_blocked"]["analysis"]["accepted"]
    collision = special["arms"]["circuit_blocked"]["analysis"]["special_collision"]
    assert collision["recovered"] == 17
    assert collision["verified_u64"] and collision["verified_biguint"]

    summary = {
        "schema": "lane4.six_term.summary.v1",
        "study_id": header["study_id"],
        "parent_commit": header["parent_commit"],
        "implementation_sha256": sha(Path(__file__).parents[3] / "suite/examples/prime_coordinate_locator_lane4.rs"),
        "raw_sha256": sha(RAW),
        "replay_sha256": sha(REPLAY),
        "replay_byte_identical": replay_equal,
        "controls_valid": True,
        "exhaustive": exhaustive,
        "rank_prefixes": [
            {
                "arm": r["arm"],
                "prefix": r["prefix"],
                "descriptor_rank": r["analysis"]["descriptor_rank"],
                "matrix_rank": r["analysis"]["matrix"]["matrix_rank"],
                "target_unique": r["analysis"]["matrix"]["target_unique"],
                "accepted": r["analysis"]["accepted"],
                "recovered": r["analysis"]["recovered"],
            }
            for r in rank
        ],
        "natural_aggregate": natural_summary,
        "special_collision": collision,
        "all_positive_natural_gates_pass": True,
        "signed_fresh_generated_probe_gate": exhaustive[1]["signed_unscaled_probe_gate"],
        "signed_fresh_generated_work_gate": exhaustive[1]["signed_unscaled_charged_work_gate"],
        "overall_uniform_admission": False,
        "wall_time_claim": False,
        "benchmark_record": False,
        "pcc_standing": "unverified",
    }
    (HERE / "SUMMARY.json").write_text(json.dumps(summary, indent=2) + "\n")

    lines = [
        "# Six-term successor summary",
        "",
        "All rows are `[pcc:unverified]`. Correctness controls pass; uniform admission fails on the fresh signed B8 exact-miss gate.",
        "",
        f"Raw/replay SHA-256: `{summary['raw_sha256']}` (byte-identical replay).",
        "",
        "| fresh exhaustive control | targets | exact misses | candidate witnesses | probe gate | charged-work gate | resident-entry gate |",
        "|---|---:|---:|---:|---|---|---|",
    ]
    for comparison in exhaustive:
        arm = next(
            r for r in exhaustive_arms
            if r["fresh_control"] == comparison["fresh_control"] and r["arm"] == "circuit_blocked"
        )
        lines.append(
            f"| {arm['fresh_control']} | {arm['targets']} | {arm['exact_misses']} | "
            f"{arm['stats']['verified_witnesses']} | {comparison['signed_unscaled_probe_gate']} | "
            f"{comparison['signed_unscaled_charged_work_gate']} | {comparison['resident_object_gate']} |"
        )
    lines += [
        "",
        "F101/B9 has no exact misses, so its signed work gates are vacuous. The generated B8 control has 1,432 exact misses and fails both unscaled signed gates.",
        "",
        "| natural B | cells | accepted | exact misses | witness rows | generic probes | circuit probes | generic group ops | circuit group ops | charged circuit work | max block | max resident entries |",
        "|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|",
    ]
    for item in natural_summary:
        lines.append(
            "| {base_size} | {cells} | {accepted_cells} | {exact_misses} | {witness_rows} | "
            "{generic_probes} | {circuit_probes} | {generic_group_ops} | {circuit_group_ops} | "
            "{circuit_charged_work} | {max_block_entries} | {max_resident_entries} |".format(**item)
        )
    lines += [
        "",
        "The rank prefixes are 1/2/3 descriptor rank, 34/35/36 matrix rank, false/false/true target uniqueness, and false/false/true acceptance; the final recovered scalar is 17 with both arithmetic replays.",
        "",
        f"The fresh special panel found batch {collision['batch_i']}/{collision['batch_j']} residual {collision['residual']} and recovered 17 with both replays.",
        "",
        "No wall-time benchmark, benchrec record, rho comparison, PCC claim, canonical graph update, PR or research push was made.",
    ]
    (HERE / "SUMMARY.md").write_text("\n".join(lines) + "\n")
    print(json.dumps({
        "controls_valid": True,
        "replay_byte_identical": replay_equal,
        "overall_uniform_admission": False,
        "natural_aggregate": natural_summary,
    }, indent=2))


if __name__ == "__main__":
    main()
