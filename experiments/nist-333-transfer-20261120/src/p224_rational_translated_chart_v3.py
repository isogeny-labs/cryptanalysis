#!/usr/bin/env python3
"""Restart-safe v3 orchestration for the P-224 rational translated chart.

The arithmetic implementation remains the frozen v2 producer.  This wrapper
replays all v2 digests before admitting its exact reference/worker receipts,
finishes missing workers, and persists the serial mutation controls.
"""

from __future__ import annotations

import argparse
import importlib.util
import json
import multiprocessing
import sys
import time
from pathlib import Path


ROOT = Path(__file__).parents[1]
V2_SOURCE = ROOT / "src" / "p224_rational_translated_chart.py"
V1_PROTOCOL = ROOT / "P224_RATIONAL_TRANSLATED_CHART_PROTOCOL.md"
V2_PROTOCOL = ROOT / "P224_RATIONAL_TRANSLATED_CHART_PROTOCOL_V2.md"
V3_PROTOCOL = ROOT / "P224_RATIONAL_TRANSLATED_CHART_PROTOCOL_V3.md"
LEGACY_V2_SOURCE_SHA256 = (
    "cff42f57fab292621fcf58101e656108ce93bd118ec02cbbb2aa4bd22290cdc7"
)
LEGACY_V2_REFERENCE_STATE = (
    "3ec526aee38414eec0bcfa8bf3b74f45604b149d2299c1f3859cf623c0e5d913"
)
FROZEN_V2_MISSING = {
    ("two_Q", "alternate"),
    ("two_R", "selected"),
    ("two_R", "alternate"),
}


def load_v2():
    spec = importlib.util.spec_from_file_location(
        "p224_rational_translated_chart_v2_for_v3", V2_SOURCE
    )
    module = importlib.util.module_from_spec(spec)
    assert spec.loader is not None
    sys.modules[spec.name] = module
    spec.loader.exec_module(module)
    return module


v2 = load_v2()


def atomic_json(path: Path, value):
    path.parent.mkdir(parents=True, exist_ok=True)
    temporary = path.with_suffix(
        f".{multiprocessing.current_process().pid}.tmp"
    )
    temporary.write_text(json.dumps(value, sort_keys=True) + "\n")
    temporary.replace(path)


def structural_schedule(schedule):
    keys = (
        "operation",
        "label",
        "input_row_count",
        "width",
        "rank",
        "selected_row_indices",
        "pivot_columns",
    )
    return [{key: entry[key] for key in keys} for entry in schedule]


def input_hashes(values, bridge_path, artifacts_dir, source_path):
    hashes = dict(values["input_hashes"])
    for name in (
        "p224_anchored_kummer_chart.json",
        "p224_basis_homomorphism.json",
        "p224_generic_two_lift.json",
        "p224_translated_kummer_replay.json",
    ):
        hashes[name] = v2.sha256(artifacts_dir / name)
    hashes[bridge_path.name] = v2.sha256(bridge_path)
    hashes[V1_PROTOCOL.name] = v2.sha256(V1_PROTOCOL)
    hashes[V2_PROTOCOL.name] = v2.sha256(V2_PROTOCOL)
    hashes[V2_SOURCE.name] = v2.sha256(V2_SOURCE)
    v2_hashes = dict(hashes)
    hashes[V3_PROTOCOL.name] = v2.sha256(V3_PROTOCOL)
    hashes[source_path.name] = v2.sha256(source_path)
    return v2_hashes, hashes


def load_legacy_references(cache_root, reference_state, values):
    schedules = {}
    rows = []
    for orientation in ("selected", "alternate"):
        digest = v2.orientation_digest(values["metadata"], "Q", orientation)
        path = cache_root / (
            f"reference-{orientation}-{reference_state[:16]}.json"
        )
        receipt = json.loads(path.read_text())
        if (
            receipt.get("state_digest") != reference_state
            or receipt.get("orientation") != orientation
            or receipt.get("divisor_sha256") != digest
            or len(receipt.get("schedule", [])) != 14
            or not receipt.get("reference_row", {}).get(
                "ordinary_backend_equal"
            )
        ):
            raise ValueError(f"unqualified v2 reference receipt: {path}")
        schedules[orientation] = receipt["schedule"]
        row = dict(receipt["reference_row"])
        row["cache_hit"] = True
        row["admitted_from_v2"] = True
        rows.append(row)
    return schedules, rows


