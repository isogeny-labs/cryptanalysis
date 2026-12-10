#!/usr/bin/env python3
"""Two-chart plus identity atlas for the P-224 translated Tian panel."""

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
V3_SOURCE = ROOT / "src" / "p224_rational_translated_chart_v3.py"
V3_ARTIFACT = ROOT / "artifacts" / "p224_rational_translated_chart.json"
ATLAS_PROTOCOL = ROOT / "P224_RATIONAL_TRANSLATED_ATLAS_PROTOCOL.md"
V3_ARTIFACT_SHA256 = (
    "cd014efe150fdaac9f6b8e50fe67ee22496f7a573692aa6d4e5ed86d1217ee6c"
)


def load_module(name, path):
    spec = importlib.util.spec_from_file_location(name, path)
    module = importlib.util.module_from_spec(spec)
    assert spec.loader is not None
    sys.modules[name] = module
    spec.loader.exec_module(module)
    return module


v2 = load_module("p224_rational_chart_v2_for_atlas", V2_SOURCE)
v3 = load_module("p224_rational_chart_v3_for_atlas", V3_SOURCE)


def atomic_json(path: Path, value):
    path.parent.mkdir(parents=True, exist_ok=True)
    temporary = path.with_suffix(
        f".{multiprocessing.current_process().pid}.tmp"
    )
    temporary.write_text(json.dumps(value, sort_keys=True) + "\n")
    temporary.replace(path)


def cached_receipt(cache_root, state_digest, name, action):
    path = cache_root / f"atlas-{name}-{state_digest[:16]}.json"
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


def validate_v3_artifact(result, expected_inputs):
    if v2.sha256(V3_ARTIFACT) != V3_ARTIFACT_SHA256:
        raise ValueError("the frozen v3 artifact changed")
    if result.get("format") != "nist-p224-rational-translated-chart-v3":
        raise ValueError("unexpected v3 artifact format")
    if result.get("input_sha256") != dict(sorted(expected_inputs.items())):
        raise ValueError("v3 artifact input hashes did not replay")
    rows = result["strict_replay"]["rows"]
    failed = {
        (row["fixture"], row["orientation"], row["error_message"])
        for row in rows
        if not row["chart_defined"]
    }
    expected_failed = {
        (
            "P",
            "selected",
            "fixed minor determinant vanished at column 29",
        ),
        (
            "P",
            "alternate",
            "fixed minor determinant vanished at column 27",
        ),
    }
    defined = [row for row in rows if row["chart_defined"]]
    if (
        result.get("passed")
        or failed != expected_failed
        or len(defined) != 22
        or not all(
            row["all_recorded_minors_nonzero"]
            and row["output_rank"] == 14
            and row["ordinary_backend_equal"]
            for row in defined
        )
        or sum(row["selected_neighbor_equal"] is True for row in defined)
        != 11
    ):
        raise ValueError("the frozen v3 boundary result changed")
    return rows


