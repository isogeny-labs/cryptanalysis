#!/usr/bin/env python3
"""Row analysis only; all mathematical decoder outputs come from Rust."""
import json
from pathlib import Path

ROOT = Path(__file__).resolve().parent
DATA = json.loads((ROOT / "evidence/main/results.json").read_text())
COST_KEYS = [
    "adds", "muls", "inversions", "subset_unrank_steps", "schedule_gcd_steps",
    "degenerate_solves", "rref_calls", "prng_blake3_blocks", "prng_uniform_draws",
    "list_insertions", "list_probes", "collision_candidates", "pivot_reuse_events",
]


def work(outcome):
    return sum(outcome["cost"][key] for key in COST_KEYS)


def field(outcome):
    cost = outcome["cost"]
    return cost["adds"] + cost["muls"] + cost["inversions"]


def negative_summary(decoder):
    rows = []
    for case in DATA["cases"]:
        for target in case["targets"]:
            outcome = target[decoder]
            if outcome is None:
                continue
            ratio = work(outcome) / work(target["pqnd"])
            if ratio >= 1:
                rows.append({
                    "case_id": case["case_id"], "target_id": target["target_id"],
                    "candidate_w": work(outcome), "pqnd_w": work(target["pqnd"]),
                    "ratio": ratio,
                })
    return {
        "count": len(rows), "total": 576,
        "minimum_ratio": min((r["ratio"] for r in rows), default=None),
        "maximum_ratio": max((r["ratio"] for r in rows), default=None),
        "largest_five": sorted(rows, key=lambda r: r["ratio"], reverse=True)[:5],
    }


summaries = []
for item in DATA["summaries"]:
    if item["decoder"] not in {"pqnd_gray_fresh", "pqnd_pivot_reuse", "projective_stern"}:
        continue
    summaries.append(item)

fallbacks = []
for case in DATA["cases"]:
    for target in case["targets"]:
        outcome = target["projective_stern"]
        if outcome["stern_fallback_used"]:
            fallbacks.append({
                "case_id": case["case_id"], "target_id": target["target_id"],
                "information_sets": outcome["information_sets_visited"],
                "w": work(outcome), "pqnd_w": work(target["pqnd"]),
                "w_to_pqnd": work(outcome) / work(target["pqnd"]),
            })

alerts = {}
for decoder in ["pqnd_pivot_reuse", "projective_stern"]:
    for cell in ["k2B24", "k3B24", "k4B18"]:
        pair = {
            s["arm"]: s for s in DATA["summaries"]
            if s["cell_id"] == cell and s["decoder"] == decoder
        }
        ratio = pair["jet"]["median_case_w_to_pqnd"] / pair["random"]["median_case_w_to_pqnd"]
        alerts[f"{decoder}/{cell}"] = {
            "jet_over_random_median_normalized_w": ratio,
            "outside_alert_band": not (2 / 3 <= ratio <= 3 / 2),
        }

reuse_vs_gray = {}
for cell in sorted({s["cell_id"] for s in summaries}):
    for arm in ["jet", "random"]:
        pair = {
            s["decoder"]: s for s in DATA["summaries"]
            if s["cell_id"] == cell and s["arm"] == arm
        }
        reuse = pair["pqnd_pivot_reuse"]
        gray = pair["pqnd_gray_fresh"]
        reuse_vs_gray[f"{cell}/{arm}"] = {
            "a_ratio": reuse["field_ops"] / gray["field_ops"],
            "w_ratio": reuse["unit_work"] / gray["unit_work"],
        }

out = {
    "schema": "pfrs-lane5-next-analysis/v1",
    "standing": "[pcc:unverified]",
    "source_results_sha256": __import__("hashlib").sha256((ROOT / "evidence/main/results.json").read_bytes()).hexdigest(),
    "main": {
        "cases": len(DATA["cases"]), "targets": 576, "summaries": len(DATA["summaries"]),
        "replays": len(DATA["replays"]), "holdout_gate": DATA["holdout_gate"],
        "all_correct": all(DATA[key] for key in [
            "all_decoder_outputs_match", "all_private_witnesses_match", "all_witnesses_valid",
            "all_group_witnesses_valid", "all_ranks_preserved", "all_replays_pass",
        ]),
        "all_parent_pqnd_field_counts_match": DATA["all_parent_pqnd_field_counts_match"],
    },
    "holdout": {"run": False, "reason": "Neither candidate passed the frozen both-arm largest-B W gate"},
    "summaries": summaries,
    "negative_targets": {
        decoder: negative_summary(decoder)
        for decoder in ["pqnd_gray_fresh", "pqnd_pivot_reuse", "projective_stern"]
    },
    "stern": {
        "fallback_count": len(fallbacks), "fallbacks": fallbacks,
        "zero_key_pairs": sum(s["stern_zero_key_pairs"] for s in summaries),
        "collision_candidates": sum(s["cost"]["collision_candidates"] for s in summaries if s["decoder"] == "projective_stern"),
        "window_limit": "The frozen arm used only the first two redundancy rows; alternative window placements were not enumerated",
    },
    "random_control_alerts": alerts,
    "reuse_vs_same_schedule_gray_fresh": reuse_vs_gray,
}
(ROOT / "analysis.json").write_text(json.dumps(out, indent=2) + "\n")
print(json.dumps({
    "gates": out["main"]["holdout_gate"],
    "negative_counts": {k: v["count"] for k, v in out["negative_targets"].items()},
    "stern_fallbacks": len(fallbacks),
    "alerts": [k for k, v in alerts.items() if v["outside_alert_band"]],
}, indent=2))
