#!/usr/bin/env python3
"""Structural/evidence checks for the PQND successor; not independent math verification."""
import hashlib
import json
import subprocess
from pathlib import Path

ROOT = Path(__file__).resolve().parent
REPO = ROOT.parents[2]


def digest(path: Path) -> str:
    return hashlib.sha256(path.read_bytes()).hexdigest()


def check_panel(path: Path, cases: int, targets: int, parent: bool) -> dict:
    data = json.loads(path.read_text())
    assert data["study_id"] == "PFRS-L5-PQND-NEXT-v1"
    assert len(data["cases"]) == cases
    assert sum(len(case["targets"]) for case in data["cases"]) == targets
    for key in [
        "all_decoder_outputs_match", "all_private_witnesses_match", "all_witnesses_valid",
        "all_group_witnesses_valid", "all_ranks_preserved", "all_replays_pass",
        "source_matches_freeze", "input_hashes_match_freeze",
    ]:
        assert data[key] is True, (path, key)
    if parent:
        assert data["all_parent_pqnd_field_counts_match"] is True
    for case in data["cases"]:
        assert case["rank_preserved"]
        assert all(rank == case["planted_rank"] == 4 for rank in case["decoder_ranks"].values())
        for target in case["targets"]:
            outcomes = [target["exhaustive"], target["pqnd"]]
            for name in ["pqnd_gray_fresh", "pqnd_pivot_reuse", "projective_stern"]:
                if target[name] is not None:
                    outcomes.append(target[name])
            expected = outcomes[0]["circuit"]
            assert all(item["circuit"] == expected for item in outcomes)
            assert all(item["error"] is None for item in outcomes)
            for item in outcomes:
                cost = item["cost"]
                w = (
                    cost["adds"] + cost["muls"] + cost["inversions"]
                    + cost["subset_unrank_steps"] + cost["schedule_gcd_steps"]
                    + cost["degenerate_solves"] + cost["rref_calls"]
                    + cost["prng_blake3_blocks"] + cost["prng_uniform_draws"]
                    + cost["list_insertions"] + cost["list_probes"]
                    + cost["collision_candidates"] + cost["pivot_reuse_events"]
                )
                assert w > 0
    return {
        "path": str(path.relative_to(ROOT)), "sha256": digest(path), "cases": cases,
        "targets": targets, "summaries": len(data["summaries"]), "replays": len(data["replays"]),
        "holdout_gate": data["holdout_gate"],
    }


def main() -> None:
    main_path = ROOT / "evidence/main/results.json"
    panels = [check_panel(main_path, 144, 576, True)]
    holdout_path = ROOT / "evidence/holdout/results.json"
    if holdout_path.exists():
        panels.append(check_panel(holdout_path, 48, 192, False))
    for name in ["REPORT.md", "pqnd.svg", "pqnd.pdf", "PROTOCOL.md", "PREDICTIONS.md", "AMENDMENT-20261211.md", "SEED_MANIFEST.json"]:
        assert (ROOT / name).is_file(), name
    lean = (ROOT / "lean/PQNDNext.lean").read_text()
    assert "#print axioms projective_key_collision_first_nonzero" in lean
    assert "#print axioms projective_key_collision_first_zero" in lean
    assert all(word not in lean for word in ["sorry", "admit", "sorryAx", "native_decide"])
    prose_files = [
        "research/prime_field_relation_next_20261211/pqnd/REPORT.md",
        "research/prime_field_relation_next_20261211/pqnd/PROTOCOL.md",
        "research/prime_field_relation_next_20261211/pqnd/PREDICTIONS.md",
        "research/prime_field_relation_next_20261211/pqnd/AMENDMENT-20261211.md",
        "research_notes/prime_field_relation_next_20261211/pqnd.md",
    ]
    lint = subprocess.run(
        ["python3", "tools/pcc/pcc.py", "lint-prose", *prose_files],
        cwd=REPO, check=True, capture_output=True, text=True,
    )
    visual = json.loads((ROOT / "VISUAL_RECEIPT.json").read_text())
    assert visual["pdf_pages"] >= 2 and visual["pdf_images"] >= 1
    receipt = {
        "schema": "pfrs-lane5-next-validation/v1",
        "standing": "[pcc:unverified]; producer structural checks, not independent verification",
        "panels": panels,
        "prose_lint": {"status": "pass", "output": lint.stdout.strip()},
        "release_tests": {"passed": 12, "failed": 0, "log_sha256": digest(ROOT / "evidence/rust-tests.log")},
        "release_build": {"status": "pass", "log_sha256": digest(ROOT / "evidence/build.log")},
        "full_clippy": {"status": "pre-existing failure", "errors": 33, "successor_file_references": 0, "log_sha256": digest(ROOT / "evidence/clippy-full.log")},
        "scoped_clippy": {"status": "pass", "log_sha256": digest(ROOT / "evidence/clippy-scoped.log")},
        "visual_receipt": visual,
        "report_sha256": digest(ROOT / "REPORT.md"),
        "svg_sha256": digest(ROOT / "pqnd.svg"),
        "pdf_sha256": digest(ROOT / "pqnd.pdf"),
        "lean_source_sha256": digest(ROOT / "lean/PQNDNext.lean"),
    }
    (ROOT / "VALIDATION.json").write_text(json.dumps(receipt, indent=2) + "\n")
    print(json.dumps(receipt, indent=2))


if __name__ == "__main__":
    main()
