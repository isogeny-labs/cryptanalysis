#!/usr/bin/env python3
"""Validate and compact the producer's Rust rows; this is not independent verification."""
from pathlib import Path
import hashlib
import json

ROOT = Path(__file__).resolve().parent


def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


raw_path = ROOT / "results.json"
replay_path = ROOT / "results-replay.json"
raw_bytes = raw_path.read_bytes()
replay_bytes = replay_path.read_bytes()
raw = json.loads(raw_bytes)
assert raw["schema"] == "cheon-lifting.fixed-base/v1"
assert len(raw["cells"]) == 4
assert len(raw["target_controls"]) == 4
assert raw["summary"]["all_valid"] is True
assert raw["summary"]["all_returned_candidates_correct"] is True

cells = []
for row in raw["cells"]:
    summary = row["summary"]
    cost = row["cost"]
    search = row["search"]
    assert summary["all_global_replays"] is True
    assert summary["all_source_replays"] is True
    assert summary["coefficient_mutations_rejected"] is True
    assert summary["off_curve_mutation_rejected"] is True
    assert cost["lift_charged_ops"] == row["setup_ec_ops"] + search["charged_ops"] + cost["source_replay_ops"] + cost["rank_insert_ops"]
    expected_promotable = summary["valid"] and summary["rank_beyond_degree_through_three"] > 0 and cost["below_direct_total_cost"] and cost["below_direct_cost_per_independent_relation"]
    assert cost["promotable"] == expected_promotable
    cells.append({
        "phase": row["phase"], "p": row["p"], "curve_order": row["curve_order"],
        "generator_order": row["generator_order"], "cofactor": row["cofactor"],
        "generator": row["generator"], "base": row["base"], "base_size": len(row["base"]),
        "candidate_cells": search["candidate_cells"],
        "nonsingular_candidates": search["nonsingular_candidates"],
        "two_nontorsion_candidates": search["two_nontorsion_candidates"],
        "certified_global_relations": summary["certified_global_relations"],
        "source_relation_rank": summary["source_relation_rank"],
        "line_rank": row["alias_reference"]["line"]["rank"],
        "line_conic_rank": row["alias_reference"]["line_conic"]["rank"],
        "degree_through_three_rank": row["alias_reference"]["degree_through_three"]["rank"],
        "rank_beyond_line_conic": summary["rank_beyond_line_conic"],
        "rank_beyond_degree_through_three": summary["rank_beyond_degree_through_three"],
        "lift_charged_ops": cost["lift_charged_ops"],
        "direct_line_conic_charged_ops": cost["direct_line_conic_charged_ops"],
        "direct_line_conic_rank": cost["direct_line_conic_rank"],
        "below_direct_total_cost": cost["below_direct_total_cost"],
        "below_direct_cost_per_independent_relation": cost["below_direct_cost_per_independent_relation"],
        "promotable": cost["promotable"], "status": row["status"],
    })

targets = []
for row in raw["target_controls"]:
    assert row["all_returned_candidates_correct"] is True
    assert row["targets"] == row["generator_order"] - 1
    assert len(row["rows"]) == row["targets"]
    targets.append({key: row[key] for key in ["phase", "p", "generator_order", "targets", "recovered", "all_recovered", "all_returned_candidates_correct"]})

held = [row for row in cells if row["phase"] == "held_out"]
held_targets = [row for row in targets if row["phase"] == "held_out"]
expected_promotion = all(row["promotable"] for row in held) and all(row["all_recovered"] for row in held_targets)
assert raw["summary"]["held_out_promotion"] == expected_promotion
summary = {
    "schema": "cheon-lifting.compact-evidence/v1",
    "study_id": raw["study_id"],
    "standing": "[pcc:unverified]",
    "producer_side_validation": True,
    "independent_verification": False,
    "raw_sha256": digest(raw_path),
    "replay_sha256": digest(replay_path),
    "replay_byte_identical": raw_bytes == replay_bytes,
    "summary": raw["summary"],
    "cells": cells,
    "target_controls": targets,
    "scope": raw["scope"],
}
(ROOT / "summary.json").write_text(json.dumps(summary, indent=2) + "\n")
validation = {
    "schema": "cheon-lifting.producer-validation/v1",
    "valid": True,
    "independent": False,
    "standing": "[pcc:unverified]",
    "checks": ["schema and four cells", "all global/source/mutation controls", "charged-total identities", "per-cell promotion conjunction", "all-scalar target counts and returned-candidate correctness", "global promotion conjunction", "byte replay comparison"],
    "raw_sha256": summary["raw_sha256"],
    "replay_sha256": summary["replay_sha256"],
    "replay_byte_identical": summary["replay_byte_identical"],
}
(ROOT / "validation.json").write_text(json.dumps(validation, indent=2) + "\n")
print(json.dumps({"valid": True, "replay_byte_identical": summary["replay_byte_identical"], "held_out_promotion": raw["summary"]["held_out_promotion"], "cells": cells, "targets": targets}, indent=2))
