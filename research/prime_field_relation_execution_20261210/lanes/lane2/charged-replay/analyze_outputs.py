#!/usr/bin/env python3
"""Validate and aggregate the charged-replay panel; no mathematical computation."""
from __future__ import annotations

import csv
import hashlib
import json
import lzma
import math
import re
from collections import Counter
from decimal import Decimal, getcontext
from pathlib import Path

ROOT = Path(__file__).resolve().parent
REPO = next(parent for parent in ROOT.parents if (parent / "suite").is_dir())
RUN = ROOT / "run-full"
ARMS = ("incumbent", "balanced", "gag", "cone", "random", "direct")
ARM_NAMES = {
    "incumbent": "incumbent",
    "balanced": "balanced-rootslope",
    "gag": "gag-selected",
    "cone": "cone-replay",
    "random": "random-presentation",
    "direct": "direct-public-scan",
}
COUNT_FIELDS = (
    "expected_witnesses", "recovered_witnesses", "exceptional_witnesses",
    "missing_witnesses", "unexpected_witnesses", "replay_false_negatives",
    "false_negatives", "exact_scan_fallbacks", "f4_inconsistent", "f4_sat",
    "f4_timeouts", "f4_capped", "x_candidates", "sign_candidates",
    "polynomial_zero_candidates", "wrong_target_fibers", "invalid_fibers",
    "charged_muladd_equiv",
)
OP_FIELDS = (
    "adds", "muls", "inversions", "hash_calls", "group_calls",
    "group_doubles", "primality_trial_divisions",
)
getcontext().prec = 40


def sha256(path: Path) -> str:
    return hashlib.sha256(path.read_bytes()).hexdigest()


def load_jsonl(path: Path) -> list[dict]:
    rows = []
    with path.open() as handle:
        for line_number, line in enumerate(handle, 1):
            if not line.strip():
                raise ValueError(f"blank row: {path}:{line_number}")
            rows.append(json.loads(line))
    return rows


def charged(ops: dict) -> int:
    return int(ops["adds"]) + int(ops["muls"]) + 32 * int(ops["inversions"])


def scaled_ops(ops: dict, factor: int) -> dict:
    return {field: factor * int(ops[field]) for field in OP_FIELDS}


def ratio(numerator: int, denominator: int) -> str | None:
    if denominator == 0:
        return None
    value = Decimal(numerator) / Decimal(denominator)
    return format(value.quantize(Decimal("0.000001")), "f")


def expected_cell_replicates() -> list[tuple[str, int]]:
    expected = []
    for base in ("candidate", "matched-nongraph"):
        for m in (2, 3, 4):
            cell = f"p=17,d=2,m={m},base={base}"
            expected.extend((cell, replicate) for replicate in range(3))
    for p in (83, 101, 127):
        for d in (3, 4, 5):
            for m in (2, 3, 4):
                cell = f"p={p},d={d},m={m},base=candidate"
                expected.extend((cell, replicate) for replicate in range(3 if d == 3 else 1))
    return expected


def aggregate(rows: list[dict]) -> dict:
    result = {field: sum(int(row[field]) for row in rows) for field in COUNT_FIELDS}
    result.update(
        rows=len(rows),
        wall_ms_sum=math.fsum(float(row["wall_ms"]) for row in rows),
        timeout_rows=sum(int(row["f4_timeouts"]) > 0 for row in rows),
        arms=dict(sorted(Counter(row["arm"] for row in rows).items())),
        presentations=sorted(set(row["presentation"] for row in rows)),
    )
    return result


