#!/usr/bin/env python3
"""Validate retained structure and deterministic counters; not a PCC verifier."""
from __future__ import annotations

import hashlib
import json
import re
import sys
import xml.etree.ElementTree as ET
from pathlib import Path

ROOT = Path(__file__).resolve().parent
REPO = ROOT.parents[2]


def sha(path: Path) -> str:
    return hashlib.sha256(path.read_bytes()).hexdigest()


def main() -> None:
    checks: list[dict[str, object]] = []

    def check(name: str, condition: bool, detail: object = "") -> None:
        checks.append({"name": name, "pass": bool(condition), "detail": detail})

    for name in ["F1-semaev-dilation", "F2-factor-base-variance"]:
        raw = ROOT / "evidence" / "raw"
        exit_code = int((raw / f"{name}.exit").read_text().strip())
        text = (raw / f"{name}.txt").read_text()
        axiom_lines = re.findall(r"depends on axioms: \[([^\]]*)\]", text, re.S)
        normalized = [re.sub(r"\s+", " ", line).strip() for line in axiom_lines]
        check(f"{name}.exit_zero", exit_code == 0, exit_code)
        check(
            f"{name}.eight_standard_axiom_reports",
            len(normalized) == 8
            and all(x == "propext, Classical.choice, Quot.sound" for x in normalized),
            normalized,
        )
        check(f"{name}.no_holes", not re.search(r"\b(sorry|admit|sorryAx)\b", text), "log scan")
    check(
        "formal.source_hole_scan_empty",
        not (ROOT / "evidence" / "raw" / "formal-hole-scan.txt").read_text().strip(),
        "no sorry/admit/sorryAx tokens in either copied Lean source",
    )

    raw = ROOT / "evidence" / "raw"
    for name in [
        "N1-cargo-check-repaired",
        "N1-clippy",
        "N1-forced-control-lib",
        "F3-factorization-control",
        "N1-final-build",
        "N1-all-lib-tests",
    ]:
        exit_path = raw / f"{name}.exit"
        if exit_path.exists():
            check(f"{name}.exit_zero", int(exit_path.read_text().strip()) == 0)
    all_tests = raw / "N1-all-lib-tests.txt"
    if all_tests.exists():
        check("native.all_221_lib_tests", "221 passed; 0 failed" in all_tests.read_text())
    for name in ["N1-cargo-check", "N1-forced-control", "N1-forced-control-repaired"]:
        exit_path = raw / f"{name}.exit"
        if exit_path.exists():
            check(f"{name}.failure_retained", int(exit_path.read_text().strip()) != 0)

    cell_path = ROOT / "evidence" / "native-cell.json"
    if cell_path.exists():
        cell = json.loads(cell_path.read_text())
        native = cell["native_source"]
        rho = cell["rho_neg_v2"]
        check("native.complete", cell["complete"] is True, cell["complete"])
        check("native.explicitly_not_source_admitted", cell["source_admitted"] is False)
        check("native.width_separate", cell["native_width"] == "not_executed_distinct_finite_elimination_backend")
        check("native.same_target", cell["same_target"] is True)
        check("native.scalar", cell["native_scalar_matches_evaluator"] is True)
        check("rho.scalar", cell["rho_scalar_matches_evaluator"] is True)
        check("rho.exact_v2_policy", rho["entry"] == "rho_walk_with_policy(NegationClasses, RhoWalk::negation(), WalkPolicy::v2())")
        check(
            "native.forced_recursive_shape",
            native["contractions"] > 0
            and native["recursive_calls"] == native["contractions"]
            and native["functional_assignments"] == 0
            and native["last_backend"] == "Some(Recursive)",
            {k: native[k] for k in ["contractions", "recursive_calls", "functional_assignments", "last_backend"]},
        )
        for arm_name, arm in [("native", native), ("rho", rho)]:
            labels = {k: int(v) for k, v in arm["meter_by_label"].items()}
            check(f"{arm_name}.label_sum", sum(labels.values()) == int(arm["meter_steps"]), sum(labels.values()))
            phases = {k: int(v["meter_steps"]) for k, v in arm["phases"].items()}
            check(f"{arm_name}.phase_sum", sum(phases.values()) == int(arm["meter_steps"]), phases)
            check(f"{arm_name}.labels_nonempty", len(labels) > 0, len(labels))

        replay_path = ROOT / "evidence" / "native-cell-replay.json"
        if replay_path.exists():
            replay = json.loads(replay_path.read_text())
            check("replay.exact_deterministic_json", replay == cell, "semantic JSON parsed and compared; no wall fields")
    else:
        record = json.loads((REPO / "benchmarks" / "records" / "20261212T0231Z-fixed-m-forced-native-source.json").read_text())
        check("native.original_censored", record["commands"][0]["exit"] == -15, record["commands"][0]["wall_s"])
        progress_exit = raw / "N1-forced-progress.exit"
        check(
            "native.progress_retry_censored_without_completed_count",
            int(progress_exit.read_text().strip()) == 124
            and not (raw / "N1-forced-progress.txt").read_text().strip()
            and not (ROOT / "evidence" / "native-diagnostic.json").exists(),
        )
        check("native.total_unknown_not_zero", not cell_path.exists(), "no runner output was fabricated")
        rho_only_path = ROOT / "evidence" / "rho-only.json"
        rho_only = json.loads(rho_only_path.read_text())
        rho = rho_only["rho_neg_v2"]
        check(
            "rho_only.failure_retained",
            rho["recovered"] is None
            and rho["verified"] is False
            and rho_only["rho_scalar_matches_evaluator"] is False,
            "frozen cap exhausted; not promoted to a verified reference",
        )
        check("rho_only.exact_v2_policy", rho["entry"] == "rho_walk_with_policy(NegationClasses, RhoWalk::negation(), WalkPolicy::v2())")
        labels = {k: int(v) for k, v in rho["meter_by_label"].items()}
        check("rho_only.label_sum", sum(labels.values()) == int(rho["meter_steps"]), sum(labels.values()))
        phases = {k: int(v["meter_steps"]) for k, v in rho["phases"].items()}
        check("rho_only.phase_sum", sum(phases.values()) == int(rho["meter_steps"]), phases)
        panel_path = ROOT / "evidence" / "rho-panel.json"
        if panel_path.exists():
            panel = json.loads(panel_path.read_text())
            rows = panel["rows"]
            check("rho_panel.five_ordered_seeds", [r["seed"] for r in rows] == list(range(2026121101, 2026121106)))
            check(
                "rho_panel.flags_match_rows",
                all(r["scalar_matches_evaluator"] == (r["verified"] and r["recovered"] == 3) for r in rows),
                sum(1 for r in rows if r["verified"]),
            )
        else:
            panel_record = json.loads((REPO / "benchmarks" / "records" / "20261212T0649Z-fixed-m-rho-seed-panel.json").read_text())
            check(
                "rho_panel.censored_without_fabricated_rows",
                panel_record["commands"][0]["exit"] == -15
                and panel_record["commands"][0]["wall_s"] == 31296.254,
                panel_record["commands"][0],
            )

    import subprocess

    frozen_commits = {
        "FREEZE.sha256": "b58d5db2f79299c405e6eac00608544483b4878a",
        "FREEZE-AMENDED.sha256": "2eee974c6c422217d9dc7c2a348c81aed7abdb43",
        "FREEZE-DIAGNOSTIC.sha256": "134e959cf",
        "FREEZE-COORDINATES.sha256": "6a43cb981",
        "FREEZE-RHO-PANEL.sha256": "5cfe4c1e8",
        "FREEZE-TEST-VISIBILITY.sha256": "3157d4e25",
    }
    for freeze_name, commit in frozen_commits.items():
        for line in (ROOT / freeze_name).read_text().splitlines():
            digest, relative = line.split("  ", 1)
            blob = subprocess.run(
                ["git", "show", f"{commit}:{relative}"], cwd=REPO, capture_output=True, check=True
            ).stdout
            check(f"{freeze_name}:{relative}", hashlib.sha256(blob).hexdigest() == digest, digest)

    svg = ROOT / "REPORT.svg"
    if svg.exists():
        ET.parse(svg)
        check("svg.xml", True, "parsed")
    pdf = ROOT / "REPORT.pdf"
    if pdf.exists():
        from pypdf import PdfReader

        reader = PdfReader(pdf)
        text = "\n".join(page.extract_text() or "" for page in reader.pages)
        check("pdf.pages", len(reader.pages) >= 2, len(reader.pages))
        check("pdf.contains_report", "Fixed-m tensor successor" in text and "native-meter/v1" in text, len(text))
        check("pdf.no_pending", "PENDING_" not in text)

    result = {
        "schema": "fixed-m-tensor.validation/v1",
        "standing": "[pcc:unverified]; producer structural checks, not signed verification",
        "checks": checks,
        "passed": all(bool(c["pass"]) for c in checks),
        "native_cell_sha256": sha(cell_path) if cell_path.exists() else None,
        "report_sha256": sha(ROOT / "REPORT.md"),
        "svg_sha256": sha(svg) if svg.exists() else None,
        "pdf_sha256": sha(pdf) if pdf.exists() else None,
    }
    out = ROOT / "evidence" / "validation.json"
    out.write_text(json.dumps(result, indent=2, sort_keys=True) + "\n")
    print(json.dumps({"passed": result["passed"], "checks": len(checks), "output": str(out)}, indent=2))
    if not result["passed"]:
        sys.exit(1)


if __name__ == "__main__":
    main()
