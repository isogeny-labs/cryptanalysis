#!/usr/bin/env python3
"""Build and receipt the dev-scale F_p trail propagator.

Source identity: experiments/prime-field-m3-cdclt-20261031/fp_trail_propagator/
(own compile receipt per the protocol's cdcl-t-fp route). The CaDiCaL pin is
3.0.1 from arminbiere/cadical tag rel-3.0.1 (same version as the Q1421
precedent); the receipt pins every input by SHA-256.
"""

from __future__ import annotations

import argparse
import hashlib
import json
import platform
import subprocess
from pathlib import Path

HERE = Path(__file__).resolve().parent
DEFAULT_CADICAL = Path.home() / "opt" / "cadical-rel-3.0.1"
RECEIPT = HERE / "compile_receipt.json"


def sha(path: Path) -> str:
    return hashlib.sha256(path.read_bytes()).hexdigest()


def command(cadical: Path) -> list[str]:
    return [
        "c++", "-std=c++20", "-O2", "-Wall", "-Wextra", "-Werror",
        "-I" + str(cadical / "src"), "-I" + str(HERE),
        str(HERE / "fp_trail_solver.cpp"),
        str(cadical / "build" / "libcadical.a"),
        "-pthread", "-o", str(HERE / "fp_trail_solver"),
    ]


def build(cadical: Path) -> dict:
    header = cadical / "src" / "cadical.hpp"
    library = cadical / "build" / "libcadical.a"
    sources = [HERE / "fp_trail_solver.cpp", HERE / "fp_field.hpp"]
    for path in [header, library, *sources]:
        assert path.is_file(), f"missing input: {path}"
    subprocess.run(command(cadical), check=True, capture_output=True, text=True)
    return {
        "kind": "fp_trail_native_compile_receipt/v1",
        "machine": platform.machine(),
        "system": platform.system(),
        "release": platform.release(),
        "compiler_version": subprocess.run(
            ["c++", "--version"], check=True, capture_output=True,
            text=True).stdout.splitlines()[0],
        "cadical_version": subprocess.run(
            [str(cadical / "build" / "cadical"), "--version"], check=True,
            capture_output=True, text=True).stdout.strip(),
        "cadical_header_sha256": sha(header),
        "cadical_library_sha256": sha(library),
        "cadical_source_archive_sha256": sha(
            Path.home() / "opt" / "cadical-rel-3.0.1.tar.gz"),
        "source_sha256": {p.name: sha(p) for p in sources},
        "command": command(cadical),
        "binary_sha256": sha(HERE / "fp_trail_solver"),
    }


def main() -> None:
    parser = argparse.ArgumentParser()
    parser.add_argument("--cadical", type=Path, default=DEFAULT_CADICAL)
    parser.add_argument("--check", action="store_true",
                        help="verify the existing receipt against current files")
    args = parser.parse_args()
    if args.check:
        receipt = json.loads(RECEIPT.read_text())
        assert receipt["binary_sha256"] == sha(HERE / "fp_trail_solver")
        assert receipt["source_sha256"]["fp_trail_solver.cpp"] == sha(HERE / "fp_trail_solver.cpp")
        assert receipt["source_sha256"]["fp_field.hpp"] == sha(HERE / "fp_field.hpp")
        assert receipt["cadical_library_sha256"] == sha(args.cadical / "build" / "libcadical.a")
        print("compile receipt check: PASS")
        return
    receipt = build(args.cadical)
    RECEIPT.write_text(json.dumps(receipt, indent=2, sort_keys=True) + "\n")
    print(f"built fp_trail_solver; receipt: {RECEIPT}")
    print(f"binary sha256: {receipt['binary_sha256']}")


if __name__ == "__main__":
    main()