def main() -> None:
    errors: list[str] = []
    expected = expected_cell_replicates()
    if len(expected) != 63 or len(set(expected)) != 63:
        raise ValueError("internal expected-schedule error")
    raw_paths = sorted((RUN / "raw").glob("*.jsonl"))
    pattern = re.compile(r"^(.*)-r([0-9]+)-(incumbent|balanced|gag|cone|random|direct)\.jsonl$")
    groups: dict[tuple[str, int], dict[str, dict]] = {}
    all_rows: list[dict] = []
    diagnostic_rows: list[dict] = []
    for path in raw_paths:
        rows = load_jsonl(path)
        if path.name == "cone-diagnostic.jsonl":
            diagnostic_rows = rows
            continue
        match = pattern.fullmatch(path.name)
        if not match:
            errors.append(f"unexpected raw filename: {path.name}")
            continue
        cell, replicate, key = match.group(1), int(match.group(2)), match.group(3)
        if (cell, replicate) not in expected:
            errors.append(f"unexpected cell: {cell} r{replicate}")
            continue
        m = int(re.search(r"(?:^|,)m=([234])(?:,|$)", cell).group(1))
        candidate_count = {2: 2, 3: 3, 4: 6}[m]
        expected_rows = 8 if key in ("incumbent", "balanced", "random", "direct") else 4 * candidate_count + 4 + (8 if key == "cone" else 0)
        if len(rows) != expected_rows:
            errors.append(f"row count: {path.name}: {len(rows)} != {expected_rows}")
        row_keys = [(row["arm"], row["presentation"], tuple(row["target"])) for row in rows]
        if len(set(row_keys)) != len(row_keys):
            errors.append(f"duplicate arm/presentation/target row: {path.name}")
        group = groups.setdefault((cell, replicate), {})
        if key in group:
            errors.append(f"duplicate arm: {cell} r{replicate} {key}")
            continue
        group[key] = {
            "path": f"run-full/raw/{path.name}", "sha256": sha256(path),
            "aggregate": aggregate(rows),
        }
        all_rows.extend(rows)

    result_path = RUN / "result.json"
    result = json.loads(result_path.read_text()) if result_path.exists() else None
    censored_path = RUN / "CENSORED.txt"
    censored = censored_path.read_text() if censored_path.exists() else None
    summaries: list[dict] = []
    for path in sorted(RUN.glob("summary*.jsonl")):
        summaries.extend(load_jsonl(path))
    summary_by_key = {(row["cell"], int(row["replicate"]), row["arm"]): row for row in summaries}
    if len(summary_by_key) != len(summaries):
        errors.append("duplicate summary cell/replicate/arm key")
    if result is None:
        errors.append("result.json missing; corrected censor flushing did not run")
    elif censored is not None:
        if result.get("status") != "censored":
            errors.append("CENSORED.txt exists but result status is not censored")
        if int(result.get("summary_count", -1)) != len(summaries):
            errors.append("censored result summary_count mismatch")
    elif result.get("status") == "censored":
        errors.append("censored result lacks CENSORED.txt")

    fixture_receipts = result.get("fixture_receipts", []) if result else []
    reference_by_cell = {
        row["cell"]: row for row in fixture_receipts if "reference_ops" in row
    }
    construction_receipts = [row for row in fixture_receipts if "fixture" in row]
    direct_controls = []
    charge_reconciliations = []
    for (cell, replicate), group in sorted(groups.items()):
        for key, item in group.items():
            summary = summary_by_key.get((cell, replicate, ARM_NAMES[key]))
            if summary is None:
                errors.append(f"completed raw arm lacks summary: {cell} r{replicate} {key}")
                continue
            rows = load_jsonl(RUN / "raw" / Path(item["path"]).name)
            row_sum = sum(int(row["charged_muladd_equiv"]) for row in rows)
            rank_charge = charged(summary["rank"]["ops"])
            cone_charge = int(summary["cone_learn_ops"]) + 32 * int(summary["cone_learn_inversions"])
            extra = int(summary["charged_muladd_equiv"]) - row_sum - rank_charge - cone_charge
            if extra < 0:
                errors.append(f"negative planning-extra charge: {cell} r{replicate} {key}")
            if int(summary["rank"]["rank"]) != int(summary["expected_rank"]):
                errors.append(f"independent rank mismatch: {cell} r{replicate} {key}")
            charge_reconciliations.append({
                "cell": cell, "replicate": replicate, "arm": key,
                "summary_charge": int(summary["charged_muladd_equiv"]),
                "target_row_sum": row_sum, "rank_charge": rank_charge,
                "cone_compiler_charge": cone_charge,
                "planning_extra_rank_charge_derived": extra,
                "rank": int(summary["rank"]["rank"]),
                "expected_rank": int(summary["expected_rank"]),
                "training_queries": int(summary["training_queries"]),
                "evaluation_queries": int(summary["evaluation_queries"]),
                "cone_status": summary["cone_status"],
                "cone_learning_attempts": int(summary["cone_learning_attempts"]),
            })
            if key == "direct":
                reference = reference_by_cell.get(cell)
                if reference is None:
                    errors.append(f"direct arm lacks independent reference receipt: {cell}")
                    continue
                reference_ops = reference["reference_ops"]
                expected_target_charge = charged(reference_ops)
                bad_rows = [row["target"] for row in rows if int(row["charged_muladd_equiv"]) != expected_target_charge]
                if bad_rows:
                    errors.append(f"direct target charge mismatch: {cell} r{replicate}: {bad_rows}")
                expected_summary_ops = scaled_ops(reference_ops, 8)
                actual_summary_ops = {field: int(summary["scan"]["ops"][field]) for field in OP_FIELDS}
                if actual_summary_ops != expected_summary_ops:
                    errors.append(f"direct summary op mismatch: {cell} r{replicate}")
                direct_controls.append({
                    "cell": cell, "replicate": replicate,
                    "reference_ops": reference_ops,
                    "expected_each_target_charge": expected_target_charge,
                    "observed_target_charges": sorted(set(int(row["charged_muladd_equiv"]) for row in rows)),
                    "summary_ops": actual_summary_ops,
                    "expected_summary_ops": expected_summary_ops,
                    "reference_rank": int(reference["reference_rank"]),
                    "panel_rank": int(summary["rank"]["rank"]),
                    "panel_expected_rank": int(summary["expected_rank"]),
                })

    for row in all_rows:
        if int(row["sign_candidates"]) > 0 and int(row["charged_muladd_equiv"]) == 0:
            errors.append(f"zero charge with sign candidates: {row['cell']} {row['arm']} {row['target']}")
        if any(int(row[field]) != 0 for field in ("missing_witnesses", "unexpected_witnesses", "false_negatives", "replay_false_negatives")):
            errors.append(f"witness/false-negative mismatch: {row['cell']} {row['arm']} {row['target']}")

    complete = [key for key in expected if set(groups.get(key, {})) == set(ARMS)]
    partial = [key for key in expected if groups.get(key) and set(groups[key]) != set(ARMS)]
    untouched = [key for key in expected if not groups.get(key)]
    if censored is None and (partial or untouched or len(raw_paths) != 379):
        errors.append(f"uncensored panel incomplete: raw={len(raw_paths)} partial={len(partial)} untouched={len(untouched)}")

    comparison_rows = []
    for cell, replicate in expected:
        group = groups.get((cell, replicate), {})
        status = "complete" if set(group) == set(ARMS) else ("partial" if group else "untouched")
        row = {
            "cell": cell, "replicate": replicate, "status": status,
            "arms_retained": len(group), "missing_arms": ",".join(key for key in ARMS if key not in group),
        }
        for key in ARMS:
            summary = summary_by_key.get((cell, replicate, ARM_NAMES[key]))
            row[f"{key}_summary_work"] = int(summary["charged_muladd_equiv"]) if summary else None
            row[f"{key}_row_work"] = group[key]["aggregate"]["charged_muladd_equiv"] if key in group else None
        incumbent = row["incumbent_summary_work"]
        for key in ("balanced", "gag", "cone", "random", "direct"):
            value = row[f"{key}_summary_work"]
            row[f"incumbent_over_{key}_accounting"] = ratio(incumbent, value) if incumbent is not None and value is not None else None
        row["timeouts"] = sum(group[key]["aggregate"]["f4_timeouts"] for key in group)
        row["missing_witnesses"] = sum(group[key]["aggregate"]["missing_witnesses"] for key in group)
        row["unexpected_witnesses"] = sum(group[key]["aggregate"]["unexpected_witnesses"] for key in group)
        comparison_rows.append(row)
    with (ROOT / "comparison.csv").open("w", newline="") as handle:
        writer = csv.DictWriter(handle, fieldnames=list(comparison_rows[0]), lineterminator="\n")
        writer.writeheader()
        writer.writerows(comparison_rows)

    totals = aggregate(all_rows)
    analysis = {
        "schema": "prime-field-lane2-charged-replay-analysis/v1",
        "successor_study_id": "prime-field-lane2-charged-replay-20261212-v1",
        "input_study_id": "prime-field-relation-lane-2-20261210-v1",
        "pcc": "unverified",
        "analysis_scope": "JSONL/JSON validation and aggregation only; no mathematical recomputation or missing-row reconstruction",
        "status": "censored" if censored is not None else "complete",
        "censored_marker": censored,
        "coverage": {
            "expected_cell_replicates": 63, "expected_main_raw_arms": 378,
            "raw_main_arms": len(raw_paths) - int(bool(diagnostic_rows)),
            "complete_six_arm_cell_replicates": len(complete),
            "partial_cell_replicates": [{"cell": cell, "replicate": rep, "arms": sorted(groups[(cell, rep)]), "missing_arms": [key for key in ARMS if key not in groups[(cell, rep)]]} for cell, rep in partial],
            "untouched_cell_replicates": [{"cell": cell, "replicate": rep} for cell, rep in untouched],
            "summaries": len(summaries), "construction_receipts": len(construction_receipts),
            "reference_receipts": len(reference_by_cell), "cone_diagnostic_rows": len(diagnostic_rows),
            "result_json_present": result is not None,
        },
        "totals": totals,
        "rank_mismatches": sum(row["rank"] != row["expected_rank"] for row in charge_reconciliations),
        "direct_controls": direct_controls,
        "charge_reconciliations": charge_reconciliations,
        "groups": [{"cell": cell, "replicate": replicate, "arms": group} for (cell, replicate), group in sorted(groups.items())],
        "validation": {
            "errors": errors,
            "all_jsonl_rows_parse": True,
            "all_completed_arms_have_summaries": len(charge_reconciliations) == len(raw_paths) - int(bool(diagnostic_rows)),
            "all_direct_rows_match_independent_reference_charge": not any("direct target charge mismatch" in error for error in errors),
            "all_direct_summary_ops_match_eight_reference_scans": not any("direct summary op mismatch" in error for error in errors),
            "zero_missing_witnesses": totals["missing_witnesses"] == 0,
            "zero_unexpected_witnesses": totals["unexpected_witnesses"] == 0,
            "zero_false_negatives": totals["false_negatives"] == 0 and totals["replay_false_negatives"] == 0,
            "wall_tier": "L0-exploratory; no speedup claim",
            "historical_rows_rewritten": False,
        },
        "sources_sha256": {
            "input-manifest.json": sha256(ROOT / "input-manifest.json"),
            "PROTOCOL.md": sha256(ROOT / "PROTOCOL.md"),
            "PREDICTIONS.md": sha256(ROOT / "PREDICTIONS.md"),
            "seed-manifest.json": sha256(ROOT / "seed-manifest.json"),
            "hardware.json": sha256(ROOT / "hardware.json"),
            "suite/src/cryptanalysis/prime_field_relation_lane2.rs": sha256(REPO / "suite/src/cryptanalysis/prime_field_relation_lane2.rs"),
        },
        "comparison_csv": {"rows": len(comparison_rows), "sha256": sha256(ROOT / "comparison.csv")},
    }
    (ROOT / "analysis.json.xz").write_bytes(lzma.compress(json.dumps(analysis, indent=2, sort_keys=True).encode(), preset=9))
    print(json.dumps({"status": analysis["status"], "coverage": analysis["coverage"], "totals": totals, "errors": errors}, indent=2))
    if errors:
        raise SystemExit(1)


if __name__ == "__main__":
    main()
