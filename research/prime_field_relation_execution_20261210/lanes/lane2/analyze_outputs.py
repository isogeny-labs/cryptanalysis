#!/usr/bin/env python3
"""Validate and tabulate retained lane-2 rows; no mathematical computation."""
from __future__ import annotations

import csv
import hashlib
import json
import math
import re
from collections import Counter
from decimal import Decimal, getcontext
from pathlib import Path

ROOT = Path(__file__).resolve().parent
REPO = ROOT.parents[3]
SMOKE = ROOT / "smoke"
FULL = ROOT / "run-full"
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


def ratio(numerator: int | float, denominator: int | float) -> str | None:
    if denominator == 0:
        return None
    value = Decimal(str(numerator)) / Decimal(str(denominator))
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


def evaluation_rows(key: str, rows: list[dict]) -> list[dict]:
    if key in ("gag", "cone"):
        selected = [row for row in rows if row["arm"] == ARM_NAMES[key]]
        if len(selected) != 4:
            raise ValueError(f"{key}: expected four held-out rows, got {len(selected)}")
        return selected
    if len(rows) != 8:
        raise ValueError(f"{key}: expected eight panel rows, got {len(rows)}")
    return rows[4:]


def stripped(rows: list[dict]) -> list[dict]:
    return [{k: v for k, v in row.items() if k not in ("wall_ms", "replicate")} for row in rows]


