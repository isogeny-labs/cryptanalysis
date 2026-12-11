#!/usr/bin/env python3
"""Check the retained lane evidence without recomputing any mathematics."""
from pathlib import Path
import hashlib
import json

ROOT = Path(__file__).resolve().parent
raw_path = ROOT / "results.json"
replay_path = ROOT / "results-replay.json"
raw_bytes = raw_path.read_bytes()
replay_bytes = replay_path.read_bytes()
raw = json.loads(raw_bytes)
seeds = json.loads((ROOT / "seed_manifest.json").read_text())
expected_seeds = {(s["base_id"], s["lift_index"]): s["child_seed"] for s in seeds["streams"]}

checks = {}
checks["byte_identical_replay"] = raw_bytes == replay_bytes
checks["raw_sha256_matches"] = hashlib.sha256(raw_bytes).hexdigest() == "b094700b35e19a413107e3b025a1e946a2c435e10be58799c8fe15ce1883263f"
checks["six_cells"] = len(raw["cells"]) == 6
checks["all_valid"] = raw["summary"]["all_valid"] is True
checks["held_out_promotion_false"] = raw["summary"]["held_out_promotion"] is False
relations = [relation for cell in raw["cells"] for relation in cell["relations"]]
checks["432_relations"] = len(relations) == 432
checks["all_global_replays"] = all(r["global_chord_replay"] and r["global_flex_replay"] for r in relations)
checks["all_source_replays"] = all(r["source_group_replay"] and r["source_scalar_replay"] for r in relations)
checks["all_line_aliases"] = all(r["source_line_alias"] for r in relations)
checks["all_degree_three_aliases"] = all(r["source_degree_through_three_alias"] for r in relations)
checks["no_rank_beyond_aliases"] = all(not r["adds_rank_beyond_line_conic"] and not r["adds_rank_beyond_degree_through_three"] for r in relations)
checks["no_cell_promotable"] = all(not cell["cost"]["promotable"] for cell in raw["cells"])
checks["lift_total_below_direct"] = all(cell["cost"]["below_direct_total_cost"] for cell in raw["cells"])

planned_ok = True
for cell in raw["cells"]:
    for lift in cell["planned_lifts"]:
        planned_ok &= expected_seeds.get((cell["base_id"], lift["lift_index"])) == lift["child_seed"]
        planned_ok &= len(lift["selected_global_indices"]) == 9
        planned_ok &= len(set(lift["selected_global_indices"])) == 9
        planned_ok &= set(lift["selected_global_indices"]).issubset(set(cell["base_global_indices"]))
        a, b = lift["origin_pair"]
        planned_ok &= a != b and 0 <= a < 9 and 0 <= b < 9
checks["seeded_lifts_match_manifest"] = planned_ok

failed = [name for name, passed in checks.items() if not passed]
out = {"schema": "lane9a.evidence-validation/v1", "checks": checks, "failed": failed, "valid": not failed}
(ROOT / "validation.json").write_text(json.dumps(out, indent=2, sort_keys=True) + "\n")
print(json.dumps(out, indent=2, sort_keys=True))
if failed:
    raise SystemExit(1)
