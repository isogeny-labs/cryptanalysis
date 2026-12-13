import importlib.util
import json
import sys
from pathlib import Path

import pytest


ROOT = Path(__file__).parents[1]
SPEC = importlib.util.spec_from_file_location(
    "p224_source_only_symmetric_recovery_tested",
    ROOT / "src" / "p224_source_only_symmetric_recovery.py",
)
recovery = importlib.util.module_from_spec(SPEC)
assert SPEC.loader is not None
sys.modules["p224_source_only_symmetric_recovery_tested"] = recovery
SPEC.loader.exec_module(recovery)


def valid_transcript():
    lines = [
        "__JULIA_VERSION__",
        "1.11.7",
        "__NEMO_VERSION__",
        "0.57.2",
        "__GROEBNER_VERSION__",
        "0.10.12",
        "__CONTROL_OK__",
        "__SYSTEM_BEGIN__",
        "11",
        "__GB_SECONDS__",
        "12.5",
        "__GB_LENGTH__",
        "7",
        "__QUOTIENT_DIMENSION__",
        "2",
        "__CHARPOLY_DEGREE__",
        "2",
        "__SEPARATING_SEED__",
        "1",
    ]
    for root in (1, 2):
        values = ";".join(
            ",".join(
                str(100 * root + 10 * coordinate + limb) for limb in range(6)
            )
            for coordinate in range(7)
        )
        lines.append(f"ROOT[{root}]={values}")
    lines.extend(["__ROOT_COUNT__", "2", "__SOLVER_OK__"])
    return "\n".join(lines) + "\n"


@pytest.mark.parametrize("old,new", [
    ("__CONTROL_OK__", "__CONTROL_OK__\n__CONTROL_OK__"),
    ("__SYSTEM_BEGIN__\n11", "__SYSTEM_BEGIN__\n10"),
    ("12.5", "nan"),
    ("12.5", "-1"),
    ("__GB_LENGTH__\n7", "__GB_LENGTH__\n0"),
    ("__CHARPOLY_DEGREE__\n2", "__CHARPOLY_DEGREE__\n3"),
    ("__SEPARATING_SEED__\n1", "__SEPARATING_SEED__\n2"),
    ("__SOLVER_OK__", "__SOLVER_OK__\n__SYSTEM_BEGIN__"),
])
def test_inconsistent_output_rejects(tmp_path, old, new):
    path = tmp_path / "stdout"
    path.write_text(valid_transcript().replace(old, new))
    with pytest.raises(ValueError):
        recovery.parse_solver_output(path)


def test_duplicate_roots_reject(tmp_path):
    lines = valid_transcript().splitlines()
    first = next(line for line in lines if line.startswith("ROOT[1]"))
    second = next(line for line in lines if line.startswith("ROOT[2]"))
    path = tmp_path / "stdout"
    path.write_text(valid_transcript().replace(second, first.replace("[1]", "[2]")))
    with pytest.raises(ValueError, match="distinct roots"):
        recovery.parse_solver_output(path)


def test_basis_record_matches_reported_length_and_indices(tmp_path):
    path = tmp_path / "basis"
    path.write_text("G[1]=x\nG[2]=y\n")
    recovery.check_basis_record(path, 2)
    for content in ("", "G[1]=x", "G[1]=x\nG[1]=y", "G[1]=x\nG[2]= "):
        path.write_text(content)
        with pytest.raises(ValueError, match="basis record"):
            recovery.check_basis_record(path, 2)


def test_execution_records_must_be_complete_and_unambiguous():
    rows = [
        {"name": name, "status": "completed", "returncode": 0}
        for name in recovery.NAMES
    ]
    receipt = {
        "format": "nist-p224-source-only-symmetric-recovery-execution-v1",
        "standing": "producer-unverified",
        "metadata_sha256": "synthetic",
        "all_processes_completed": True,
        "results": rows,
    }
    assert tuple(recovery.execution_records(receipt, "synthetic")) == recovery.NAMES
    for change in (
        {"results": [dict(rows[0], status="failed"), *rows]},
        {"results": rows[:1]},
        {"results": [rows[0], rows[0]]},
        {"results": [dict(rows[0], returncode=False), rows[1]]},
        {"all_processes_completed": "false"},
        {"metadata_sha256": "other"},
    ):
        with pytest.raises(ValueError):
            recovery.execution_records(receipt | change, "synthetic")


def test_matching_grade_cannot_restore_blinding(tmp_path):
    grade = {
        "format": "nist-p224-interpolation-destination-orientation-v1",
        "curve": "P-224",
        "standing": "producer-unverified",
        "checks": {"synthetic": True},
        "orientation": {"selected_divisor_sha256": {recovery.TARGET: "synthetic"}},
    }
    (tmp_path / "p224_interpolation_destination_orientation.json").write_text(
        json.dumps(grade)
    )
    result = recovery.post_selection_grade(tmp_path, "synthetic")
    assert result["selected_digest_agrees"]
    assert result["operator_saw_expected_digest_before_selection"]
    assert result["blind_holdout"] is False
    assert "opened_after_selection" not in result


def test_frozen_source_only_inputs_are_hash_bound():
    paths = recovery.input_paths(ROOT / "artifacts")
    assert set(paths) == set(recovery.EXPECTED_INPUT_SHA256)
    assert {
        name: recovery.sha256(path) for name, path in paths.items()
    } == recovery.EXPECTED_INPUT_SHA256


def test_two_root_coefficient_field_transcript_parses(tmp_path):
    path = tmp_path / "fresh.stdout.log"
    path.write_text(valid_transcript())
    parsed = recovery.parse_solver_output(path)
    assert parsed["quotient_dimension"] == 2
    assert parsed["charpoly_degree"] == 2
    assert len(parsed["primitive_roots"]) == 2
    assert all(len(root) == 7 for root in parsed["primitive_roots"])
    assert all(
        len(coordinate) == 6
        for root in parsed["primitive_roots"]
        for coordinate in root
    )


def test_wrong_quotient_dimension_rejects(tmp_path):
    path = tmp_path / "wrong-dimension.stdout.log"
    path.write_text(
        valid_transcript().replace(
            "__QUOTIENT_DIMENSION__\n2", "__QUOTIENT_DIMENSION__\n12"
        )
    )
    with pytest.raises(ValueError, match="not two distinct roots"):
        recovery.parse_solver_output(path)


@pytest.mark.parametrize(
    "name",
    [
        "p224_interpolation_root_two_p_plus_r.json",
        "p224_interpolation_destination_orientation.json",
        "p224_rational_translated_atlas.json",
        "retained.basis.txt",
        "retained.roots.log",
    ],
)
def test_retained_target_inputs_reject(name):
    with pytest.raises(ValueError, match="forbidden retained target input"):
        recovery.reject_forbidden_input(Path(name))


def test_fresh_operational_paths_are_not_target_inputs():
    for name in (
        "two_p_plus_r.symmetric.jl",
        "two_p_plus_r.symmetric.stdout.log",
        "two_p_plus_r.symmetric.stderr.log",
        "metadata.json",
        "execution.json",
    ):
        recovery.reject_forbidden_input(Path(name))