def build_certificate(
    bridge_path: Path,
    artifacts_dir: Path,
    cache_root: Path,
    progress=None,
):
    report = progress or (lambda _message: None)
    started = time.perf_counter()
    source_path = Path(__file__)
    v3_result = json.loads(V3_ARTIFACT.read_text())
    values = v2.build_inputs(bridge_path, artifacts_dir)
    _v2_hashes, v3_inputs = v3.input_hashes(
        values, bridge_path, artifacts_dir, V3_SOURCE
    )
    v3_rows = validate_v3_artifact(v3_result, v3_inputs)
    report("replayed the exact 22-row v3 main-chart boundary")

    atlas_inputs = dict(v3_inputs)
    atlas_inputs[V3_ARTIFACT.name] = v2.sha256(V3_ARTIFACT)
    atlas_inputs[ATLAS_PROTOCOL.name] = v2.sha256(ATLAS_PROTOCOL)
    atlas_inputs[source_path.name] = v2.sha256(source_path)
    state_digest = v2.json_digest(
        {
            "format": "nist-p224-rational-translated-atlas-cache-v1",
            "input_sha256": dict(sorted(atlas_inputs.items())),
        }
    )

    ring = values["ring"]
    selected = values["selected"]
    anchor_space = values["candidates"]["P"][selected["P"]]
    ordinary_model = v2.km.KhuriMakdisiLarge(ring, values["base_space"])
    selected_p_digest = v2.orientation_digest(
        values["metadata"], "P", "selected"
    )
    alternate_p_digest = v2.orientation_digest(
        values["metadata"], "P", "alternate"
    )

    def secondary_action():
        action_started = time.perf_counter()
        chart, schedule = v2.execute_chart(
            ring,
            values["residual"],
            values["base_space"],
            values["divisors"]["P"][selected_p_digest],
            anchor_space,
        )
        chart_seconds = time.perf_counter() - action_started
        ordinary_started = time.perf_counter()
        ordinary = ordinary_model.add(
            values["candidates"]["P"][selected_p_digest], anchor_space
        )
        ordinary_seconds = time.perf_counter() - ordinary_started
        equality_started = time.perf_counter()
        backend_equal = ordinary_model.equal(chart, ordinary)
        neighbor_equal = ordinary_model.equal(
            chart,
            values["candidates"]["two_P"][selected["two_P"]],
        )
        equality_seconds = time.perf_counter() - equality_started
        duplicate_rejected = False
        try:
            v2.execute_chart(
                ring,
                values["residual"],
                values["base_space"],
                values["divisors"]["P"][selected_p_digest],
                anchor_space,
                v2.mutate_schedule_duplicate_column(schedule),
            )
        except (ArithmeticError, ValueError, ZeroDivisionError):
            duplicate_rejected = True
        return {
            "fixture": "P",
            "orientation": "selected",
            "divisor_sha256": selected_p_digest,
            "schedule": schedule,
            "schedule_entry_count": len(schedule),
            "all_recorded_minors_nonzero": all(
                entry["minor_nonzero"] for entry in schedule
            ),
            "evaluation_row_swap_count": sum(
                entry["evaluation_row_swaps"] for entry in schedule
            ),
            "output_rank": len(chart),
            "ordinary_backend_equal": backend_equal,
            "selected_neighbor_equal": neighbor_equal,
            "duplicate_column_mutation_rejected": duplicate_rejected,
            "translated_matrix_sha256": v2.km.matrix_digest(chart),
            "chart_seconds": chart_seconds,
            "ordinary_seconds": ordinary_seconds,
            "equality_seconds": equality_seconds,
            "elapsed_seconds": time.perf_counter() - action_started,
        }

    secondary = cached_receipt(
        cache_root, state_digest, "secondary-P-selected", secondary_action
    )
    report("secondary P:selected chart receipt ready")

    def identity_action():
        action_started = time.perf_counter()
        ordinary_started = time.perf_counter()
        ordinary = ordinary_model.add(
            values["candidates"]["P"][alternate_p_digest], anchor_space
        )
        ordinary_seconds = time.perf_counter() - ordinary_started
        equality_started = time.perf_counter()
        identity_equal = ordinary_model.equal(ordinary, ordinary_model.zero)
        selected_neighbor_is_identity = ordinary_model.equal(
            values["candidates"]["two_P"][selected["two_P"]],
            ordinary_model.zero,
        )
        equality_seconds = time.perf_counter() - equality_started
        return {
            "fixture": "P",
            "orientation": "alternate",
            "divisor_sha256": alternate_p_digest,
            "ordinary_sum_equals_identity": identity_equal,
            "selected_two_P_neighbor_equals_identity": (
                selected_neighbor_is_identity
            ),
            "identity_matrix_sha256": v2.km.matrix_digest(
                ordinary_model.zero
            ),
            "output_rank": len(ordinary_model.zero),
            "ordinary_seconds": ordinary_seconds,
            "equality_seconds": equality_seconds,
            "elapsed_seconds": time.perf_counter() - action_started,
        }

    identity = cached_receipt(
        cache_root, state_digest, "identity-P-alternate", identity_action
    )
    report("P:alternate identity receipt ready")

    routed_rows = []
    for row in v3_rows:
        if row["fixture"] == "P":
            continue
        routed = dict(row)
        routed["atlas_route"] = "Q_fixed_minor_chart"
        routed_rows.append(routed)
    routed_rows.append(
        {
            "fixture": "P",
            "orientation": "selected",
            "divisor_sha256": selected_p_digest,
            "atlas_route": "P_selected_fixed_minor_chart",
            "chart_defined": True,
            "identity_branch": False,
            "schedule_entry_count": secondary["schedule_entry_count"],
            "all_recorded_minors_nonzero": secondary[
                "all_recorded_minors_nonzero"
            ],
            "evaluation_row_swap_count": secondary[
                "evaluation_row_swap_count"
            ],
            "output_rank": secondary["output_rank"],
            "ordinary_backend_equal": secondary[
                "ordinary_backend_equal"
            ],
            "selected_neighbor_equal": secondary[
                "selected_neighbor_equal"
            ],
            "cache_hit": secondary["cache_hit"],
        }
    )
    routed_rows.append(
        {
            "fixture": "P",
            "orientation": "alternate",
            "divisor_sha256": alternate_p_digest,
            "atlas_route": "identity_exception",
            "chart_defined": True,
            "identity_branch": True,
            "fixed_minor_not_applicable": True,
            "output_rank": identity["output_rank"],
            "ordinary_backend_equal": identity[
                "ordinary_sum_equals_identity"
            ],
            "selected_neighbor_equal": None,
            "cache_hit": identity["cache_hit"],
        }
    )
    routed_rows.sort(key=lambda row: (row["fixture"], row["orientation"]))
    nonidentity = [row for row in routed_rows if not row.get("identity_branch")]
    identity_rows = [row for row in routed_rows if row.get("identity_branch")]
    q_failures = {
        (row["fixture"], row["orientation"], row["error_message"])
        for row in v3_rows
        if not row["chart_defined"]
    }

    checks = {
        "v3_failure_artifact_replayed": v2.sha256(V3_ARTIFACT)
        == V3_ARTIFACT_SHA256,
        "all_22_Q_chart_rows_pass": len(nonidentity) == 23
        and sum(row["atlas_route"] == "Q_fixed_minor_chart" for row in nonidentity)
        == 22,
        "secondary_P_selected_schedule_has_14_nonzero_minors": (
            secondary["schedule_entry_count"] == 14
            and secondary["all_recorded_minors_nonzero"]
        ),
        "secondary_P_selected_equals_ordinary_backend": secondary[
            "ordinary_backend_equal"
        ],
        "secondary_P_selected_equals_frozen_two_P_neighbor": secondary[
            "selected_neighbor_equal"
        ],
        "P_alternate_ordinary_sum_equals_identity": identity[
            "ordinary_sum_equals_identity"
        ],
        "all_24_rows_routed": len(routed_rows) == 24
        and all(row["chart_defined"] for row in routed_rows),
        "all_23_nonidentity_rows_rank_14_and_backend_equal": len(nonidentity)
        == 23
        and all(
            row["output_rank"] == 14 and row["ordinary_backend_equal"]
            for row in nonidentity
        ),
        "all_12_selected_rows_equal_frozen_neighbor": sum(
            row["selected_neighbor_equal"] is True for row in routed_rows
        )
        == 12,
        "identity_row_rank_14_and_backend_equal": len(identity_rows) == 1
        and identity_rows[0]["output_rank"] == 14
        and identity_rows[0]["ordinary_backend_equal"],
        "Q_schedule_rejects_both_P_rows": q_failures
        == {
            (
                "P",
                "selected",
                "fixed minor determinant vanished at column 29",
            ),
            (
                "P",
                "alternate",
                "fixed minor determinant vanished at column 27",
            ),
        },
        "secondary_duplicate_column_mutation_rejected": secondary[
            "duplicate_column_mutation_rejected"
        ],
        "selected_sign_rejected_by_identity_branch": not identity[
            "selected_two_P_neighbor_equals_identity"
        ],
    }
    passed = all(checks.values())
    elapsed = time.perf_counter() - started
    return {
        "format": "nist-p224-rational-translated-atlas-v1",
        "curve": "P-224",
        "standing": "producer-unverified",
        "input_sha256": dict(sorted(atlas_inputs.items())),
        "v3_boundary_artifact_sha256": V3_ARTIFACT_SHA256,
        "routing": {
            "Q_fixed_minor_chart": "all rows except fixture P",
            "P_selected_fixed_minor_chart": "P:selected only",
            "identity_exception": "P:alternate only",
        },
        "Q_chart_schedules": v3_result["schedules"],
        "secondary_P_selected": secondary,
        "P_alternate_identity": identity,
        "routed_panel": {"row_count": 24, "rows": routed_rows},
        "controls": {
            "Q_chart_P_row_failures": [
                {
                    "fixture": fixture,
                    "orientation": orientation,
                    "error_message": error,
                }
                for fixture, orientation, error in sorted(q_failures)
            ],
            "secondary_duplicate_column_mutation_rejected": secondary[
                "duplicate_column_mutation_rejected"
            ],
            "selected_sign_rejected_by_identity_branch": not identity[
                "selected_two_P_neighbor_equals_identity"
            ],
        },
        "checks": checks,
        "passed": passed,
        "cache": {
            "operational_only": True,
            "state_digest": state_digest,
            "secondary_chart_hit": secondary["cache_hit"],
            "identity_branch_hit": identity["cache_hit"],
        },
        "measured_atlas_wall_seconds": elapsed,
        "rational_translated_class_atlas_verified": passed,
        "identity_exception_branch_verified": identity[
            "ordinary_sum_equals_identity"
        ],
        "global_exceptional_atlas_constructed": False,
        "source_only_signed_map_verified": False,
        "selected_kernel_in_signed_backend_verified": False,
        "polarized_dual_composition_verified": False,
        "complexity_reduction_established": False,
        "scope": (
            "candidate-consuming Q and P:selected fixed-minor translated-class "
            "charts plus one executable P:alternate identity branch; no "
            "source-only recovery, global exceptional atlas, signed-kernel "
            "equality, transpose, composition, DLP reduction, or speed claim"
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
    parser.add_argument("--progress", action="store_true")
    parser.add_argument(
        "--out",
        type=Path,
        default=ROOT / "artifacts" / "p224_rational_translated_atlas.json",
    )
    args = parser.parse_args()
    result = build_certificate(
        args.bridge,
        args.artifacts_dir,
        args.cache_root,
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
                "measured_atlas_wall_seconds": result[
                    "measured_atlas_wall_seconds"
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