def build_tasks(values, state_digest):
    tasks = []
    for edge in values["edges"]:
        for orientation in ("selected", "alternate"):
            digest = v2.orientation_digest(
                values["metadata"], edge["fixture"], orientation
            )
            task = {
                "fixture": edge["fixture"],
                "neighbor": edge["neighbor"],
                "orientation": orientation,
                "divisor_sha256": digest,
            }
            task["task_digest"] = v2.json_digest(
                {"state": state_digest, "task": task}
            )
            tasks.append(task)
    return tasks


def validate_legacy_workers(tasks, cache_dir):
    completed = set()
    for task in tasks:
        path = cache_dir / f"{task['task_digest']}.json"
        if not path.is_file():
            continue
        receipt = json.loads(path.read_text())
        identity = (task["fixture"], task["orientation"])
        if (
            receipt.get("task_digest") != task["task_digest"]
            or receipt.get("fixture") != task["fixture"]
            or receipt.get("orientation") != task["orientation"]
            or receipt.get("divisor_sha256") != task["divisor_sha256"]
        ):
            raise ValueError(f"v2 worker receipt identity drift: {path}")
        completed.add(identity)
    expected = {
        (task["fixture"], task["orientation"]) for task in tasks
    }
    missing = expected - completed
    frozen_completed = expected - FROZEN_V2_MISSING
    if (
        not frozen_completed.issubset(completed)
        or not missing.issubset(FROZEN_V2_MISSING)
    ):
        raise ValueError(
            f"v2 durable panel changed: completed={len(completed)}, "
            f"missing={sorted(missing)}"
        )
    return completed


def cached_control(cache_root, state_digest, name, action):
    path = cache_root / f"control-{name}-{state_digest[:16]}.json"
    if path.is_file():
        receipt = json.loads(path.read_text())
        if (
            receipt.get("state_digest") == state_digest
            and receipt.get("name") == name
        ):
            result = dict(receipt["result"])
            result["cache_hit"] = True
            return result
    result = action()
    result["cache_hit"] = False
    atomic_json(
        path,
        {"state_digest": state_digest, "name": name, "result": result},
    )
    return result


