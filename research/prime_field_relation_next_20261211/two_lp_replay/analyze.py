#!/usr/bin/env python3
"""Analyze frozen Track 26 replay rows without implementing curve arithmetic."""
from __future__ import annotations

import hashlib
import json
import math
from pathlib import Path
import statistics

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]
HISTORICAL_REFERENCE = ROOT / "research/prime_ecdlp_cuberoot_ic_20261209/data/track26_42bit_2lp_pure_ic.jsonl"
EVALUATOR = Path("/tmp/opencode/track26-two-lp-replay-evaluator/scalar_witnesses.jsonl")
ANALYZED_ROWS = Path("/tmp/opencode/track26-two-lp-replay-evaluator/analyzed_rows.json")
ENGINE_ARM = {
    "PureIC_S3_FullFB_Baseline": "0lp",
    "PureIC_S3_1LP_GainGraph": "1lp",
    "PureIC_S3_2LP_GainGraph": "2lp",
    "PureIC_Cold_2LP_TargetEmbed": "embed2lp",
}
ARMS = ["0lp", "1lp", "2lp", "embed2lp", "rho"]


def read_jsonl(path: Path) -> list[dict]:
    if not path.is_file():
        return []
    return [json.loads(line) for line in path.read_text().splitlines() if line.strip()]


def stage_rows(stage: str) -> list[dict]:
    rows = []
    for path in sorted((HERE / "raw" / stage).glob("*/*.jsonl")):
        for row in read_jsonl(path):
            row["_path"] = str(path.relative_to(ROOT))
            rows.append(row)
    return rows


def fit(rows: list[dict], value: str, minimum_bits: int = 0) -> dict:
    points = []
    for r in rows:
        if r.get("bits", 0) < minimum_bits or r.get("status") != "completed":
            continue
        if not r.get("verified", False) or not r.get("evaluator_match", False):
            continue
        v = r.get(value)
        if isinstance(v, (int, float)) and math.isfinite(v) and v > 0 and r["n"] > 0:
            points.append((math.log2(r["n"]), math.log2(v), r["curve"]))
    # One mean per curve prevents five paired targets from being pseudoreplicates.
    by_curve = {}
    for x, y, curve in points:
        by_curve.setdefault(curve, []).append((x, y))
    xy = [(statistics.mean(p[0] for p in vals), statistics.mean(p[1] for p in vals))
          for vals in by_curve.values()]
    n = len(xy)
    out = {"metric": value, "minimum_bits": minimum_bits, "curve_points": n,
           "curves": sorted(by_curve), "slope": None, "intercept": None,
           "slope_se": None, "ci95": None, "r2": None}
    if n < 2:
        out["status"] = "insufficient"
        return out
    xbar = statistics.mean(x for x, _ in xy)
    ybar = statistics.mean(y for _, y in xy)
    sxx = sum((x - xbar) ** 2 for x, _ in xy)
    if sxx == 0:
        out["status"] = "degenerate"
        return out
    slope = sum((x - xbar) * (y - ybar) for x, y in xy) / sxx
    intercept = ybar - slope * xbar
    residuals = [y - (intercept + slope * x) for x, y in xy]
    sse = sum(e * e for e in residuals)
    sst = sum((y - ybar) ** 2 for _, y in xy)
    out.update({"slope": slope, "intercept": intercept,
                "r2": 1.0 - sse / sst if sst > 0 else None, "status": "fitted"})
    if n > 2:
        se = math.sqrt((sse / (n - 2)) / sxx)
        out["slope_se"] = se
        out["ci95"] = [slope - 1.96 * se, slope + 1.96 * se]
    return out


def curve_means(rows: list[dict], value: str) -> dict[str, float]:
    by = {}
    for r in rows:
        if r.get("status") == "completed" and r.get("verified") is True and r.get("evaluator_match") is True and isinstance(r.get(value), (int, float)):
            by.setdefault(r["curve"], []).append(float(r[value]))
    return {c: statistics.mean(v) for c, v in by.items() if v}


def ratios(numer: dict[str, float], denom: dict[str, float]) -> dict:
    values = []
    per_curve = {}
    for curve in sorted(set(numer) & set(denom)):
        if numer[curve] > 0 and denom[curve] > 0:
            ratio = numer[curve] / denom[curve]
            per_curve[curve] = ratio
            values.append(ratio)
    out = {"curve_points": len(values), "per_curve": per_curve,
           "geometric_mean": math.exp(statistics.mean(map(math.log, values))) if values else None,
           "min": min(values) if values else None, "max": max(values) if values else None}
    return out


