#!/usr/bin/env python3
"""Record sha256 of every source file the package build reads, plus the scripts and
logs it produces. Run after build_packages.py completes."""
import hashlib
import json
import time
from pathlib import Path

WORK = Path("/home/adamburan/work/ecdb-curve-packages")
REPO = Path("/home/adamburan/cryptanalysis")

SOURCES = [
    REPO / "AGENTS.md",
    REPO / "challenges/ecc/generate.py",
    REPO / "experiments/prime-field-auxiliary-ic/m34-and-3arm-20261119/protocol_and_targets.json",
    REPO / "experiments/prime-field-auxiliary-ic/m34-and-3arm-20261119/REPORT.md",
    REPO / "experiments/ic-candidate-catalog/curves.yaml",
    REPO / "experiments/ic-candidate-catalog/curves.schema.json",
    REPO / "experiments/ic-candidate-catalog/validate_semantics.py",
    REPO / "experiments/s56-integration-20261107/README.md",
    REPO / "experiments/s56-integration-20261107/ecbench-curve.json",
    REPO / "crates/prime-field-auxiliary-ic/Cargo.toml",
    REPO / "crates/prime-field-auxiliary-ic/src/field.rs",
    REPO / "crates/prime-field-auxiliary-ic/examples/m31_public_fixture.rs",
    REPO / "crates/prime-field-auxiliary-ic/src/bin/m31-fast.rs",
    REPO / "suite/src/cli/tools/ic/auxiliary.rs",
]

GENERATED = [
    WORK / "verification/build_packages.py",
    WORK / "verification/rust-check/Cargo.toml",
    WORK / "verification/rust-check/src/main.rs",
    WORK / "verification/logs/build.log",
    WORK / "verification/logs/rust-check.log",
]

def sha256(path: Path) -> str:
    return hashlib.sha256(path.read_bytes()).hexdigest()

def main():
    manifest = {
        "generated_at": time.strftime("%Y-%m-%dT%H:%M:%S%z"),
        "note": "sha256 of every source read by the build, the build scripts, and the logs. "
                "Repository paths are relative to /home/adamburan/cryptanalysis.",
        "sources": {},
        "scripts_and_logs": {},
    }
    for p in SOURCES:
        manifest["sources"][str(p.relative_to(REPO))] = sha256(p)
    for p in GENERATED:
        manifest["scripts_and_logs"][str(p.relative_to(WORK))] = sha256(p)
    out = WORK / "verification/provenance.json"
    out.write_text(json.dumps(manifest, indent=2) + "\n")
    print("wrote", out)
    for k, v in manifest["sources"].items():
        print(f"  {v}  {k}")

if __name__ == "__main__":
    main()