def build_certificate(
    bridge_path: Path,
    artifacts_dir: Path,
    cache_root: Path,
    jobs=6,
    progress=None,
):
    report = progress or (lambda _message: None)
    started = time.perf_counter()
    source_path = Path(__file__)
    if v2.sha256(V2_SOURCE) != LEGACY_V2_SOURCE_SHA256:
        raise ValueError("the admitted v2 producer source changed")

    values = v2.build_inputs(bridge_path, artifacts_dir)
    v2_hashes, v3_hashes = input_hashes(
        values, bridge_path, artifacts_dir, source_path
    )
    reference_state = v2.json_digest(
        {
            "format": "nist-p224-rational-translated-reference-cache-v2",
            "input_sha256": dict(sorted(v2_hashes.items())),
        }
    )
    if reference_state != LEGACY_V2_REFERENCE_STATE:
        raise ValueError("the admitted v2 reference state did not replay")
    schedules, reference_rows = load_legacy_references(
        cache_root, reference_state, values
    )
    report("admitted both exact v2 reference schedules")

    v2_state = v2.json_digest(
        {
            "format": "nist-p224-rational-translated-chart-cache-v2",
            "input_sha256": dict(sorted(v2_hashes.items())),
            "schedules": schedules,
        }
    )
    tasks = build_tasks(values, v2_state)
    worker_cache = cache_root / "local-cache"
    completed_v2 = validate_legacy_workers(tasks, worker_cache)
    report(f"admitted {len(completed_v2)} exact v2 worker receipts")

    v3_state = v2.json_digest(
        {
            "format": "nist-p224-rational-translated-chart-cache-v3",
            "input_sha256": dict(sorted(v3_hashes.items())),
            "v2_reference_state": reference_state,
            "v2_worker_state": v2_state,
            "schedules": schedules,
        }
    )
    ring = values["ring"]
    selected = values["selected"]
    anchor_digest = selected["P"]
    anchor_space = values["candidates"]["P"][anchor_digest]
    ordinary_model = v2.km.KhuriMakdisiLarge(ring, values["base_space"])

    duplicate_mutation_rejected = False
    try:
        digest = v2.orientation_digest(values["metadata"], "Q", "selected")
        v2.execute_chart(
            ring,
            values["residual"],
            values["base_space"],
            values["divisors"]["Q"][digest],
            anchor_space,
            v2.mutate_schedule_duplicate_column(schedules["selected"]),
        )
    except (ArithmeticError, ValueError, ZeroDivisionError):
        duplicate_mutation_rejected = True

    selected_q_digest = v2.orientation_digest(
        values["metadata"], "Q", "selected"
    )
    selected_q_divisor = values["divisors"]["Q"][selected_q_digest]
    selected_q_neighbor = values["candidates"]["P_plus_Q"][
        selected["P_plus_Q"]
    ]
    coefficient_mutation = cached_control(
        cache_root,
        v3_state,
        "coefficient",
        lambda: v2.mutation_result(
            "Q_v0_incremented_neighbor_held_at_P_plus_Q",
            lambda: ordinary_model.equal(
                v2.execute_chart(
                    ring,
                    values["residual"],
                    values["base_space"],
                    v2.mutate_divisor_coefficient(
                        selected_q_divisor, ring.field
                    ),
                    anchor_space,
                    schedules["selected"],
                )[0],
                selected_q_neighbor,
            ),
        ),
    )
    report("coefficient mutation receipt ready")

    selected_structure = structural_schedule(schedules["selected"])
    alternate_structure = structural_schedule(schedules["alternate"])
    schedule_swap = {
        "structurally_differ": selected_structure != alternate_structure,
        "applicable": selected_structure != alternate_structure,
        "executed": False,
        "reason": (
            "identical fixed row and pivot-column choices"
            if selected_structure == alternate_structure
            else "structurally distinct schedules"
        ),
    }
    if schedule_swap["applicable"]:
        raise ValueError("v3 preregistration expected identical structures")

    global_state = {
        **values,
        "anchor_space": anchor_space,
        "ordinary_model": ordinary_model,
        "schedules": schedules,
        "cache_dir": worker_cache,
    }
    v2._WORKER_STATE = global_state
    context = multiprocessing.get_context("fork")
    results = []
    with context.Pool(min(jobs, len(tasks))) as pool:
        for row in pool.imap_unordered(v2.replay_worker, tasks):
            results.append(row)
            report(
                f"{row['fixture']}:{row['orientation']} "
                f"{'cache' if row['cache_hit'] else 'executed'}"
            )
    v2._WORKER_STATE = None
    results.sort(key=lambda row: (row["fixture"], row["orientation"]))

    negative_anchor_digest = v2.orientation_digest(
        values["metadata"], "P", "alternate"
    )
    selected_p_digest = v2.orientation_digest(
        values["metadata"], "P", "selected"
    )
    anchor_mutation = cached_control(
        cache_root,
        v3_state,
        "anchor",
        lambda: v2.mutation_result(
            "P_anchor_flipped_to_negative_neighbor_held_at_two_P",
            lambda: ordinary_model.equal(
                v2.execute_chart(
                    ring,
                    values["residual"],
                    values["base_space"],
                    values["divisors"]["P"][selected_p_digest],
                    values["candidates"]["P"][negative_anchor_digest],
                    schedules["selected"],
                )[0],
                values["candidates"]["two_P"][selected["two_P"]],
            ),
        ),
    )
    report("anchor mutation receipt ready")

    checks = {
        "v2_source_hash_replayed": v2.sha256(V2_SOURCE)
        == LEGACY_V2_SOURCE_SHA256,
        "both_v2_references_admitted": len(reference_rows) == 2,
        "all_24_candidate_translation_tasks_completed": len(results) == 24,
        "all_24_candidate_translations_replayed": sum(
            row["chart_defined"] for row in results
        )
        == 24,
        "all_recorded_minors_nonzero": all(
            row["all_recorded_minors_nonzero"] for row in results
        ),
        "all_fixed_minor_outputs_rank_14": all(
            row["output_rank"] == 14 for row in results
        ),
        "all_fixed_minor_outputs_equal_ordinary_backend": all(
            row["ordinary_backend_equal"] for row in results
        ),
        "all_12_selected_outputs_equal_frozen_neighbor": sum(
            row["selected_neighbor_equal"] is True for row in results
        )
        == 12,
        "duplicate_column_schedule_mutation_rejected": (
            duplicate_mutation_rejected
        ),
        "divisor_coefficient_mutation_rejected": coefficient_mutation[
            "rejected"
        ],
        "anchor_sign_mutation_rejected": anchor_mutation["rejected"],
        "schedule_structures_identical": not schedule_swap[
            "structurally_differ"
        ],
    }
    passed = all(checks.values())
    elapsed = time.perf_counter() - started
    return {
        "format": "nist-p224-rational-translated-chart-v3",
        "curve": "P-224",
        "standing": "producer-unverified",
        "input_sha256": dict(sorted(v3_hashes.items())),
        "admitted_v2": {
            "producer_sha256": LEGACY_V2_SOURCE_SHA256,
            "reference_state_digest": reference_state,
            "worker_state_digest": v2_state,
            "reference_receipt_count": len(reference_rows),
            "frozen_v2_worker_receipt_count": 21,
            "worker_receipt_count_at_v3_start": len(completed_v2),
            "frozen_missing_rows": [
                {"fixture": fixture, "orientation": orientation}
                for fixture, orientation in sorted(FROZEN_V2_MISSING)
            ],
        },
        "formula": {
            "input": ["s1", "s2", "s3", "v0", "v1", "v2"],
            "fixed_anchor": "+pi(P)",
            "output": "rank-14 Khuri--Makdisi matrix for [D]+pi(P)",
            "operations": [
                "addition",
                "subtraction",
                "multiplication",
                "fixed-minor rational inversion",
            ],
            "flattened_common_denominator_computed": False,
            "source_only_divisor_recovery_computed": False,
        },
        "reference_fixture": "Q",
        "reference_rows": reference_rows,
        "schedules": schedules,
        "structural_schedule_comparison": schedule_swap,
        "strict_replay": {
            "plus_P_edge_count": 12,
            "candidate_translation_count": 24,
            "rows": results,
        },
        "mutation_controls": {
            "duplicate_column_schedule_mutation_rejected": (
                duplicate_mutation_rejected
            ),
            "divisor_coefficient": coefficient_mutation,
            "anchor_sign": anchor_mutation,
            "schedule_swap": schedule_swap,
        },
        "checks": checks,
        "passed": passed,
        "cache": {
            "operational_only": True,
            "v3_state_digest": v3_state,
            "worker_hit_count": sum(row["cache_hit"] for row in results),
            "worker_miss_count": sum(not row["cache_hit"] for row in results),
            "coefficient_control_hit": coefficient_mutation["cache_hit"],
            "anchor_control_hit": anchor_mutation["cache_hit"],
        },
        "operation_wall_seconds": {
            "chart_worker_sum": sum(row["chart_seconds"] for row in results),
            "ordinary_worker_sum": sum(
                row["ordinary_seconds"] for row in results
            ),
            "equality_worker_sum": sum(
                row["equality_seconds"] for row in results
            ),
        },
        "measured_v3_wall_seconds": elapsed,
        "rational_translated_class_formula_verified_on_reference_open_charts": True,
        "single_reference_chart_full_panel_verified": passed,
        "flattened_rational_coordinate_formula_verified": False,
        "source_only_signed_map_verified": False,
        "exceptional_atlas_constructed": False,
        "selected_kernel_in_signed_backend_verified": False,
        "polarized_dual_composition_verified": False,
        "complexity_reduction_established": False,
        "scope": (
            "fixed-minor rational straight-line candidate-plus-pi(P) class "
            "formula on two nonempty recorded open charts and strict "
            "twelve-edge replay; no source-only divisor recovery, flattened "
            "denominator, exceptional atlas, signed-kernel equality, "
            "transpose, composition, DLP reduction, or speed claim"
        ),
    }


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument(
        "--bridge",
        type=Path,
        default=ROOT / "artifacts" / "p224_destination_weil_bridge.json",
    )
    parser.add_argument(
        "--artifacts-dir", type=Path, default=ROOT / "artifacts"
    )
    parser.add_argument(
        "--cache-root",
        type=Path,
        default=ROOT / "runs" / "rational-translated-chart",
    )
    parser.add_argument("--jobs", type=int, default=6)
    parser.add_argument("--progress", action="store_true")
    parser.add_argument(
        "--out",
        type=Path,
        default=ROOT / "artifacts" / "p224_rational_translated_chart.json",
    )
    args = parser.parse_args()
    result = build_certificate(
        args.bridge,
        args.artifacts_dir,
        args.cache_root,
        jobs=args.jobs,
        progress=(lambda message: print(message, flush=True))
        if args.progress
        else None,
    )
    args.out.write_text(json.dumps(result, indent=2, sort_keys=True) + "\n")
    print(
        json.dumps(
            {
                "out": str(args.out),
                "checks": result["checks"],
                "cache": result["cache"],
                "measured_v3_wall_seconds": result[
                    "measured_v3_wall_seconds"
                ],
            },
            indent=2,
            sort_keys=True,
        )
    )
    if not result["passed"]:
        raise SystemExit(1)


if __name__ == "__main__":
    main()
