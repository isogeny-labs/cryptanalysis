#!/usr/bin/env python3
"""Validate final replay artifacts and write hash manifests."""
from __future__ import annotations

import hashlib
import json
from pathlib import Path
import xml.etree.ElementTree as ET

from pypdf import PdfReader

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]


def sha256(path: Path) -> str:
    h = hashlib.sha256()
    with path.open("rb") as f:
        for chunk in iter(lambda: f.read(1 << 20), b""):
            h.update(chunk)
    return h.hexdigest()


def main() -> None:
    freeze = json.loads((HERE / "FREEZE.json").read_text())
    freeze_checks = {}
    for name, expected in freeze["files"].items():
        path = ROOT / name
        actual = sha256(path) if path.is_file() else None
        freeze_checks[name] = {"expected": expected, "actual": actual, "match": actual == expected}
    raw_files = []
    for path in sorted((HERE / "raw").rglob("*")):
        if path.is_file():
            raw_files.append({"path": str(path.relative_to(ROOT)), "bytes": path.stat().st_size,
                              "sha256": sha256(path)})
    raw_manifest = {"schema": "track26-raw-manifest/v1", "files": raw_files,
                    "pcc_standing": "unverified"}
    raw_manifest_path = HERE / "RAW_MANIFEST.json"
    raw_manifest_path.write_text(json.dumps(raw_manifest, indent=2, sort_keys=True) + "\n")
    analysis = json.loads((HERE / "analysis.json").read_text())
    ET.parse(HERE / "REPORT.svg")
    pdf = PdfReader(str(HERE / "REPORT.pdf"))
    pdf_text = "".join(page.extract_text() or "" for page in pdf.pages)
    required_pdf_text = ["Track 26", "pcc:unverified", "Exact next action"]
    validation = {
        "schema": "track26-replay-validation/v1",
        "pcc_standing": "unverified",
        "independent_verifier": False,
        "freeze_checks": freeze_checks,
        "all_frozen_files_match": all(v["match"] for v in freeze_checks.values()),
        "public_target_count": analysis["panel"]["target_count"],
        "public_target_sha256": analysis["panel"]["public_targets_sha256"],
        "candidate_count": len(json.loads((HERE / "candidate_manifests.json").read_text())),
        "workload_count": len(json.loads((HERE / "workloads.json").read_text())),
        "counts": analysis["counts"],
        "historical_comparison": analysis["historical_comparison"],
        "slope_checks": analysis["slope_checks"],
        "aa": analysis["aa"],
        "replay": analysis["replay"],
        "raw_manifest": "RAW_MANIFEST.json",
        "raw_manifest_sha256": sha256(raw_manifest_path),
        "raw_file_count": len(raw_files),
        "report_md_sha256": sha256(HERE / "REPORT.md"),
        "report_svg_sha256": sha256(HERE / "REPORT.svg"),
        "report_pdf_sha256": sha256(HERE / "REPORT.pdf"),
        "svg_xml_valid": True,
        "pdf_pages": len(pdf.pages),
        "pdf_required_text_present": {s: s in pdf_text for s in required_pdf_text},
        "counter_limit": analysis["counter_limit"],
        "wall_qualification": analysis["wall_qualification"],
        "claim_limit": analysis["claim_limit"],
    }
    (HERE / "VALIDATION.json").write_text(json.dumps(validation, indent=2, sort_keys=True) + "\n")
    print(json.dumps({"raw_files": len(raw_files), "pdf_pages": len(pdf.pages),
                      "all_frozen_files_match": validation["all_frozen_files_match"],
                      "pdf_text": validation["pdf_required_text_present"],
                      "validation_sha256": sha256(HERE / "VALIDATION.json")}))


if __name__ == "__main__":
    main()