def main() -> None:
    smoke_files = sorted((SMOKE / "raw").glob("*.jsonl"))
    full_files = sorted((FULL / "raw").glob("*.jsonl"))
    smoke_rows_by_file = {path.name: load_jsonl(path) for path in smoke_files}
    full_rows_by_file = {path.name: load_jsonl(path) for path in full_files}
    smoke_rows = [row for rows in smoke_rows_by_file.values() for row in rows]
    full_rows = [row for rows in full_rows_by_file.values() for row in rows]
    smoke_summaries = []
    for path in sorted(SMOKE.glob("summary-part-*.jsonl")):
        smoke_summaries.extend(load_jsonl(path))
    smoke_result = json.loads((SMOKE / "result.json").read_text())

    if len(smoke_files) != 36 or len(smoke_summaries) != 36:
        raise ValueError("smoke panel does not have its expected 36 arms and summaries")
    if smoke_result["summary_count"] != 36:
        raise ValueError("smoke result summary count mismatch")
    if len(full_files) != 196:
        raise ValueError(f"unexpected retained full-file count: {len(full_files)}")

    pattern = re.compile(r"^(.*)-r([0-9]+)-(incumbent|balanced|gag|cone|random|direct)\.jsonl$")
    full_groups: dict[tuple[str, int], dict[str, dict]] = {}
    for name, rows in full_rows_by_file.items():
        match = pattern.fullmatch(name)
        if not match:
            raise ValueError(f"unexpected raw filename: {name}")
        cell, replicate, key = match.group(1), int(match.group(2)), match.group(3)
        m = int(re.search(r"(?:^|,)m=([234])(?:,|$)", cell).group(1))
        candidate_count = {2: 2, 3: 3, 4: 6}[m]
        expected_rows = 8 if key in ("incumbent", "balanced", "random", "direct") else 4 * candidate_count + 4 + (8 if key == "cone" else 0)
        if len(rows) != expected_rows:
            raise ValueError(f"incomplete arm rows: {name}: {len(rows)} != {expected_rows}")
        row_keys = [(row["arm"], row["presentation"], tuple(row["target"])) for row in rows]
        if len(set(row_keys)) != len(row_keys):
            raise ValueError(f"duplicate arm/presentation/target row: {name}")
        group = full_groups.setdefault((cell, replicate), {})
        if key in group:
            raise ValueError(f"duplicate arm: {cell} r{replicate} {key}")
        group[key] = {
            "path": f"run-full/raw/{name}",
            "sha256": sha256(FULL / "raw" / name),
            "aggregate": aggregate(rows),
            "held_out": aggregate(evaluation_rows(key, rows)),
        }

    expected = expected_cell_replicates()
    if len(expected) != 63 or len(set(expected)) != 63:
        raise ValueError("internal expected-schedule error")
    unknown = sorted(set(full_groups) - set(expected))
    if unknown:
        raise ValueError(f"unexpected full cells: {unknown}")
    complete = [key for key, group in full_groups.items() if set(group) == set(ARMS)]
    partial = [key for key, group in full_groups.items() if set(group) != set(ARMS)]
    if len(complete) != 32 or partial != [("p=83,d=5,m=4,base=candidate", 0)]:
        raise ValueError(f"unexpected censoring boundary: complete={len(complete)}, partial={partial}")
    if set(full_groups[partial[0]]) != {"incumbent", "balanced", "gag", "cone"}:
        raise ValueError("partial cell does not match CENSORED.txt")

    smoke_repeatability = []
    for name, rows in smoke_rows_by_file.items():
        same = name in full_rows_by_file and stripped(rows) == stripped(full_rows_by_file[name])
        smoke_repeatability.append({"file": name, "non_wall_fields_identical": same})
    if not all(row["non_wall_fields_identical"] for row in smoke_repeatability):
        raise ValueError("F17 smoke/full replicate-0 counter mismatch")

    deterministic_repeatability = []
    for (cell, replicate), group in sorted(full_groups.items()):
        if replicate == 0:
            continue
        base = full_groups.get((cell, 0), {})
        for key in ("incumbent", "balanced", "gag", "cone", "direct"):
            if key not in group or key not in base:
                continue
            left_name = Path(base[key]["path"]).name
            right_name = Path(group[key]["path"]).name
            same = stripped(full_rows_by_file[left_name]) == stripped(full_rows_by_file[right_name])
            deterministic_repeatability.append({
                "cell": cell, "replicate": replicate, "arm": key,
                "non_wall_fields_identical_to_replicate_0": same,
            })
    if len(deterministic_repeatability) != 90:
        raise ValueError("deterministic repeatability comparison count failed")
    # Time-capped F4 calls can change downstream counters between wall replicates.
    # Retain every mismatch instead of relabelling these rows as exact repeats.
    for row in deterministic_repeatability:
        if not row["non_wall_fields_identical_to_replicate_0"]:
            base = full_groups[(row["cell"], 0)][row["arm"]]["aggregate"]
            current = full_groups[(row["cell"], row["replicate"])][row["arm"]]["aggregate"]
            row["replicate_0_timeouts"] = base["f4_timeouts"]
            row["current_timeouts"] = current["f4_timeouts"]

    comparison_rows = []
    for cell, replicate in expected:
        group = full_groups.get((cell, replicate))
        if not group:
            continue
        work = {key: group[key]["aggregate"]["charged_muladd_equiv"] for key in group}
        wall = {key: group[key]["aggregate"]["wall_ms_sum"] for key in group}
        row = {
            "cell": cell, "replicate": replicate, "arms_retained": len(group),
            "gag_presentation": group["gag"]["held_out"]["presentations"][0],
            "cone_presentation": group["cone"]["held_out"]["presentations"][0],
        }
        for key in ARMS:
            row[f"{key}_work_row_sum"] = work.get(key)
            row[f"{key}_wall_ms_row_sum"] = wall.get(key)
        for key in ("balanced", "gag", "cone", "random", "direct"):
            row[f"incumbent_over_{key}_work"] = ratio(work["incumbent"], work[key]) if key in work else None
            row[f"incumbent_over_{key}_wall"] = ratio(wall["incumbent"], wall[key]) if key in wall else None
        if "direct" in work:
            for key in ("incumbent", "balanced", "gag", "cone", "random"):
                # Direct TargetRow work is zero because ToyCurve::sum is uncounted.
                # Do not emit a zero-cost or infinite work-ratio diagnostic.
                row[f"direct_over_{key}_work"] = None
                row[f"direct_over_{key}_wall"] = ratio(wall["direct"], wall[key])
        comparison_rows.append(row)

    csv_path = ROOT / "comparison.csv"
    with csv_path.open("w", newline="") as handle:
        writer = csv.DictWriter(handle, fieldnames=list(comparison_rows[0]), lineterminator="\n")
        writer.writeheader()
        writer.writerows(comparison_rows)

    summary_by_key = {(row["cell"], row["replicate"], row["arm"]): row for row in smoke_summaries}
    smoke_table = []
    for (cell, replicate, arm), row in sorted(summary_by_key.items()):
        incumbent = summary_by_key[(cell, replicate, "incumbent")]
        direct = summary_by_key[(cell, replicate, "direct-public-scan")]
        smoke_table.append({
            "cell": cell, "replicate": replicate, "arm": arm,
            "presentation": row["presentation"],
            "charged_muladd_equiv": row["charged_muladd_equiv"], "wall_ms": row["wall_ms"],
            "incumbent_over_arm_work": ratio(incumbent["charged_muladd_equiv"], row["charged_muladd_equiv"]),
            "direct_over_arm_work": None,
            "recorded_direct_charged_muladd_equiv": direct["charged_muladd_equiv"],
            "incumbent_over_arm_wall": ratio(incumbent["wall_ms"], row["wall_ms"]),
            "max_degree": row["matrix"]["max_degree"], "field_ops": row["matrix"]["field_ops"],
            "f4_queries": row["matrix"]["f4_queries"], "f4_timeouts": row["matrix"]["f4_timeouts"],
            "expected_rank": row["expected_rank"], "rank": row["rank"]["rank"],
            "expected_witnesses": row["expected_witnesses"], "recovered_witnesses": row["recovered_witnesses"],
            "missing_witnesses": row["missing_witnesses"], "unexpected_witnesses": row["unexpected_witnesses"],
            "false_negatives": row["false_negatives"], "replay_false_negatives": row["replay_false_negatives"],
            "replay_certified_unsat": row["replay_certified_unsat"], "replay_fallbacks": row["replay_fallbacks"],
            "cone_status": row["cone_status"], "cone_learning_attempts": row["cone_learning_attempts"],
            "cone_failure_counts": row["cone_failure_counts"],
        })

    def totals(rows: list[dict]) -> dict:
        return {
            "rows": len(rows),
            **{field: sum(int(row[field]) for row in rows) for field in COUNT_FIELDS},
            "wall_ms_sum": math.fsum(float(row["wall_ms"]) for row in rows),
            "timeout_rows": sum(int(row["f4_timeouts"]) > 0 for row in rows),
        }

    timeout_breakdown = []
    for (cell, replicate), group in sorted(full_groups.items()):
        for key, item in group.items():
            count = item["aggregate"]["f4_timeouts"]
            if count:
                timeout_breakdown.append({"cell": cell, "replicate": replicate, "arm": key, "f4_timeouts": count})

    source_paths = [
        "PROTOCOL.md", "PREDICTIONS.md", "AMENDMENT-20261210-preoutcome.md",
        "AMENDMENT-20261211-cone-diagnostic.md", "input-manifest.json",
        "seed-manifest.json", "hardware.json", "host-cpu.json",
    ]
    sources = {path: sha256(ROOT / path) for path in source_paths}
    for path in (
        "suite/src/cryptanalysis/prime_field_relation_lane2.rs",
        "suite/src/bin/prime_field_relation_lane2.rs",
        "suite/src/cryptanalysis/f4_fp.rs", "suite/examples/pkm_tower_pilot.rs",
    ):
        sources[path] = sha256(REPO / path)

    analysis = {
        "schema": "prime-field-relation-lane2-retained-output-analysis/v1",
        "study_id": "prime-field-relation-lane-2-20261210-v1", "pcc": "unverified",
        "source_commit_at_recovery_start": "6f686df37",
        "analysis_scope": "JSONL row aggregation only; no experiment, mathematical recomputation, or missing-row reconstruction",
        "source_accounting_audit": {
            "charged_native_work_complete": False,
            "reason": "exact_scan calls ToyCurve::sum for every sign candidate; ToyCurve::sum/add use uncounted base arithmetic rather than CountField. FieldOps::charged prices only adds/muls/inversions. Direct group-only rows therefore record charged_muladd_equiv=0 despite x/sign candidates and group additions; non-direct totals also omit those full_sum additions.",
            "source_lines": {
                "FieldOps::charged": "suite/src/cryptanalysis/prime_field_relation_lane2.rs:50-52",
                "ToyCurve::sum": "suite/src/cryptanalysis/prime_field_relation_lane2.rs:227-230",
                "exact_scan_full_sum": "suite/src/cryptanalysis/prime_field_relation_lane2.rs:1318-1323",
                "direct_target_row": "run-full/raw/p=17,d=2,m=2,base=candidate-r0-direct.jsonl:1",
            },
            "consequence": "All charged-work ratios are partial diagnostics, not complete native pipeline comparisons. Direct work ratios are suppressed; L0 wall rows remain exploratory.",
        },
        "sources_sha256": sources,
        "smoke": {
            "status": "complete_f17_replicate_0", "raw_files": len(smoke_files),
            "summaries": len(smoke_summaries), "result_sha256": sha256(SMOKE / "result.json"),
            "result_wall_s": smoke_result["wall_s"], "totals": totals(smoke_rows),
            "cone_status_counts": dict(sorted(Counter(
                row["cone_status"] for row in smoke_summaries if row["arm"] == "cone-replay"
            ).items())),
            "rank_mismatches": sum(row["rank"]["rank"] != row["expected_rank"] for row in smoke_summaries),
            "table": smoke_table,
        },
        "full": {
            "status": "censored", "censored_marker": (FULL / "CENSORED.txt").read_text().strip(),
            "censored_marker_sha256": sha256(FULL / "CENSORED.txt"),
            "raw_files": len(full_files), "expected_main_raw_files": 378, "expected_diagnostic_files": 1,
            "cell_replicates_expected": 63, "cell_replicates_touched": len(full_groups),
            "cell_replicates_complete_six_arms": len(complete), "cell_replicates_partial": len(partial),
            "cell_replicates_untouched": 63 - len(full_groups),
            "partial_cells": [{"cell": cell, "replicate": rep, "arms": sorted(full_groups[(cell, rep)])} for cell, rep in partial],
            "untouched_cells": [{"cell": cell, "replicate": rep} for cell, rep in expected if (cell, rep) not in full_groups],
            "result_json_present": (FULL / "result.json").exists(),
            "summary_files_present": sorted(path.name for path in FULL.glob("summary*.jsonl")),
            "cone_diagnostic_raw_present": (FULL / "raw" / "cone-diagnostic.jsonl").exists(),
            "totals": totals(full_rows), "timeout_breakdown": timeout_breakdown,
            "rank_validation_available": False,
            "accounting_limitation": "TargetRow sums omit aggregate rank work, GAG planning-extra rank work, and cone compiler-only learn ops/inversions. Both TargetRow and ArmSummary charged totals additionally omit every uncounted ToyCurve::sum group replay; no complete native-work total is available.",
            "groups": [
                {"cell": cell, "replicate": replicate, "arms": group}
                for (cell, replicate), group in sorted(full_groups.items())
            ],
        },
        "validation": {
            "all_jsonl_rows_parse": True,
            "full_arm_row_counts_and_keys_match_frozen_candidate_counts": True,
            "smoke_full_f17_r0_non_wall_comparisons": len(smoke_repeatability),
            "smoke_full_f17_r0_non_wall_identical": sum(row["non_wall_fields_identical"] for row in smoke_repeatability),
            "deterministic_replicate_non_wall_comparisons": len(deterministic_repeatability),
            "deterministic_replicate_non_wall_identical": sum(row["non_wall_fields_identical_to_replicate_0"] for row in deterministic_repeatability),
            "deterministic_replicate_mismatches": [row for row in deterministic_repeatability if not row["non_wall_fields_identical_to_replicate_0"]],
            "random_replicates_are_independent_selections_not_repeatability_checks": True,
        },
        "comparison_csv": {"path": csv_path.name, "rows": len(comparison_rows), "sha256": sha256(csv_path)},
    }
    out = ROOT / "analysis.json"
    out.write_text(json.dumps(analysis, indent=2, sort_keys=True) + "\n")
    print(f"wrote {out.name} and {csv_path.name}")
    print(json.dumps({
        "smoke": analysis["smoke"]["totals"], "full": analysis["full"]["totals"],
        "complete_six_arm_cell_replicates": len(complete), "partial_cell_replicates": len(partial),
        "untouched_cell_replicates": 63 - len(full_groups), "repeatability": analysis["validation"],
    }, indent=2))


if __name__ == "__main__":
    main()