def main() -> None:
    historical = stage_rows("historical-r0")
    reference = read_jsonl(HISTORICAL_REFERENCE)
    fresh = stage_rows("fresh-r0")
    aa = stage_rows("aa-r1")
    replay = stage_rows("replay-r1")
    witnesses = {(r["curve_index"], r["target_index"]): r["scalar"] for r in read_jsonl(EVALUATOR)}
    for row in fresh + aa + replay:
        if row.get("status") == "completed":
            key = (row["curve_index"], row["target_index"])
            row["evaluator_match"] = key in witnesses and row.get("recovered_scalar") == witnesses[key]
        else:
            row["evaluator_match"] = False

    candidates = json.loads((HERE / "candidate_manifests.json").read_text())
    candidate_ids = {(c["arm"], c["curve"]): c["candidate_id"] for c in candidates}
    workloads = json.loads((HERE / "workloads.json").read_text())
    workload_ids = {w["canonical_record"]["curve"]: w["workload_id"] for w in workloads}
    for stage, rows, run_number in [("fresh-r0", fresh, 0), ("aa-r1", aa, 1), ("replay-r1", replay, 2)]:
        for row in rows:
            if row.get("status") != "completed":
                continue
            wid = workload_ids[row["curve"]]
            if row["arm"] == "rho":
                row["run_id"] = f"rho{wid}R{run_number}"
            else:
                row["candidate_id"] = candidate_ids[(row["arm"], row["curve"])]
                row["run_id"] = f"{row['candidate_id']}{wid}R{run_number}"

    receipts = []
    for path in sorted((HERE / "raw").glob("*/**/receipt.json")):
        rec = json.loads(path.read_text())
        rec["_path"] = str(path.relative_to(ROOT))
        receipts.append(rec)
    failures = [{"stage": r["stage"], "cell": r["cell_id"], "returncode": r["returncode"],
                 "timed_out": r["timed_out"], "validation": r["validation"], "receipt": r["_path"]}
                for r in receipts if not r.get("success")]

    historical_keys = {(r["engine"], r["curve"]) for r in historical}
    reference_keys = {(r["engine"], r["curve"]) for r in reference}
    historical_comparison = {
        "reference_rows": len(reference), "replay_rows": len(historical),
        "row_coverage_equal": historical_keys == reference_keys,
        "missing_keys": sorted(reference_keys - historical_keys),
        "extra_keys": sorted(historical_keys - reference_keys),
        "embedded_verified_targets": sum(int(r.get("verified_targets", 0)) for r in historical),
        "coordinate_replay_scope": "unavailable from unchanged JSONL; fresh rows supply it",
    }

    fits = {"historical_reference": {}, "historical_replay": {}, "fresh": {}}
    for label, rows in [("historical_reference", reference), ("historical_replay", historical)]:
        for engine in ENGINE_ARM:
            subset = [dict(r, arm=ENGINE_ARM[engine], status="completed", verified=True,
                           evaluator_match=True) for r in rows if r["engine"] == engine]
            fits[label][ENGINE_ARM[engine]] = {
                "cold_fmul_all": fit(subset, "cold_total_muls"),
                "cold_fmul_20plus": fit(subset, "cold_total_muls", 20),
                "cold_wall_all": fit(subset, "cold_total_ms"),
                "cold_wall_20plus": fit(subset, "cold_total_ms", 20),
            }
    for arm in ARMS:
        subset = [r for r in fresh if r.get("arm") == arm]
        if arm == "rho":
            fits["fresh"][arm] = {
                "group_ops_all": fit(subset, "rho_group_ops"),
                "group_ops_20plus": fit(subset, "rho_group_ops", 20),
                "online_wall_all": fit(subset, "online_ms"),
                "online_wall_20plus": fit(subset, "online_ms", 20),
            }
        else:
            fits["fresh"][arm] = {
                "cold_fmul_all": fit(subset, "cold_total_fp_muls"),
                "cold_fmul_20plus": fit(subset, "cold_total_fp_muls", 20),
                "legacy_cold_fmul_20plus": fit(subset, "legacy_cold_total_muls", 20),
                "cold_wall_all": fit(subset, "cold_total_ms"),
                "cold_wall_20plus": fit(subset, "cold_total_ms", 20),
                "online_wall_all": fit(subset, "online_ms"),
                "online_wall_20plus": fit(subset, "online_ms", 20),
            }

    rho_by_target = {(r["curve"], r["target_index"]): r for r in fresh
                     if r.get("arm") == "rho" and r.get("status") == "completed"}
    online_ratios = []
    for r in fresh:
        if r.get("arm") == "rho" or r.get("status") != "completed":
            continue
        rho = rho_by_target.get((r["curve"], r["target_index"]))
        if rho and r.get("online_ms", 0) > 0:
            online_ratios.append({
                "curve": r["curve"], "bits": r["bits"], "target_index": r["target_index"],
                "arm": r["arm"], "candidate_id": r.get("candidate_id"), "run_id": r.get("run_id"),
                "rho_run_id": rho.get("run_id"), "ic_online_ms": r["online_ms"],
                "rho_online_ms": rho["online_ms"], "rho_over_ic": rho["online_ms"] / r["online_ms"],
                "ic_cold_ms": r["cold_total_ms"], "rho_cold_ms": rho["cold_total_ms"],
                "ic_cold_over_rho": r["cold_total_ms"] / rho["cold_total_ms"],
                "ic_verified": r["verified"] and r["evaluator_match"],
                "rho_verified": rho["verified"] and rho["evaluator_match"],
                "qualification": "L0 exploratory; not an admitted speedup",
            })

    means = {arm: curve_means([r for r in fresh if r.get("arm") == arm], "cold_total_fp_muls")
             for arm in ARMS[:-1]}
    cold_comparisons = {
        "2lp_over_1lp": ratios(means["2lp"], means["1lp"]),
        "2lp_over_0lp": ratios(means["2lp"], means["0lp"]),
        "embed2lp_over_2lp": ratios(means["embed2lp"], means["2lp"]),
        "embed2lp_over_1lp": ratios(means["embed2lp"], means["1lp"]),
    }

    def matched_repeats(other: list[dict]) -> list[dict]:
        base = {(r["arm"], r["curve"], r["target_index"]): r for r in fresh
                if r.get("status") == "completed"}
        out = []
        for r in other:
            if r.get("status") != "completed":
                continue
            b = base.get((r["arm"], r["curve"], r["target_index"]))
            if not b:
                continue
            out.append({"arm": r["arm"], "curve": r["curve"], "target_index": r["target_index"],
                        "scalar_equal": b.get("recovered_scalar") == r.get("recovered_scalar"),
                        "coordinates_equal": (b["x"], b["y"]) == (r["x"], r["y"]),
                        "online_repeat_over_first": r.get("online_ms", 0) / b["online_ms"] if b.get("online_ms") else None,
                        "cold_repeat_over_first": r.get("cold_total_ms", 0) / b["cold_total_ms"] if b.get("cold_total_ms") else None,
                        "rel_trials_equal": b.get("rel_trials") == r.get("rel_trials"),
                        "group_ops_equal": b.get("rho_group_ops") == r.get("rho_group_ops")})
        return out

    aa_rows = matched_repeats(aa)
    replay_rows = matched_repeats(replay)
    expected = {arm: sum(1 for c in candidates if c["arm"] == arm) * 5 for arm in ARMS[:-1]}
    expected["rho"] = 130
    actual = {arm: sum(1 for r in fresh if r.get("arm") == arm and r.get("status") == "completed")
              for arm in ARMS}
    evaluator_mismatches = [{"curve": r["curve"], "target_index": r["target_index"],
                             "arm": r["arm"], "path": r["_path"]}
                            for r in fresh + aa + replay
                            if r.get("status") == "completed" and not r.get("evaluator_match")]
    slope_checks = {}
    for label in ["historical_replay", "fresh"]:
        for arm in ["2lp", "embed2lp"]:
            f = fits[label][arm]["cold_fmul_20plus"]
            slope_checks[f"{label}:{arm}"] = {"slope": f["slope"],
                "in_preregistered_interval": f["slope"] is not None and 0.70 <= f["slope"] <= 0.80,
                "curve_points": f["curve_points"]}
    summary = {
        "schema": "track26-two-lp-analysis/v1",
        "pcc_standing": "unverified",
        "panel": json.loads((HERE / "PANEL.json").read_text()),
        "counts": {"expected_completed_by_arm": expected, "actual_completed_by_arm": actual,
                   "historical_rows": len(historical), "historical_expected": 88,
                   "fresh_rows": len(fresh), "aa_rows": len(aa), "aa_expected": 10,
                   "replay_rows": len(replay), "replay_expected": 21,
                   "replay_completed_expected": 20,
                   "receipts": len(receipts), "failed_cells": len(failures),
                   "evaluator_mismatches": len(evaluator_mismatches)},
        "historical_comparison": historical_comparison,
        "fits": fits,
        "slope_checks": slope_checks,
        "cold_comparisons": cold_comparisons,
        "online_ratios": online_ratios,
        "aa": {"rows": aa_rows, "all_scalars_equal": all(r["scalar_equal"] for r in aa_rows),
               "all_coordinates_equal": all(r["coordinates_equal"] for r in aa_rows)},
        "replay": {"rows": replay_rows, "all_scalars_equal": all(r["scalar_equal"] for r in replay_rows),
                   "all_coordinates_equal": all(r["coordinates_equal"] for r in replay_rows)},
        "failures": failures,
        "evaluator_mismatches": evaluator_mismatches,
        "counter_limit": "IC cold field-multiplication totals exclude some locus and DSU-internal modular operations; complete wall phases are charged and reported separately",
        "wall_qualification": "L0 shared-host exploratory only; no Tier 0/Tier 1 speedup",
        "claim_limit": "no universal 3/4 floor, no cube-root ECDLP, no sub-rho claim",
    }
    (HERE / "analysis.json").write_text(json.dumps(summary, indent=2, sort_keys=True, allow_nan=False) + "\n")
    # Canonical analyzed rows retain every target and the evaluator comparison.
    analyzed = fresh + aa + replay
    ANALYZED_ROWS.write_text(json.dumps(analyzed, indent=2, sort_keys=True, allow_nan=False) + "\n")
    print(json.dumps({"fresh_rows": len(fresh), "failed_cells": len(failures),
                      "evaluator_mismatches": len(evaluator_mismatches),
                      "slope_checks": slope_checks,
                      "analysis_sha256": hashlib.sha256((HERE / "analysis.json").read_bytes()).hexdigest()}))


if __name__ == "__main__":
    main()
