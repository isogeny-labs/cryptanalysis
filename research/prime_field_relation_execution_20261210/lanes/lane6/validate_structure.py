#!/usr/bin/env python3
"""Structural receipt checks for emitted lane-6 rows; no arithmetic reimplementation."""
import hashlib
import json
from pathlib import Path

ROOT = Path(__file__).parent
EVIDENCE = ROOT / "evidence"
ARMS = {"selected", "uniform_full_fiber", "randomized_section", "uniform_aa"}
SPLIT = {"distinct", "double_and_single", "triple"}


def canonical(value):
    if isinstance(value, dict):
        return {k: canonical(v) for k, v in value.items() if k != "timings" and not k.endswith("_ns")}
    if isinstance(value, list):
        return [canonical(v) for v in value]
    return value


def add_costs(left, right):
    return {key: left[key] + right[key] for key in left}


def main():
    small = json.loads((EVIDENCE / "small.json").read_text())
    first = json.loads((EVIDENCE / "s59.json").read_text())
    replay = json.loads((EVIDENCE / "s59-replay.json").read_text())
    assert canonical(first) == canonical(replay)
    assert small["order_seven"]["selected"] == {"double_and_single": 2, "mixed_degree_two": 2, "triple": 2}
    assert small["order_seven"]["uniform"] == {"distinct": 18, "double_and_single": 24, "triple": 6, "mixed_degree_two": 72, "degree_three_closed": 30}
    assert small["order_three_subgroup"]["selected"] == {"double_and_single": 2}
    assert small["order_seven"]["guards_passed"] and small["order_three_subgroup"]["guards_passed"]
    fixtures = []
    for fixture in first["fixtures"]:
        cases = fixture["cases"]
        splits = {name: sum(case["split"] == name for case in cases) for name in ["development", "holdout", "replay"]}
        assert splits == {"development": 192, "holdout": 64, "replay": 1}
        assert fixture["guards_passed"]
        assert fixture["inversion_checks"] == len(cases) == 257
        assert fixture["inversion_failures"] == 0
        assert all(case["aa_exact"] and set(case["arms"]) == ARMS for case in cases)
        for case in cases:
            for section in case["arms"].values():
                assert section["rejected_divisors"] == 0
                assert section["costs"] == add_costs(section["evaluation_costs"], section["witness_recovery_costs"])
                if section["category"] in SPLIT:
                    assert section["sum_ok"] and len(section["support"]) == 3
        for key, arm in fixture["arms"].items():
            assert sum(arm["categories"].values()) == arm["attempts"]
            assert arm["split_relations"] == sum(arm["categories"].get(name, 0) for name in SPLIT)
            assert arm["independent_rank"] <= arm["split_relations"]
            assert arm["support_incidence_rank"] <= arm["split_relations"]
            if arm["split_relations"]:
                assert arm["independent_rank"] == arm["split_relations"]
                assert arm["support_incidence_rank"] == arm["split_relations"]
            assert arm["sum_mismatches"] == 0 and arm["rejected_divisors"] == 0
            assert arm["costs"] == add_costs(arm["evaluation_costs"], arm["witness_recovery_costs"])
        fixtures.append({
            "fixture": fixture["fixture"],
            "cases": len(cases),
            "splits": splits,
            "inversion_checks": fixture["inversion_checks"],
            "arm_summaries": len(fixture["arms"]),
            "guards_passed": fixture["guards_passed"],
        })
    binary = Path("/home/adamburan/.cache/prime-field-lane6-target/debug/prime-field-relation-lane6")
    binary_sha = hashlib.sha256(binary.read_bytes()).hexdigest()
    recorded = (EVIDENCE / "binary.sha256").read_text().split()[0]
    assert binary_sha == recorded
    out = {
        "schema": "lane6-structural-validation/v1",
        "claim_status": "pcc:unverified",
        "small_controls_pass": True,
        "full_panel_replay_exact_excluding_timings": True,
        "binary_sha256": binary_sha,
        "fixtures": fixtures,
        "scope": "Structural/count/cost-conservation checks only; Rust remains the mathematical evaluator.",
    }
    (EVIDENCE / "validation.json").write_text(json.dumps(out, indent=2, sort_keys=True) + "\n")
    print(json.dumps({"validation": "passed", "fixtures": fixtures}))


if __name__ == "__main__":
    main()
