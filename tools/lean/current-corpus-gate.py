#!/usr/bin/env python3
"""Bind the frozen Lean corpus and natively check admitted theorem modules.

The October 21 corpus audit compiled 93 files. Its 97-file bridge remains
byte-for-byte source-bound to the committed receipt; six explicitly rebuilt
files and the PQC assay are separately pinned. New Hecke modules use the
pinned Mathlib workspace, including modules whose recorded build dependencies
override the repository's inherited root pin. The reviewed Hasse-square module
uses its own pinned toolchain. The GLV table budget is bound twice: the
fixed-cap-32 sources, their receipts and the eight-theorem proof stay pinned as
history, and the size-dependent cap selector (`rcap = lg >= 40 ? 128 : 32`) has
its own source pin, 27-theorem proof and negative controls. Other source or pin
changes still fail until native evidence is added here.
"""
from __future__ import annotations

import argparse
import hashlib
import importlib.util
import json
import os
import re
import subprocess
import tempfile
from pathlib import Path

LOADED_GATE_SHA256 = hashlib.sha256(Path(__file__).read_bytes()).hexdigest()
AUDITOR_SHA256 = "c2ba62cad8b2678cd3058489c146ed78b2fe2c4ef5b8c059ae6426e25864c241"
ROOT = Path(__file__).resolve().parents[2]
ARCHIVE = ROOT / "reports/lean-evidence-audit-20261021/evidence/corpus"
INDEX = ARCHIVE / "cryptanalysis-corpus-index-20261021.json"
GLV = ROOT / "experiments/glv-table-rule-confirm-20261022"
ORBIT = ROOT / "experiments/orbit-quotient-summation/lean"
CUBIC = ROOT / "experiments/ghs-sweeper/formal"
CM = ROOT / "experiments/ghs-sweeper/cm-formal"
HECKE_CI = ROOT / "experiments/hecke-432-formal-ci-20261025"
HECKE_TOOLCHAIN = "leanprover/lean4:v4.35.0-rc4"
HECKE_MATHLIB_REV = "021c46bdd042f67b538b9f9871d556a93713a9a9"
# These exact engineering regression lemmas are native-checked, not excluded
# because their historical source lives in a CI evidence packet. Their build
# context is the explicitly recorded, unchanged bounded-witness project.
CORE_COMPATIBILITY_SOURCE = (
    "reports/ci-xedni-proof-elaboration-repair-20261030/"
    "xedni-core-arithmetic-compatibility-controls-20261030.lean"
)
CORE_COMPATIBILITY_SHA256 = "19dd7b84d1d90d5e7eb81efdb84899f8b08370d5c7d87c87052934349b619947"
CORE_COMPATIBILITY_CONTEXT = (
    "experiments/xedni-bounded-witness-20261030/formal/WitnessObstruction.lean"
)
CORE_COMPATIBILITY_THEOREMS = frozenset({
    "constant_bound", "successor_nonzero", "bound_contradiction",
})
KNOWN_LABEL_SOURCE = "docs/known-label-next-leads-20261028/Algebra.lean"
KNOWN_LABEL_SHA256 = "d0e0fa1892bc800999e3b5330f543bf2e99811f607606901f363fce27bcb428d"
KNOWN_LABEL_THEOREMS = frozenset({
    "KnownLabelLeads.triangle_identity",
    "KnownLabelLeads.signed_second_moment",
    "KnownLabelLeads.signed_third_moment",
    "KnownLabelLeads.positive_pair_product",
})
# These are the new check's inputs, not a claim about the producer's environment.
# The original CHECKS.json explicitly says the proposed Lean source was unbuilt.
KNOWN_LABEL_PROJECT_INPUTS = {
    "lean-toolchain": "8f89aa44fccdb1a0b6cc768c7c9f54b94cd40e47a08d582f82d1235f13075cf7",
    "lakefile.toml": "efb8f87487140c5a80d7931e29aff9eda54b008323153887b10a13f2beca3e00",
    "lake-manifest.json": "47af1da86329fd961aed48007fe7e29b9aad28ecbb6f2835938656ecfdb30756",
}
PAIR_INDEX_SOURCE = "docs/known-label-pair-index-20261029/PairIndex.lean"
PAIR_INDEX_SHA256 = "68dd10106b5499ad8b3fba35b95980a5ed1e6c46c0433047e0d5034e90c135c8"
PAIR_INDEX_THEOREMS = frozenset({
    "KnownLabelPairIndex.affine_composition", "KnownLabelPairIndex.affine_path",
    "KnownLabelPairIndex.cycle_constraint", "KnownLabelPairIndex.cycle_recovery",
    "KnownLabelPairIndex.label_recovery", "KnownLabelPairIndex.signed_square",
    "KnownLabelPairIndex.semaev_pair_identity",
})
# Separate maintained replay context for the unchanged recovered H112 source.
# This does not reproduce or revise the historical Lean 4.34.1 build receipt.
H112_SOURCE = "experiments/p3-second-digit-carry-20261101/H112P3SecondDigitCarry.lean"
H112_SHA256 = "0e6a11b4b2735cb8476d11077d70f31c9286d66b99d09ab865c587edf5ae4200"
H112_THEOREMS = frozenset("H112P3SecondDigitCarry." + name for name in (
    "carry_mem_reduction_kernel", "homomorphic_section_carry_zero",
    "digit_recombination", "highDigit_lt", "exact_predicate_supplies_parity",
    "reconstruct_eq", "verified_scalar_unique", "totalCost_bound",
))
H112_MODULE_THEOREMS = H112_THEOREMS | frozenset(
    "H112P3SecondDigitCarry." + name for name in (
        "carry.eq_1", "reconstruct.eq_1", "reconstruct.eq_2", "reconstruct.eq_def",
    ))

CHORD_ORIGIN_SOURCE = "research/xedni_plane_group_20261117/formal/ChordOrigin.lean"
CHORD_ORIGIN_SHA256 = "a39502fa742dea436d8a04c6011c18c8d65fbaf85a1c64a1cdb699a48a01d839"
CHORD_ORIGIN_THEOREMS = frozenset("XedniChordOrigin." + name for name in (
    "shifted_relation_identity", "chord_origin_scalar_identity",
    "shifted_target_linear", "shifted_target_recovers",
))
CHORD_ORIGIN_PROJECT_INPUTS = {
    "lean-toolchain": "8f89aa44fccdb1a0b6cc768c7c9f54b94cd40e47a08d582f82d1235f13075cf7",
    "lakefile.toml": "0b319f57000ee23f5ad7f2b85184945cd153edc39d3ed1f71f435e6b40432d54",
    "lake-manifest.json": "4f5e0931ffce635571fed2a65f8b8f4141a3173308dcd41498f1f5ac2926db4f"
}

HASSE_FORMAL = ROOT / "bindings/rust/curve-audit/formal"
HASSE_SOURCE = "bindings/rust/curve-audit/formal/HasseSquareBounds.lean"
HASSE_SHA256 = "26e3e7bbf28aad0f60f72137fca027427b435f05bcef9f5de5881d7979307c42"
HASSE_UNIQUE_SOURCE = "bindings/rust/curve-audit/formal/HasseUnique.lean"
HASSE_UNIQUE_SHA256 = "f72e23b6d89fa7259b2502348b5af850bc18b8cf5f429b143a7292427358c400"
HASSE_UNIQUE_THEOREMS = frozenset({
    "unique_multiple_in_short_interval",
    "unique_multiple_from_center_bounds",
})
PQC = ROOT / "verification/pqc-assay/lean"
PQC_SOURCE = "verification/pqc-assay/lean/Modarith.lean"
HISTORICAL_GLV_COMMIT = "d488af97a0cae6d7e96686da17aeff2f0db5f29f"
HISTORICAL_GLV_SHA256 = "4ab176d18c6b8b562fb48aba23e67127a61d59e4450a93d781902c47579fac20"
HISTORICAL_GLV_RECEIPT = ROOT / "reports/ghs-pr-1104-main-integration-20261025/prior-live-source-binding.json"
HISTORICAL_GLV_RECEIPT_SHA256 = "bb0abf96c3f9d0d655b88cafafe0c5f50d90a86c9948278381e727ed193ab534"
# The previous live pin (fixed cap 32) stays bound as history; it is replayed,
# with its own negative controls, in addition to the size-dependent live pin.
PRIOR_LIVE_GLV_COMMIT = "8bf648dcbefe7b8131e5fb26909c77e68778332a"
PRIOR_LIVE_GLV_SHA256 = "60796724ef7d7c5b3b7dfd89c29db85d5e188deb247b5d9d0bd69b84551afe20"
# Size-dependent cap selector: `rcap = lg >= 40 ? 128 : 32` (PR 1341).
HISTORICAL_SIZED_GLV_COMMIT = "e71ebecaf3a076590ddd3affa4878b4c80d85095"
HISTORICAL_SIZED_GLV_SHA256 = "e1d624e58c54f25f9225be97481b50c0ed406cedcfdffa8ba66f01a5fbed7f63"
# The eight-theorem fixed-cap TableBudget.lean and its native receipt, and the
# live binding receipt of the previous pin, as they were at LIVE_GLV_COMMIT.
HISTORICAL_TABLEBUDGET_COMMIT = HISTORICAL_SIZED_GLV_COMMIT
# Current C source changed outside the selector; the original sized-cap pin
# remains a separate historical control with its original theorem/receipt.
LIVE_GLV_COMMIT = "77fb8819d2729beb0842c3954dbfcd471e143ca8"
LIVE_GLV_SHA256 = "6d120872c2020870a7fed1f8c28af644a7e31667e7b202986dddbca34772125b"
HISTORICAL_TABLEBUDGET_SHA256 = "823903d27e906feccfe40f29df7feb7a23669b0c96d0bdc1f79ff0e3bddf93b4"
HISTORICAL_TABLEBUDGET_RECEIPT_SHA256 = "90c7c692c62acaadc0e38f837b34224a61d8f480ae376bd1cdc1f716eeed7ab0"
HISTORICAL_TABLEBUDGET_THEOREMS = 8
PRIOR_LIVE_RECEIPT_SHA256 = "8439b5e825d0b845ad1d47d2326990f599176f4fecda13efdd9015365e96f1e1"
TABLEBUDGET_SOURCE = "experiments/glv-table-rule-confirm-20261022/TableBudget.lean"
TABLEBUDGET_SHA256 = "ff60c81349e98cbae472f16873ab63672005b74098721a678fc514425b55448e"
TABLEBUDGET_THEOREMS = 27
DELTA = {
    HASSE_UNIQUE_SOURCE: HASSE_UNIQUE_SHA256,
    "experiments/ghs-sweeper/cm-formal/CubicCM53.lean": "472ed227d624bdeaf14504da82751843dc941e71e74aa4b6fffdddf17562387f",
    "experiments/ghs-sweeper/formal/CubicGluing.lean": "5c62ca3cd27f891ef5930f2fbf0488a23e9e9217ea5a32771744be2ca2f62557",
    "experiments/orbit-quotient-summation/lean/AxiomAudit.lean": "a9dd5996abaa753224d6855d5490a58679c5eb90aa1d9661fdab2dbacbad1374",
    "experiments/orbit-quotient-summation/lean/OrbitPairIndex.lean": "32807cd33bdbed15ac178d40eb18b9d268b11d7db514b196ae515d4caba7acd7",
    TABLEBUDGET_SOURCE: TABLEBUDGET_SHA256,
    PQC_SOURCE: "83c8a9ec8cd48f0c49d686ad551977d170130b06b726cf0bd002227a89036170",
}
DIRECT_LOGS = {
    "orbit-audit.log": "cryptanalysis-orbit-audit-20261021.log",
    "orbit-build.log": "cryptanalysis-orbit-build-20261021.log",
    "binary-build.log": "cryptanalysis-binary-genus2-build-20261021.log",
}


def digest(path: Path) -> str:
    return hashlib.sha256(path.read_bytes()).hexdigest()


def require(ok: bool, message: str) -> None:
    if not ok:
        raise ValueError(message)


def evidence_directory() -> Path:
    """Durable diagnostics, separate from disposable module build directories."""
    root = Path(os.environ.get("LEAN_CORPUS_EVIDENCE_DIR", ROOT / ".lean-corpus-evidence"))
    root.mkdir(parents=True, exist_ok=True)
    return root


def retain_evidence(kind: str, files: dict[str, bytes], metadata: dict) -> Path:
    directory = Path(tempfile.mkdtemp(prefix=kind + "-", dir=evidence_directory()))
    for name, data in files.items():
        (directory / name).write_bytes(data)
    metadata = {**metadata, "files": {
        name: hashlib.sha256(data).hexdigest() for name, data in files.items()}}
    (directory / "record.json").write_text(json.dumps(metadata, indent=2) + "\n")
    print(f"retained {kind} evidence: {directory}", flush=True)
    return directory


def run(args: list[str], *, cwd: Path = ROOT, env: dict | None = None,
        timeout: int = 900, failure_diagnostics: bool = False) -> subprocess.CompletedProcess[str]:
    metadata = {"argv": args, "cwd": str(cwd), "timeout_seconds": timeout,
                "gate_sha256": LOADED_GATE_SHA256,
                "LEAN_PATH": (env or os.environ).get("LEAN_PATH"),
                "github_sha": os.environ.get("GITHUB_SHA")}
    try:
        # Keep original bytes, including invalid UTF-8, before decoding for parsers.
        result = subprocess.run(args, cwd=cwd, env=env, capture_output=True,
                                timeout=timeout, check=False)
    except (subprocess.TimeoutExpired, OSError) as error:
        files = {"stdout.bin": getattr(error, "stdout", None) or b"",
                 "stderr.bin": getattr(error, "stderr", None) or b""}
        retain_evidence("command", files, {**metadata, "returncode": None,
                        "timed_out": isinstance(error, subprocess.TimeoutExpired),
                        "exception": repr(error)})
        raise
    record = retain_evidence("command", {"stdout.bin": result.stdout,
                             "stderr.bin": result.stderr},
                             {**metadata, "returncode": result.returncode,
                              "timed_out": False})
    if result.returncode != 0 and failure_diagnostics:
        # Keep the complete original bytes above. A bounded console tail makes
        # a native compiler failure diagnosable even when artifact downloads
        # are unavailable; it never changes the command result or audit gate.
        for name, data in (("stdout", result.stdout), ("stderr", result.stderr)):
            tail = data[-8192:]
            print(f"failure {name}: last {len(tail)} of {len(data)} raw bytes; "
                  f"complete bytes: {record / (name + '.bin')}", flush=True)
            print(tail.decode("utf-8", errors="backslashreplace"), flush=True)
    require(result.returncode == 0,
            f"{args[0]} exited {result.returncode}; complete diagnostics: {record}")
    return subprocess.CompletedProcess(args, result.returncode,
                                       result.stdout.decode("utf-8"),
                                       result.stderr.decode("utf-8"))


def effective_pin(path: str) -> str:
    directory = (ROOT / path).parent
    while directory != ROOT and not (directory / "lean-toolchain").is_file():
        directory = directory.parent
    pin = directory / "lean-toolchain"
    require(pin.is_file(), f"missing toolchain for {path}")
    return str(pin.relative_to(ROOT))


def check_archive(index: dict, current: dict[str, str]) -> tuple[list[str], dict]:
    require(index["schema"] == "cryptanalysis.lean_corpus_replay.v1", "archive schema changed")
    require(index["tracked_lean_files"] == index["compiled_lean_files"] == 93, "archived corpus not complete")
    require(index["uncompiled_lean_files"] == 0, "archived corpus incomplete")
    require(index["coverage_by_method"] == {
        "pinned experiment check.py": 28,
        "mixed640 Lean build and axiom printout": 17,
        "core Lean build and axiom printout": 24,
        "dependent Lean build and axiom printout": 19,
        "pinned direct or Lake build": 5,
    }, "archived proof method partition changed")
    archived = {row["source"]: row for row in index["files"]}
    require(len(archived) == 93, "duplicate archived source")
    added = set(DELTA) - set(archived)
    require(len(added) == 4 and len(current) == 97 and
            set(current) == set(archived) | added, "current Lean corpus changed")
    reused = sorted(set(archived) - set(DELTA))
    require(len(reused) == 90, "unexpected archive reuse count")
    for path in reused:
        row = archived[path]
        require(current[path] == row["sha256"], f"Lean source changed without native replay: {path}")
        pin = effective_pin(path)
        historical = run(["git", "show", f"{index['source_commit']}:{pin}"]).stdout.encode()
        require((ROOT / pin).read_bytes() == historical, f"effective toolchain changed: {path}")
    for path, expected in DELTA.items():
        require(current.get(path) == expected, f"delta Lean source changed: {path}")

    summaries = {}
    for name, expected in (("mixed640", 17), ("core", 24), ("dependent", 19)):
        file = ARCHIVE / name / "summary.json"
        rows = json.loads(file.read_text())
        require(len(rows) == expected, f"{name} archive row count changed")
        require(all(r["status"] == "PASS" and not r["bad_axioms"] and
                    r["expected_prints"] == r["actual_prints"] for r in rows),
                f"{name} archive has failed or incomplete row")
        for row in rows:
            require(row["sha256"] == archived[row["source"]]["sha256"],
                    f"{name} archive source mismatch")
        summaries[name] = {"rows": expected, "sha256": digest(file)}
    checks_file = ARCHIVE / "experiment-checks.json"
    checks = json.loads(checks_file.read_text())
    require(checks["checks_passed"] == 13 and checks["checks_failed"] == 0 and
            len(checks["checks"]) == 13 and all(c["exit"] == 0 for c in checks["checks"]) and
            checks["unique_lean_sources_covered"] == 28,
            "archived experiment proof checks changed")
    for row in index["files"]:
        if row["method"] == "pinned direct or Lake build":
            for name in row["evidence"].split(" and "):
                path = ARCHIVE / DIRECT_LOGS.get(name, name)
                require(path.is_file() and path.stat().st_size > 0,
                        f"missing direct proof log: {name}")
    return reused, {"index_sha256": digest(INDEX), "group_summaries": summaries,
                    "experiment_checks_sha256": digest(checks_file)}


def check_pqc() -> dict:
    pin = PQC / "lean-toolchain"
    require(effective_pin(PQC_SOURCE) == str(pin.relative_to(ROOT)) and
            pin.read_text().strip() == "leanprover/lean4:v4.34.1",
            "PQC assay Lean toolchain changed")
    with tempfile.TemporaryDirectory(prefix="pqc-lean-gate-") as scratch:
        out = Path(scratch) / "receipt"
        gate = run([str(ROOT / "tools/lean/proof-gate.sh"), "--out", str(out),
                    PQC_SOURCE], timeout=900)
        require(gate.stdout.startswith("PASS "), "PQC standalone gate did not pass")
        slug = "verification_pqc-assay_lean_Modarith_lean"
        receipt = out / slug
        require((receipt / "status").read_text() == "PASS\n", "PQC gate status changed")
        audit = (receipt / "audit.log").read_text()
        checked = [line for line in audit.splitlines()
                   if line.startswith("ok    ") or line.startswith("audited ")]
        expected = [
            "ok    PqcAssay.cAdd64_correct  [propext, Quot.sound]",
            "ok    PqcAssay.cSub64_correct  [propext, Quot.sound]",
            "audited 2 theorems in [Modarith]; 0 failing, 0 trusted (native_decide)",
        ]
        require(checked == expected, "PQC theorem coverage or axiom set changed")
    return {"pqc_axiom_stdout_sha256": hashlib.sha256(
                ("\n".join(expected) + "\n").encode()).hexdigest(),
            "pqc_toolchain_sha256": digest(pin)}


FIXED_CAP_CONTROLS = (
    (b"(12u * (uint64_t)lg)", b"(48u * (uint64_t)lg)"),
    (b"rr * 2 <= 32", b"rr * 2 <= 64"),
)
# One edit each to the divisor, the threshold (both directions), the large and
# the small cap (both directions), and the loop bound that must use `rcap`.
SIZED_CAP_CONTROLS = (
    (b"(12u * (uint64_t)lg)", b"(48u * (uint64_t)lg)"),
    (b"lg >= 40 ?", b"lg >= 41 ?"),
    (b"lg >= 40 ?", b"lg >= 39 ?"),
    (b"? 128 : 32", b"? 64 : 32"),
    (b"? 128 : 32", b"? 256 : 32"),
    (b"? 128 : 32", b"? 128 : 64"),
    (b"? 128 : 32", b"? 128 : 16"),
    (b"rr * 2 <= rcap", b"rr * 2 <= 32"),
    (b"rr * 2 <= rcap", b"rr * 2 <= 128"),
)


def load_glv_binding():
    spec = importlib.util.spec_from_file_location("glv_binding", GLV / "check_lean_source_binding.py")
    require(spec is not None and spec.loader is not None, "GLV validator unavailable")
    binding = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(binding)
    return binding


def glv_selector_negatives(binding, data: bytes, expected_hash: str, *, sized_cap: bool) -> int:
    """Admit the pinned source, refuse every one-edit control and the other rule."""
    binding.require_selector(data, expected_hash, 12, sized_cap)
    controls = SIZED_CAP_CONTROLS if sized_cap else FIXED_CAP_CONTROLS
    for old, new in controls:
        changed = data.replace(old, new)
        require(changed != data, "GLV selector negative control did not change the source")
        try:
            binding.require_selector(changed, hashlib.sha256(changed).hexdigest(), 12, sized_cap)
        except ValueError:
            continue
        raise ValueError("GLV selector negative control admitted")
    try:
        binding.require_selector(data, expected_hash, 12, not sized_cap)
    except ValueError:
        return len(controls) + 1
    raise ValueError("GLV selector admitted under the other cap rule")


def check_glv_historical(binding) -> None:
    """Replay the fixed-cap pin, the eight-theorem source and its native receipt."""
    check = run(["python3", "check_lean_source_binding.py"], cwd=GLV)
    require(check.stdout.encode() == (GLV / "lean-source-binding.json").read_bytes(),
            "GLV historical source binding changed")
    require(digest(HISTORICAL_GLV_RECEIPT) == HISTORICAL_GLV_RECEIPT_SHA256,
            "archived GLV live receipt bytes changed")
    expected_historical = {
        "schema": "glv-table-live-source-binding-v1",
        "source_commit": HISTORICAL_GLV_COMMIT,
        "source_sha256": HISTORICAL_GLV_SHA256,
        "historical_source_commit": binding.CURRENT_SOURCE_COMMIT,
        "historical_source_sha256": binding.CURRENT_SHA256,
        "divisor": 12, "loop_start": 8, "loop_cap": 32,
        "negative_controls_rejected": 2, "result": "pass",
    }
    require(json.loads(HISTORICAL_GLV_RECEIPT.read_text()) == expected_historical,
            "historical GLV live receipt changed")
    glv_selector_negatives(
        binding, run(["git", "show", f"{HISTORICAL_GLV_COMMIT}:src/curve.c"]).stdout.encode(),
        HISTORICAL_GLV_SHA256, sized_cap=False)
    # The previous live pin (fixed cap 32), with its receipt and negative controls.
    glv_selector_negatives(
        binding, run(["git", "show", f"{PRIOR_LIVE_GLV_COMMIT}:src/curve.c"]).stdout.encode(),
        PRIOR_LIVE_GLV_SHA256, sized_cap=False)
    glv_selector_negatives(
        binding, run(["git", "show", f"{HISTORICAL_SIZED_GLV_COMMIT}:src/curve.c"]).stdout.encode(),
        HISTORICAL_SIZED_GLV_SHA256, sized_cap=True)
    prior = f"{HISTORICAL_TABLEBUDGET_COMMIT}:experiments/glv-table-rule-confirm-20261022/"
    prior_receipt = run(["git", "show", prior + "live-source-binding.json"]).stdout.encode()
    require(hashlib.sha256(prior_receipt).hexdigest() == PRIOR_LIVE_RECEIPT_SHA256,
            "previous GLV live receipt bytes changed")
    require(json.loads(prior_receipt) == {
        "schema": "glv-table-live-source-binding-v1",
        "source_commit": PRIOR_LIVE_GLV_COMMIT, "source_sha256": PRIOR_LIVE_GLV_SHA256,
        "historical_source_commit": binding.CURRENT_SOURCE_COMMIT,
        "historical_source_sha256": binding.CURRENT_SHA256,
        "divisor": 12, "loop_start": 8, "loop_cap": 32,
        "negative_controls_rejected": 2, "result": "pass"},
        "previous GLV live receipt changed")
    old_source = run(["git", "show", prior + "TableBudget.lean"]).stdout.encode()
    old_receipt_bytes = run(["git", "show", prior + "lean-receipt.json"]).stdout.encode()
    require(hashlib.sha256(old_source).hexdigest() == HISTORICAL_TABLEBUDGET_SHA256 and
            hashlib.sha256(old_receipt_bytes).hexdigest() == HISTORICAL_TABLEBUDGET_RECEIPT_SHA256,
            "historical eight-theorem GLV source or receipt changed")
    old_receipt = json.loads(old_receipt_bytes)
    require(old_receipt["source_sha256"] == HISTORICAL_TABLEBUDGET_SHA256 and
            old_receipt["exit_code"] == 0 and old_receipt["stderr"] == "",
            "historical GLV native receipt is not a clean pass of the pinned source")
    with tempfile.TemporaryDirectory(prefix="glv-historical-") as scratch:
        (Path(scratch) / "TableBudget.lean").write_bytes(old_source)
        env = dict(os.environ, ELAN_TOOLCHAIN="leanprover/lean4:v4.34.1")
        native = run(["lean", "TableBudget.lean"], cwd=Path(scratch), env=env, timeout=900)
    printed = re.findall(r"^'([^']+)' depends on axioms: \[([^]]*)\]$",
                         native.stdout, re.MULTILINE)
    require(native.stdout == old_receipt["stdout"] and not native.stderr and
            len(printed) == len(re.findall(rb"^theorem\s+\w+", old_source, re.MULTILINE))
            == HISTORICAL_TABLEBUDGET_THEOREMS,
            "historical eight-theorem GLV native replay differs from its receipt")


def check_glv() -> dict:
    binding = load_glv_binding()
    check_glv_historical(binding)
    # Today's live file: the size-dependent cap selector at its pinned commit.
    # The previous (fixed-cap) live pin was replayed above, never overwritten.
    current_live = run(["python3", "check_lean_source_binding.py", "--live"], cwd=GLV)
    require(current_live.stdout.encode() == (GLV / "live-source-binding.json").read_bytes(),
            "current main GLV live receipt changed")
    live_bytes = (ROOT / "src/curve.c").read_bytes()
    pinned_live = run(["git", "show", f"{LIVE_GLV_COMMIT}:src/curve.c"]).stdout.encode()
    require(live_bytes == pinned_live, "live GLV source differs from the new pin")
    controls = glv_selector_negatives(binding, live_bytes, LIVE_GLV_SHA256, sized_cap=True)
    lean_receipt = json.loads((GLV / "lean-receipt.json").read_text())
    require(digest(GLV / "TableBudget.lean") == lean_receipt["source_sha256"] == TABLEBUDGET_SHA256,
            "GLV theorem source differs from native receipt")
    env = dict(os.environ, ELAN_TOOLCHAIN="leanprover/lean4:v4.34.1")
    native = run(["lean", "TableBudget.lean"], cwd=GLV, env=env, timeout=900)
    require(native.stdout == lean_receipt["stdout"] and
            native.stderr == lean_receipt["stderr"] and lean_receipt["exit_code"] == 0,
            "GLV native output differs from receipt")
    printed = re.findall(r"^'([^']+)' depends on axioms: \[([^]]*)\]$",
                         native.stdout, re.MULTILINE)
    declared = {"GlvTableBudget." + name for name in
                re.findall(r"^theorem\s+(\w+)", (GLV / "TableBudget.lean").read_text(), re.MULTILINE)}
    require(len(printed) == len(declared) == TABLEBUDGET_THEOREMS and
            {name for name, _ in printed} == declared and
            all({axiom.strip() for axiom in names.split(",") if axiom.strip()}
                <= {"propext", "Quot.sound"} for _, names in printed),
            "GLV theorem coverage or axiom set changed")
    return {"stdout": native.stdout, "negative_controls": controls}


def check_delta() -> dict:
    require((ROOT / "lean-toolchain").read_text().strip() == "leanprover/lean4:v4.34.1",
            "root Lean toolchain changed")
    # HasseUnique left the 2021 frozen archive when centered-interval
    # uniqueness was proved; keep its bytes and native axiom audit pinned.
    unique = ROOT / HASSE_UNIQUE_SOURCE
    require(digest(unique) == HASSE_UNIQUE_SHA256,
            "Hasse uniqueness source changed without review")
    unique_source = unique.read_text()
    require(not re.search(r"\b(?:sorry|admit|sorryAx|native_decide|axiom)\b", unique_source),
            "forbidden proof escape in Hasse uniqueness source")
    unique_declared = re.findall(r"^theorem\s+(\w+)", unique_source, re.MULTILINE)
    unique_requested = re.findall(r"^#print axioms\s+(\w+)", unique_source, re.MULTILINE)
    require(len(unique_declared) == len(set(unique_declared)) and
            set(unique_declared) == set(unique_requested) == HASSE_UNIQUE_THEOREMS,
            "Hasse uniqueness declaration or axiom printout coverage changed")
    with tempfile.TemporaryDirectory(prefix="hasse-unique-") as temporary:
        unique_env = {**os.environ, "LEAN_PATH": temporary}
        unique_built = run(["lean", "-o", str(Path(temporary) / "HasseUnique.olean"),
                            "HasseUnique.lean"], cwd=HASSE_FORMAL, env=unique_env, timeout=900)
        unique_printed = re.findall(r"^'CurveAudit\.([^']+)' depends on axioms: \[([^]]*)\]$",
                                    unique_built.stdout, re.MULTILINE)
        require(len(unique_printed) == len(HASSE_UNIQUE_THEOREMS) and
                {name for name, _ in unique_printed} == HASSE_UNIQUE_THEOREMS and
                all({axiom.strip() for axiom in names.split(",") if axiom.strip()}
                    <= {"propext", "Classical.choice", "Quot.sound"}
                    for _, names in unique_printed),
                "Hasse uniqueness native axiom printout changed")
        unique_audit = run(["lean", "--run", str(ROOT / "tools/lean/AuditAxioms.lean"),
                            "HasseUnique"], cwd=HASSE_FORMAL, env=unique_env, timeout=900)
        unique_audited = [line for line in unique_audit.stdout.splitlines()
                          if line.startswith("ok    ") or line.startswith("audited ")]
        require(len(unique_audited) == len(HASSE_UNIQUE_THEOREMS) + 1 and
                unique_audited[-1] ==
                "audited 2 theorems in [HasseUnique]; 0 failing, 0 trusted (native_decide)",
                "Hasse uniqueness transitive theorem audit changed")
    require((ORBIT / "lean-toolchain").read_text().strip() == "leanprover/lean4:v4.34.1",
            "Orbit Lean toolchain changed")
    orbit = run([str(ORBIT / "check.sh")], timeout=900)
    expected_orbit = [
        "'OrbitQuotient.mem_pairTotals_iff' depends on axioms: [propext, Quot.sound]",
        "'OrbitQuotient.triple_matches_iff_pair_lookup' depends on axioms: [propext, Quot.sound]",
        "'OrbitQuotient.quadruple_matches_iff_two_pair_lookup' depends on axioms: [propext, Quot.sound]",
    ]
    require(orbit.stdout.splitlines()[-3:] == expected_orbit, "Orbit axiom output changed")
    require(not orbit.stderr.strip(), "Orbit build wrote stderr")
    # `check.sh` also prints Lake's build progress, which differs between a
    # cached local build and a fresh CI runner. The three checked axiom lines
    # are the source-bound proof evidence; bind only those stable lines.
    orbit_axioms = "\n".join(expected_orbit) + "\n"
    glv = check_glv()
    require((CUBIC / "lean-toolchain").read_text().strip() == "leanprover/lean4:v4.34.1",
            "Cubic gluing Lean toolchain changed")
    require(json.loads((CUBIC / "lake-manifest.json").read_text())["packages"] == [],
            "Cubic gluing dependency set changed")
    run(["lake", "build"], cwd=CUBIC)
    cubic = run(["lake", "env", "lean", "CubicGluing.lean"], cwd=CUBIC)
    names = {"coefficient_injectivity", "frobenius_stability", "basis_isotropy",
             "coordinate_transversality", "determinant_binding"}
    expected_cubic = {
        f"'CubicGluing.{name}' depends on axioms: [propext]" for name in names}
    require(set(cubic.stdout.splitlines()) == expected_cubic and not cubic.stderr,
            "Cubic gluing theorem printout or foundations changed")
    declared_cubic = set(re.findall(r"^theorem\s+(\w+)",
                                   (CUBIC / "CubicGluing.lean").read_text(), re.MULTILINE))
    require(declared_cubic == names, "Cubic gluing declaration coverage changed")
    audit = run(["lake", "env", "lean", "--run",
                 str(ROOT / "tools/lean/AuditAxioms.lean"), "CubicGluing"], cwd=CUBIC)
    audited = [line for line in audit.stdout.splitlines()
               if line.startswith("ok    ") or line.startswith("audited ")]
    require(len(audited) == 9 and
            audited[-1] == "audited 8 theorems in [CubicGluing]; 0 failing, 0 trusted (native_decide)",
            "Cubic gluing transitive theorem audit changed")
    require((CM / "lean-toolchain").read_text().strip() == "leanprover/lean4:v4.34.1",
            "CM arithmetic Lean toolchain changed")
    require(json.loads((CM / "lake-manifest.json").read_text())["packages"] == [],
            "CM arithmetic dependency set changed")
    run(["lake", "build"], cwd=CM)
    cm = run(["lake", "env", "lean", "CubicCM53.lean"], cwd=CM)
    cm_names = {"sorted_bounds", "finite_exclusion", "no_admissible_partition", "no_cube_trace"}
    cm_expected = {
        "'CubicCM53.sorted_bounds' depends on axioms: [propext, Classical.choice, Quot.sound]",
        "'CubicCM53.no_admissible_partition' depends on axioms: [propext, Classical.choice, Quot.sound]",
        "'CubicCM53.finite_exclusion' does not depend on any axioms",
        "'CubicCM53.no_cube_trace' does not depend on any axioms",
    }
    require(set(cm.stdout.splitlines()) == cm_expected and not cm.stderr,
            "CM arithmetic theorem printout or foundations changed")
    require(set(re.findall(r"^theorem\s+(\w+)", (CM / "CubicCM53.lean").read_text(), re.MULTILINE)) == cm_names,
            "CM arithmetic theorem coverage changed")
    cm_audit = run(["lake", "env", "lean", "--run",
                    str(ROOT / "tools/lean/AuditAxioms.lean"), "CubicCM53"], cwd=CM)
    cm_audited = [line for line in cm_audit.stdout.splitlines()
                  if line.startswith("ok    ") or line.startswith("audited ")]
    require(len(cm_audited) == 6 and
            cm_audited[-1] == "audited 5 theorems in [CubicCM53]; 0 failing, 0 trusted (native_decide)",
            "CM arithmetic transitive audit changed")
    pqc = check_pqc()
    return {"hasse_unique_audit_sha256": hashlib.sha256(("\n".join(unique_audited) + "\n").encode()).hexdigest(),
            "orbit_axiom_stdout_sha256": hashlib.sha256(orbit_axioms.encode()).hexdigest(),
            "glv_axiom_stdout_sha256": hashlib.sha256(glv["stdout"].encode()).hexdigest(),
            "glv_receipt_sha256": digest(GLV / "lean-receipt.json"),
            "glv_historical_live_source_sha256": HISTORICAL_GLV_SHA256,
            "glv_historical_live_receipt_sha256": digest(HISTORICAL_GLV_RECEIPT),
            "glv_live_binding_receipt_sha256": digest(GLV / "live-source-binding.json"),
            "glv_live_source_commit": LIVE_GLV_COMMIT,
            "glv_live_source_sha256": LIVE_GLV_SHA256,
            "glv_prior_live_source_commit": PRIOR_LIVE_GLV_COMMIT,
            "glv_prior_live_source_sha256": PRIOR_LIVE_GLV_SHA256,
            "glv_prior_live_receipt_sha256": PRIOR_LIVE_RECEIPT_SHA256,
            "glv_selector_negative_controls": glv["negative_controls"],
            "glv_theorems": TABLEBUDGET_THEOREMS,
            "glv_historical_tablebudget_sha256": HISTORICAL_TABLEBUDGET_SHA256,
            "glv_historical_tablebudget_receipt_sha256": HISTORICAL_TABLEBUDGET_RECEIPT_SHA256,
            "glv_historical_tablebudget_theorems": HISTORICAL_TABLEBUDGET_THEOREMS,
            "cubic_axiom_stdout_sha256": hashlib.sha256(cubic.stdout.encode()).hexdigest(),
            "cubic_transitive_audit_sha256": hashlib.sha256(("\n".join(audited)+"\n").encode()).hexdigest(),
            "cm_axiom_stdout_sha256": hashlib.sha256(cm.stdout.encode()).hexdigest(),
            "cm_transitive_audit_sha256": hashlib.sha256(("\n".join(cm_audited)+"\n").encode()).hexdigest(),
            **pqc}


def reviewed_quartic_sources() -> dict[str, str]:
    """Bind the original locations and build pins of the reviewed certificates."""
    file = ROOT / "tools/ci/quartic_certificates.json"
    if not file.is_file():
        return {}
    manifest = json.loads(file.read_text())
    require(manifest["schema"] == "quartic-certificate-replay/v1" and
            manifest["toolchain"] == HECKE_TOOLCHAIN and
            manifest["mathlib"] == HECKE_MATHLIB_REV and
            manifest["project"] == str(HECKE_CI.relative_to(ROOT)),
            "reviewed quartic build pins changed")
    rows = manifest["formal"]
    sources = {row["path"]: row["sha256"] for row in rows}
    require(len(sources) == len(rows) == 37,
            "reviewed quartic source inventory changed")
    for path, expected in sources.items():
        relative = Path(path)
        require(not relative.is_absolute() and ".." not in relative.parts and
                path.startswith("experiments/hecke-432-") and
                path.endswith(".lean") and
                manifest["inputs"].get(path) == expected,
                f"invalid reviewed quartic source binding: {path}")
    for name in ("lean-toolchain", "lake-manifest.json", "lakefile.toml"):
        path = HECKE_CI / name
        require(digest(path) == manifest["inputs"].get(str(path.relative_to(ROOT))),
                f"reviewed quartic project input changed: {name}")
    return sources


def check_reviewed_quartic(path: str, expected: str, lean_path: str) -> str:
    return check_pinned_mathlib_source(path, expected, lean_path,
                                      label="reviewed quartic")


def check_chord_origin(lean_path: str) -> str:
    """Audit four algebra identities; concrete good-reduction geometry is separate."""
    def project_guard() -> None:
        check_known_label_project_inputs()
        for name, expected in CHORD_ORIGIN_PROJECT_INPUTS.items():
            file = (ROOT / CHORD_ORIGIN_SOURCE).parent / name
            require(not file.is_symlink() and digest(file) == expected,
                    f"chord-origin original project input changed: {name}")
    project_guard()
    checked = check_pinned_mathlib_source(
        CHORD_ORIGIN_SOURCE, CHORD_ORIGIN_SHA256, lean_path,
        label="chord-origin algebra", exact_names=CHORD_ORIGIN_THEOREMS,
        expected_theorems=4, exact_module_theorems=CHORD_ORIGIN_THEOREMS)
    project_guard()
    return checked


def check_h112_interface(lean_path: str) -> str:
    """Fresh compatibility replay, including all four generated equation theorems."""
    def project_guard() -> None:
        for name, expected in KNOWN_LABEL_PROJECT_INPUTS.items():
            file = HECKE_CI / name
            require(not file.is_symlink() and digest(file) == expected,
                    f"H112 maintained project input changed: {name}")
    project_guard()
    checked = check_pinned_mathlib_source(
        H112_SOURCE, H112_SHA256, lean_path, label="H112 maintained interface",
        exact_names=H112_THEOREMS, expected_theorems=8,
        exact_module_theorems=H112_MODULE_THEOREMS)
    project_guard()
    return checked


def check_known_label_algebra(lean_path: str) -> str:
    """Check the fixed proposed ring lemmas; no elliptic-group bridge is asserted."""
    check_known_label_project_inputs()
    checked = check_pinned_mathlib_source(
        KNOWN_LABEL_SOURCE, KNOWN_LABEL_SHA256, lean_path,
        label="known-label", exact_names=KNOWN_LABEL_THEOREMS,
        expected_theorems=4)
    check_known_label_project_inputs()
    return checked


def check_known_label_project_inputs() -> None:
    """Bind workspace input bytes before and after the native commands."""
    for name, expected in KNOWN_LABEL_PROJECT_INPUTS.items():
        file = HECKE_CI / name
        require(not file.is_symlink() and digest(file) == expected,
                f"known-label project input changed: {name}")


def check_pair_index_algebra(lean_path: str) -> str:
    """Build the new path/cycle and addition lemmas without changing old pins."""
    check_known_label_project_inputs()
    checked = check_pinned_mathlib_source(
        PAIR_INDEX_SOURCE, PAIR_INDEX_SHA256, lean_path,
        label="known-label-pair-index", exact_names=PAIR_INDEX_THEOREMS,
        expected_theorems=7)
    check_known_label_project_inputs()
    return checked


def collect_elaborated_types(path: str, names: frozenset[str],
                             scratch: str, lean_path: str) -> str:
    """Import the freshly built module and retain actual native type output.

    Header checks establish output completeness, not semantic fidelity. The
    frozen producer source is never edited to add printing commands.
    """
    parts = Path(path).with_suffix("").parts
    require(parts and all(re.fullmatch(r"[A-Za-z0-9_-]+", p) for p in parts),
            "invalid module path for type collection")
    require(names and all(re.fullmatch(r"[A-Za-z_][A-Za-z0-9_.]*", n) for n in names),
            "invalid theorem names for type collection")
    module = ".".join(f"«{part}»" for part in parts)
    wrapper = (f"import {module}\n"
               "set_option pp.universes true\n"
               "set_option pp.explicit true\n"
               "set_option pp.fullNames true\n" +
               "".join(f"#check @{name}\n" for name in sorted(names)))
    file = Path(scratch) / "CollectedTypes.lean"
    file.write_text(wrapper)
    retain_evidence("type-wrapper", {"CollectedTypes.lean": wrapper.encode()},
                    {"module": path, "names": sorted(names)})
    env = {**os.environ, "LEAN_PATH": scratch + os.pathsep + lean_path}
    result = run(["lean", str(file)], cwd=HECKE_CI, env=env)
    retain_evidence("type-output", {"stdout.txt": result.stdout.encode()},
                    {"module": path, "names": sorted(names)})
    found = re.findall(
        r"^@?([A-Za-z_][A-Za-z0-9_.]*?)(?:\.\{[^{}]+\})?\s*:\s*\S",
        result.stdout, re.MULTILINE)
    require(len(found) == len(names) and set(found) == names,
            f"incomplete native elaborated types in {path}")
    require(file.read_text() == wrapper, "type wrapper changed during collection")
    print("BEGIN NATIVE ELABORATED TYPES", flush=True)
    print(json.dumps({"module": path, "names": sorted(names),
                      "wrapper_sha256": hashlib.sha256(wrapper.encode()).hexdigest(),
                      "stdout_sha256": hashlib.sha256(result.stdout.encode()).hexdigest()}),
          flush=True)
    print(wrapper, end="", flush=True)
    print(result.stdout, end="", flush=True)
    print("END NATIVE ELABORATED TYPES", flush=True)
    return result.stdout


def compiled_identity(output: Path) -> dict[str, str]:
    """Bind the primary object and any Lean sidecars; this is a boundary check."""
    require(output.is_file() and not output.is_symlink(),
            "compiled object missing or symlinked")
    files = [output, *sorted(output.parent.glob(output.name + ".*"))]
    require(all(p.is_file() and not p.is_symlink() for p in files),
            "compiled sidecar missing or symlinked")
    return {p.name: digest(p) for p in files}


def check_compiled_identity(output: Path, expected: dict[str, str]) -> None:
    require(compiled_identity(output) == expected, "compiled object changed between phases")


def code_without_comments(source):
    """Ignore nested Lean comments while preserving strings and line positions."""
    result, index, depth = [], 0, 0
    while index < len(source):
        if depth:
            if source.startswith("/-", index):
                depth += 1
                index += 2
            elif source.startswith("-/", index):
                depth -= 1
                index += 2
            else:
                result.append("\n" if source[index] == "\n" else " ")
                index += 1
        elif source.startswith("/-", index):
            result.append(" ")
            depth = 1
            index += 2
        elif source.startswith("--", index):
            end = source.find("\n", index)
            index = len(source) if end < 0 else end
        elif source[index] == '"':
            result.append(source[index])
            index += 1
            while index < len(source):
                char = source[index]
                result.append(char)
                index += 1
                if char == "\\" and index < len(source):
                    result.append(source[index])
                    index += 1
                elif char == '"':
                    break
        else:
            result.append(source[index])
            index += 1
    require(depth == 0, "unterminated Lean comment")
    return "".join(result)


def check_pinned_mathlib_source(path: str, expected: str, lean_path: str, *,
                               label: str, exact_names: frozenset[str] | None = None,
                               expected_theorems: int | None = None,
                               exact_module_theorems: frozenset[str] | None = None) -> str:
    """Compile original bytes; audit requested declarations and non-internal theorems."""
    file = ROOT / path
    require(file.resolve().is_relative_to(ROOT.resolve()) and not file.is_symlink(),
            f"{label} source escapes repository: {path}")
    require(digest(file) == expected, f"{label} source changed: {path}")
    source = file.read_text()
    require(not re.search(r"\b(?:sorry|admit|sorryAx|native_decide|axiom)\b", code_without_comments(source)),
            f"forbidden proof escape in {path}")
    requested = re.findall(r"^#print axioms\s+([\w.]+)\s*$", source, re.MULTILINE)
    require(requested and len(requested) == len(set(requested)),
            f"missing or duplicate declaration audit in {path}")
    auditor = ROOT / "tools/lean/AuditHeckeAxioms.lean"
    if exact_names is not None:
        require(auditor.is_file() and not auditor.is_symlink() and
                digest(auditor) == AUDITOR_SHA256, "runtime auditor changed")
        binding = retain_evidence("module-inputs", {
            "Source.lean": file.read_bytes(),
            "AuditHeckeAxioms.lean": auditor.read_bytes(),
            **{name: (HECKE_CI / name).read_bytes() for name in KNOWN_LABEL_PROJECT_INPUTS},
        }, {"source": path, "source_sha256": expected,
            "gate_sha256": LOADED_GATE_SHA256, "auditor_sha256": AUDITOR_SHA256,
            "trust_boundary": "Point-in-time hashes, not protection against transient edits; "
                              "trust Lean executable, dependencies/cache and runner integrity"})
        audit_input = binding / "AuditHeckeAxioms.lean"
    else:
        audit_input = auditor
    with tempfile.TemporaryDirectory(prefix="mathlib-corpus-") as scratch:
        output = Path(scratch) / Path(path).with_suffix(".olean")
        output.parent.mkdir(parents=True)
        result = run(["lake", "env", "lean", "-R", str(ROOT), "-o", str(output),
                      str(file)], cwd=HECKE_CI, timeout=900)
        printed = re.findall(r"^'([^']+)' depends on axioms: \[([^]]*)\]$",
                             result.stdout, re.MULTILINE)
        free = re.findall(r"^'([^']+)' does not depend on any axioms$",
                          result.stdout, re.MULTILINE)
        names = [name for name, _ in printed] + free
        require(len(names) == len(requested) and
                {name.rsplit(".", 1)[-1] for name in names} ==
                {name.rsplit(".", 1)[-1] for name in requested},
                f"incomplete native declaration audit in {path}")
        if exact_names is not None:
            require(len(names) == len(exact_names) and set(names) == exact_names,
                    f"native theorem identities changed in {path}")
        require(all({a.strip() for a in axs.split(",") if a.strip()} <=
                    {"propext", "Classical.choice", "Quot.sound"}
                    for _, axs in printed), f"unexpected foundation in {path}")
        object_identity = None
        if exact_names is not None:
            object_identity = compiled_identity(output)
            retain_evidence("compiled-object", {}, {"module": path,
                            "sha256": object_identity, "source_sha256": expected,
                            "gate_sha256": LOADED_GATE_SHA256,
                            "auditor_sha256": AUDITOR_SHA256})
            require(digest(auditor) == digest(audit_input) == AUDITOR_SHA256,
                    "runtime auditor changed")
        env = {**os.environ, "LEAN_PATH": scratch + os.pathsep + lean_path}
        audit = run(["lean", "--run", str(audit_input),
                     path[:-5].replace("/", ".")], cwd=HECKE_CI, env=env)
        if object_identity is not None:
            check_compiled_identity(output, object_identity)
            require(digest(auditor) == digest(audit_input) == AUDITOR_SHA256,
                    "runtime auditor changed")
        print(result.stdout, end="", flush=True)
        print(audit.stdout, end="", flush=True)
        summary = re.findall(r"^audited ([1-9][0-9]*) theorems; 0 failing, 0 trusted$",
                             audit.stdout, re.MULTILINE)
        require(len(summary) == 1 and
                len(re.findall(r"^ok    ", audit.stdout, re.MULTILINE)) == int(summary[0]),
                f"incomplete exhaustive theorem audit in {path}")
        if expected_theorems is not None:
            require(len(requested) == expected_theorems and
                    int(summary[0]) == (len(exact_module_theorems)
                                        if exact_module_theorems is not None else expected_theorems),
                    f"reviewed theorem count changed in {path}")
        if exact_module_theorems is not None:
            audited_names = set(re.findall(r"^ok    (\S+)  \[", audit.stdout, re.MULTILINE))
            require(len(re.findall(r"^ok    ", audit.stdout, re.MULTILINE)) == len(exact_module_theorems)
                    and audited_names == exact_module_theorems,
                    f"native module theorem identities changed in {path}")
        if exact_names is not None:
            audited_names = set(re.findall(r"^ok    (\S+)  \[", audit.stdout, re.MULTILINE))
            require(exact_names <= audited_names,
                    f"named theorems missing from module audit in {path}")
        print(f"{label} native audit: {path}: {len(requested)} declarations, "
              f"{summary[0]} theorems", flush=True)
        require(digest(file) == expected, f"{label} source changed during audit: {path}")
        if exact_names is not None:
            check_compiled_identity(output, object_identity)
            collect_elaborated_types(path, exact_module_theorems or exact_names, scratch, lean_path)
            check_compiled_identity(output, object_identity)
            require(digest(auditor) == digest(audit_input) == AUDITOR_SHA256,
                    "runtime auditor changed")
    require(digest(file) == expected, f"{label} source changed during audit: {path}")
    return expected


def check_new_hecke(paths: set[str]) -> dict[str, str]:
    """Build every added Hecke source; never admit an unbuilt corpus addition."""
    if not paths:
        return {}
    require(HECKE_CI.joinpath("lean-toolchain").read_text().strip() ==
            HECKE_TOOLCHAIN, "Hecke Lean toolchain changed")
    manifest = json.loads(HECKE_CI.joinpath("lake-manifest.json").read_text())
    mathlib = [p for p in manifest["packages"] if p["name"] == "mathlib"]
    require(len(mathlib) == 1 and
            mathlib[0]["rev"] == HECKE_MATHLIB_REV,
            "Hecke Mathlib revision changed")
    reviewed = reviewed_quartic_sources()
    lean_path = run(["lake", "env", "printenv", "LEAN_PATH"], cwd=HECKE_CI).stdout.strip()
    checked = {}
    for path in sorted(paths):
        if path == CHORD_ORIGIN_SOURCE:
            checked[path] = check_chord_origin(lean_path)
            continue
        if path == H112_SOURCE:
            checked[path] = check_h112_interface(lean_path)
            continue
        if path == KNOWN_LABEL_SOURCE:
            checked[path] = check_known_label_algebra(lean_path)
            continue
        if path in reviewed:
            checked[path] = check_reviewed_quartic(path, reviewed[path], lean_path)
            continue
        if path == PAIR_INDEX_SOURCE:
            checked[path] = check_pair_index_algebra(lean_path)
            continue
        context = path
        if path == CORE_COMPATIBILITY_SOURCE:
            require(digest(ROOT / path) == CORE_COMPATIBILITY_SHA256,
                    "core compatibility source changed without native review")
            context = CORE_COMPATIBILITY_CONTEXT
        recorded_formal = context.startswith("experiments/xedni-") and "/formal/" in context
        require((context.startswith("experiments/hecke-") or recorded_formal) and
                "/formal/" in context and path.endswith(".lean"),
                f"unreviewed Lean corpus addition: {path}")
        if recorded_formal:
            # A non-Hecke formalization is admitted only with an explicit
            # dependency record naming the shared reviewed workspace.
            dependencies = (ROOT / context).parent / "DEPENDENCIES.json"
            require(dependencies.is_file(),
                    f"recorded build dependencies missing: {path}")
            recorded = json.loads(dependencies.read_text())
            require((recorded.get("lean_toolchain") or recorded.get("toolchain")) ==
                    HECKE_TOOLCHAIN and
                    (recorded.get("mathlib_revision") or recorded.get("mathlib_git_rev") or
                     recorded.get("mathlib_rev")) == HECKE_MATHLIB_REV,
                    f"recorded build dependencies changed: {path}")
        pin = ROOT / effective_pin(context)
        if pin.read_text().strip() != HECKE_TOOLCHAIN:
            # Some archived Hecke sources have no local lean-toolchain file.
            # Their build records explicitly name the shared Mathlib workspace;
            # do not treat the inherited root pin as their build environment.
            require(pin == ROOT / "lean-toolchain",
                    f"Hecke theorem toolchain changed: {path}")
            dependencies = (ROOT / context).parent / "DEPENDENCIES.json"
            require(dependencies.is_file(),
                    f"Hecke build dependencies missing: {path}")
            recorded = json.loads(dependencies.read_text())
            require(recorded.get("lean_toolchain") == HECKE_TOOLCHAIN and
                    (recorded.get("mathlib_revision") or
                     recorded.get("mathlib_git_rev")) == HECKE_MATHLIB_REV,
                    f"Hecke recorded build dependencies changed: {path}")
        source = (ROOT / path).read_text()
        require(not re.search(r"\b(?:sorry|admit|sorryAx|native_decide|axiom)\b", source),
                f"forbidden proof escape in {path}")
        declared = re.findall(r"^[ \t]*(?:theorem|lemma)\s+(\w+)", source, re.MULTILINE)
        requested = re.findall(r"^#print axioms\s+([\w.]+)", source, re.MULTILINE)
        if path == CORE_COMPATIBILITY_SOURCE:
            require(set(declared) == CORE_COMPATIBILITY_THEOREMS,
                    "core compatibility declaration coverage changed")
        require(declared and len(declared) == len(set(declared)) and
                set(declared) == {name.rsplit(".", 1)[-1] for name in requested} and
                len(declared) == len(requested),
                f"incomplete declaration audit in {path}")
        print(f"compiling current proof source: {path}", flush=True)
        result = run(["lake", "env", "lean", "-R", str(ROOT), str(ROOT / path)],
                     cwd=HECKE_CI, timeout=900, failure_diagnostics=True)
        printed = re.findall(r"^'([^']+)' depends on axioms: \[([^]]*)\]$",
                             result.stdout, re.MULTILINE)
        axiom_free = re.findall(r"^'([^']+)' does not depend on any axioms$",
                                result.stdout, re.MULTILINE)
        printed_names = [name for name, _ in printed] + axiom_free
        require(len(printed_names) == len(declared) and
                {name.rsplit(".", 1)[-1] for name in printed_names} == set(declared),
                f"incomplete native axiom output for {path}")
        require(all({axiom.strip() for axiom in names.split(",") if axiom.strip()}
                    <= {"propext", "Classical.choice", "Quot.sound"}
                    for _, names in printed),
                f"unexpected foundation in {path}")
        # Keep validated native foundation outputs readable in the job log as
        # well as the complete retained command evidence, including on success.
        print(f"verified native axiom outputs: {path}", flush=True)
        for line in result.stdout.splitlines():
            if re.fullmatch(r"'[^']+' (?:depends on axioms: \[[^]]*\]|does not depend on any axioms)", line):
                print(line, flush=True)
        checked[path] = digest(ROOT / path)
    return checked


def check_new_hasse() -> str:
    """Rebuild the source-bound Nat bridge and audit its transitive axioms."""
    require((HASSE_FORMAL / "lean-toolchain").read_text().strip() ==
            "leanprover/lean4:v4.34.1", "Hasse theorem toolchain changed")
    source = (ROOT / HASSE_SOURCE).read_text()
    require(digest(ROOT / HASSE_SOURCE) == HASSE_SHA256,
            "Hasse theorem source changed without review")
    require(not re.search(r"\b(?:sorry|admit|sorryAx|native_decide|axiom)\b", source),
            "forbidden proof escape in Hasse theorem source")
    declared = set(re.findall(r"^theorem\s+(\w+)", source, re.MULTILINE))
    requested = re.findall(r"^#print axioms\s+(\w+)", source, re.MULTILINE)
    require(declared == {
        "squared_deviations_have_short_sum",
        "unique_multiple_from_squared_center_bounds",
        "unsignedDelta_center_bounds",
        "unique_multiple_from_hasse_squared_checks",
    } and len(requested) == len(declared) and set(requested) == declared,
            "Hasse theorem declaration or axiom printout coverage changed")
    with tempfile.TemporaryDirectory(prefix="hasse-corpus-") as temporary:
        env = {**os.environ, "LEAN_PATH": temporary}
        run(["lean", "-o", str(Path(temporary) / "HasseUnique.olean"),
             "HasseUnique.lean"], cwd=HASSE_FORMAL, env=env)
        built = run(["lean", "-o", str(Path(temporary) / "HasseSquareBounds.olean"),
                     "HasseSquareBounds.lean"], cwd=HASSE_FORMAL, env=env)
        printed = re.findall(r"^'CurveAudit\.([^']+)' depends on axioms: \[([^]]*)\]$",
                             built.stdout, re.MULTILINE)
        require(len(printed) == len(declared) and
                {name for name, _ in printed} == declared and
                all({axiom.strip() for axiom in names.split(",") if axiom.strip()}
                    <= {"propext", "Classical.choice", "Quot.sound"}
                    for _, names in printed),
                "Hasse native axiom printout changed")
        audit = run(["lean", "--run", str(ROOT / "tools/lean/AuditAxioms.lean"),
                     "HasseSquareBounds"], cwd=HASSE_FORMAL, env=env)
        audited = [line for line in audit.stdout.splitlines()
                   if line.startswith("ok    ") or line.startswith("audited ")]
        require(len(audited) == 6 and
                audited[-1] ==
                "audited 5 theorems in [HasseSquareBounds]; 0 failing, 0 trusted (native_decide)",
                "Hasse transitive theorem audit changed")
    return HASSE_SHA256


# Self-contained core-Lean Lake projects: no Mathlib or any other dependency,
# their own pinned toolchain, every tracked module built natively and every
# theorem axiom-audited from a `#print axioms` line in its own source. A pin
# change here is a gate change (AGENTS.md, "Mathematical results should
# include Lean proofs").
CORE_LEAN_PROJECTS = {
    "research/handbook-ff-ic-ideas-20261103/formal": {
        "toolchain": "leanprover/lean4:v4.34.1",
        "library": "HandbookIC",
    },
    "research/base-point-independence-20261108/formal": {
        "toolchain": "leanprover/lean4:v4.34.1",
        "library": "BasePointIndependence",
    },
    "research/xedni_rank_decay_20261118/formal": {
        "toolchain": "leanprover/lean4:v4.34.1",
        "library": "XedniRankClassification",
    },
    "research/gluing_conservation_pure_ic_20261210/lean": {
        "toolchain": "leanprover/lean4:v4.36.0",
        "library": "GluingConservationPureIC",
    },
    "research/gluing_conservation_pure_ic_20261210/lean_phase2": {
        "toolchain": "leanprover/lean4:v4.36.0",
        "library": "GluingPhase2SelfGluingAndSymplectic",
    },
}
CORE_FORBIDDEN = re.compile(
    r"\b(?:sorry|admit|sorryAx|native_decide|axiom|unsafe|implemented_by|extern)\b")


def core_lean_project_of(path: str) -> str | None:
    for project in CORE_LEAN_PROJECTS:
        if path.startswith(project + "/"):
            return project
    return None


def check_core_lean_projects(paths: set[str]) -> dict[str, str]:
    """Natively build each registered dependency-free project and audit every theorem."""
    checked: dict[str, str] = {}
    by_project: dict[str, set[str]] = {}
    for path in paths:
        project = core_lean_project_of(path)
        require(project is not None, f"unreviewed Lean corpus addition: {path}")
        by_project.setdefault(project, set()).add(path)
    for project in sorted(by_project):
        added = by_project[project]
        record = CORE_LEAN_PROJECTS[project]
        directory = ROOT / project
        require((directory / "lean-toolchain").read_text().strip() == record["toolchain"],
                f"core Lean project toolchain changed: {project}")
        lakefile = (directory / "lakefile.toml").read_text()
        require(not re.search(r"^\s*\[\[require\]\]", lakefile, re.MULTILINE) and
                "require" not in lakefile.split("\n[[lean_lib]]")[0].replace("# ", ""),
                f"core Lean project must not declare dependencies: {project}")
        require(re.search(r'^\s*name\s*=\s*"' + re.escape(record["library"]) + r'"\s*$',
                          lakefile.split("[[lean_lib]]", 1)[-1], re.MULTILINE),
                f"core Lean project library changed: {project}")
        manifest = json.loads((directory / "lake-manifest.json").read_text())
        require(manifest.get("packages") == [], f"core Lean project pulled packages: {project}")
        tracked = {p for p in run(["git", "ls-files", "--", project + "/*.lean"]).stdout.splitlines()}
        require(tracked == added, f"core Lean project has frozen or untracked sources: {project}")
        modules: dict[str, str] = {}
        for path in sorted(added):
            file = ROOT / path
            require(not file.is_symlink() and file.is_file(), f"core Lean source is not a plain file: {path}")
            relative = Path(path).relative_to(project)
            require(relative.parts[0] in (record["library"], record["library"] + ".lean"),
                    f"core Lean source outside its library: {path}")
            modules[path] = ".".join(relative.with_suffix("").parts)
        root_path = f"{project}/{record['library']}.lean"
        require(root_path in modules, f"core Lean project root module missing: {root_path}")
        root_lines = [line.strip() for line in (ROOT / root_path).read_text().splitlines() if line.strip()]
        require(all(re.fullmatch(r"import\s+[\w.]+", line) for line in root_lines),
                f"core Lean root module must only import: {root_path}")
        imported = {line.split()[1] for line in root_lines}
        require(imported == {m for p, m in modules.items() if p != root_path},
                f"core Lean root module must import every module exactly: {root_path}")
        for path in sorted(added):
            source = (ROOT / path).read_text()
            require(not CORE_FORBIDDEN.search(source), f"forbidden proof escape in {path}")
        print(f"building core Lean project: {project}", flush=True)
        run(["lake", "build"], cwd=directory, timeout=900, failure_diagnostics=True)
        for path, module in modules.items():
            olean = directory / ".lake/build/lib/lean" / (module.replace(".", "/") + ".olean")
            require(olean.is_file(), f"core Lean module not built: {path}")
        for path in sorted(added):
            if path == root_path:
                checked[path] = digest(ROOT / path)
                continue
            source = (ROOT / path).read_text()
            # Dotted declaration names (`theorem Cost.foo` in `namespace HandbookIC`)
            # are compared by their last component, like the printed names.
            declared = [name.rsplit(".", 1)[-1] for name in re.findall(
                r"^[ \t]*(?:protected\s+)?(?:theorem|lemma)\s+([\w.']+)", source, re.MULTILINE)]
            requested = re.findall(r"^#print axioms\s+([\w.']+)", source, re.MULTILINE)
            require(declared and len(declared) == len(set(declared)) and
                    set(declared) == {name.rsplit(".", 1)[-1] for name in requested} and
                    len(declared) == len(requested),
                    f"incomplete declaration audit in {path}")
            print(f"compiling core Lean source: {path}", flush=True)
            result = run(["lake", "env", "lean", str(ROOT / path)], cwd=directory,
                         timeout=900, failure_diagnostics=True)
            printed = re.findall(r"^'([^']+)' depends on axioms: \[([^]]*)\]$",
                                 result.stdout, re.MULTILINE)
            axiom_free = re.findall(r"^'([^']+)' does not depend on any axioms$",
                                    result.stdout, re.MULTILINE)
            printed_names = [name for name, _ in printed] + axiom_free
            require(len(printed_names) == len(declared) and
                    {name.rsplit(".", 1)[-1] for name in printed_names} == set(declared),
                    f"incomplete native axiom output for {path}")
            require(all({axiom.strip() for axiom in names.split(",") if axiom.strip()}
                        <= {"propext", "Classical.choice", "Quot.sound"}
                        for _, names in printed),
                    f"unexpected foundation in {path}")
            print(f"verified native axiom outputs: {path}", flush=True)
            for line in result.stdout.splitlines():
                if re.fullmatch(r"'[^']+' (?:depends on axioms: \[[^]]*\]|does not depend on any axioms)", line):
                    print(line, flush=True)
            require(digest(ROOT / path) == hashlib.sha256(source.encode()).hexdigest(),
                    f"core Lean source changed during audit: {path}")
            checked[path] = digest(ROOT / path)
    return checked


# Receipt-bound standalone core-Lean modules checked by their own source-bound
# scripts. Each checker pins its relevant inputs and toolchain, runs `lean`,
# and compares every `#print axioms` line. The gate pins the proof source and
# checker by SHA-256, so changing either requires a new review.
# research/xedni_lift_optimizer_20261101 landed with #1376 (2026-11-02) under
# its own workflow and left this gate red on main until it was admitted here.
RECEIPT_BOUND_SOURCES = {
    "research/prime-pdp-cdclt-membership-20261213/PairCover.lean": {
        "sha256": "3f1be1123743272ef655a51d92c9a69cfba0e9a52203a582cfb558af1360075f",
        "checker": "research/prime-pdp-cdclt-membership-20261213/check_pair_cover.py",
        "checker_sha256": "9ea2113c9ffb78b63fbd0921de8bf2ba652053b7c8079a3ce534e9ba9b46b475",
        "namespace": "PairCover",
        "theorems": frozenset({"mem_grid", "distinct", "triangle", "fixed", "progressions", "adaptive"}),
    },
    # Pinned Mathlib project: check every identity, and compile its exact Lake
    # configuration through the same native checker. No frozen corpus pin changes.
    "experiments/prime-field-auxiliary-ic/rust-validation/field-fibers-20261115/formal/FieldFibers.lean": {
        "sha256": "4619833d39918f1387ff09df786b2893ba8bf68b07ae26e0f5a7ea3ed73d340c",
        "checker": "experiments/prime-field-auxiliary-ic/rust-validation/field-fibers-20261115/formal/check_native.py",
        "checker_sha256": "0cd21c9fe29b575cd7d0b99f18ed9aca283664b72a5d3786dd6aaed9fc702564",
        "namespace": "AuxiliaryIC.FieldFibers",
        "theorems": frozenset({"opposite_pair", "cube_trace", "seventh_trace", "torus_push", "terminal_pair", "orbit_discriminant"}),
    },
    "experiments/prime-field-auxiliary-ic/rust-validation/field-fibers-20261115/formal/lakefile.lean": {
        "sha256": "f16d28347a1566ca7a1dc14afd7b1ef9cd1cb52a9892dabe6a8558aba82ba141",
        "checker": "experiments/prime-field-auxiliary-ic/rust-validation/field-fibers-20261115/formal/check_config.py",
        "checker_sha256": "c2f2391896f6001d865444436c9d491a1eb54f4b73f2360386194604df5aebd6",
        "namespace": "AuxiliaryIC.FieldFibers.Build",
        "theorems": frozenset(set()),
    },
    "experiments/glv-cap-confirm-20261106/formal/no-worse-20261108/NoWorseLogic.lean": {
        "sha256": "613d9eb1ca98ee95418984b5dac2b8bfcbcd6b705c20b38289bfc93e90a7f2d6",
        "checker": "experiments/glv-cap-confirm-20261106/formal/no-worse-20261108/check_native.py",
        "checker_sha256": "c3e11092ed731a43fde1eb4f57e801fa619d8231be50469a196ad8ff3c6d6d0c",
        "namespace": "GLVCapNoWorse",
        "theorems": frozenset({
            "published_pooled_noWorsePass", "published_pooled_wellFormed",
            "published_j0_straddles_one", "published_j0_point_above_one",
            "published_j0_wellFormed", "published_j0_not_bounded_by_pooled_pass",
            "pooled_pass_does_not_bound_family_upper",
        }),
    },
    "research/xedni_lift_optimizer_20261101/lean/XedniAffineCoset.lean": {
        "sha256": "c39148eaf547acb4f8ea7c752413a83946b43557181ef55da86ac3f5f466e757",
        "checker": "research/xedni_lift_optimizer_20261101/lean/check.py",
        "checker_sha256": "2de54fd792c4664c9426f671f118faffd59c346fea31254fe18061fede261834",
        "namespace": "XedniAffineCoset",
        "receipt": "research/xedni_lift_optimizer_20261101/lean/receipt.json",
        "receipt_sha256": "061866fe58a06b0ed1e32efbf795a0d311360e2e14a3924c04e57b2f707396af",
        "source_commit": "545de2e1c91a301b342b45317f402be4497647ba",
        "theorems": frozenset({"direction_span_closed", "candidate_preserves_divisibility",
                               "candidate_preserves"}),
    },
}


def receipt_source_context(path: str, record: dict) -> tuple[Path, dict[str, str]]:
    """Replay an immutable historical receipt on its declared source revision."""
    if "source_commit" not in record:
        return ROOT, {}
    revision = record["source_commit"]
    require(isinstance(revision, str) and re.fullmatch(r"[0-9a-f]{40}", revision) is not None,
            "invalid receipt source commit")
    names = [path, record["checker"], record["receipt"]]
    for name in names:
        relative = Path(name)
        require(not relative.is_absolute() and ".." not in relative.parts,
                "unsafe receipt input path")
        file = ROOT / relative
        require(file.is_file() and not file.is_symlink()
                and file.resolve().is_relative_to(ROOT.resolve()),
                f"unsafe receipt input: {name}")
    proof = (ROOT / path).read_bytes()
    checker = (ROOT / record["checker"]).read_bytes()
    raw_receipt = (ROOT / record["receipt"]).read_bytes()
    require(hashlib.sha256(proof).hexdigest() == record["sha256"]
            and hashlib.sha256(checker).hexdigest() == record["checker_sha256"],
            "receipt proof or checker changed")
    require(hashlib.sha256(raw_receipt).hexdigest() == record["receipt_sha256"],
            "frozen receipt changed")
    receipt = json.loads(raw_receipt)
    require(isinstance(receipt, dict)
            and receipt.get("schema") == "cryptanalysis.xedni-affine-lean-receipt/v1"
            and receipt.get("source_commit") == revision,
            "receipt source commit does not match its admission pin")
    inputs = {path: proof, record["checker"]: checker, record["receipt"]: raw_receipt}
    for field, relative in (("rust_sha256", "suite/src/cryptanalysis/xedni_lift.rs"),
                            ("lattice_sha256", "suite/src/cryptanalysis/lattice.rs"),
                            ("toolchain_sha256", "lean-toolchain")):
        result = subprocess.run(["git", "cat-file", "blob", f"{revision}:{relative}"],
                                cwd=ROOT, capture_output=True, timeout=60, check=False)
        require(result.returncode == 0,
                f"pinned historical source unavailable: {relative} at {revision}")
        require(hashlib.sha256(result.stdout).hexdigest() == receipt[field],
                f"pinned historical source hash mismatch: {relative}")
        inputs[relative] = result.stdout
    require(len(inputs) == 6, "overlapping receipt inputs")
    context = Path(tempfile.mkdtemp(prefix="historical-receipt-", dir=evidence_directory()))
    for relative, data in inputs.items():
        target = context / relative
        target.parent.mkdir(parents=True, exist_ok=True)
        target.write_bytes(data)
    hashes = {name: hashlib.sha256(data).hexdigest() for name, data in inputs.items()}
    (context / "context.json").write_text(json.dumps({
        "schema": "cryptanalysis.receipt-source-context/v1",
        "binding_scope": "historical_source_revision",
        "source_commit": revision, "gate_sha256": LOADED_GATE_SHA256,
        "github_sha": os.environ.get("GITHUB_SHA"), "inputs": hashes,
    }, indent=2) + "\n")
    hashes["context.json"] = digest(context / "context.json")
    print(f"replaying historical source binding at {revision}: {context}", flush=True)
    return context, hashes


def check_receipt_context(context: Path, hashes: dict[str, str]) -> None:
    for relative, expected in hashes.items():
        file = context / relative
        require(file.is_file() and not file.is_symlink()
                and file.resolve().is_relative_to(context.resolve()) and digest(file) == expected,
                f"historical receipt input changed during audit: {relative}")


def check_receipt_bound_source(path: str) -> str:
    """Run the module's own receipt-bound checker; admit only its exact pinned bytes."""
    record = RECEIPT_BOUND_SOURCES[path]
    file = ROOT / path
    checker = ROOT / record["checker"]
    require(not file.is_symlink() and file.is_file() and digest(file) == record["sha256"],
            f"receipt-bound source changed without native review: {path}")
    require(not checker.is_symlink() and checker.is_file() and
            digest(checker) == record["checker_sha256"],
            f"receipt-bound checker changed without native review: {record['checker']}")
    source = file.read_text()
    require(not re.search(r"\b(?:sorry|admit|sorryAx|native_decide|axiom)\b", source),
            f"forbidden proof escape in {path}")
    declared = re.findall(r"^[ \t]*(?:theorem|lemma)\s+(\w+)", source, re.MULTILINE)
    requested = re.findall(r"^#print axioms\s+([\w.]+)", source, re.MULTILINE)
    require(set(declared) == record["theorems"] == {name.rsplit(".", 1)[-1] for name in requested}
            and len(declared) == len(requested) == len(record["theorems"]),
            f"incomplete declaration audit in {path}")
    print(f"running receipt-bound checker: {record['checker']}", flush=True)
    context, context_hashes = receipt_source_context(path, record)
    result = run(["python3", str(context / record["checker"])], cwd=context,
                 timeout=900, failure_diagnostics=True)
    check_receipt_context(context, context_hashes)
    if context_hashes:
        require(digest(ROOT / record["receipt"]) == record["receipt_sha256"],
                "frozen receipt changed during audit")
    printed = re.findall(r"^'([^']+)' depends on axioms: \[([^]]*)\]$", result.stdout, re.MULTILINE)
    axiom_free = re.findall(r"^'([^']+)' does not depend on any axioms$", result.stdout, re.MULTILINE)
    printed_names = [name for name, _ in printed] + axiom_free
    require(set(printed_names) == {f"{record['namespace']}.{name}" for name in record["theorems"]}
            and len(printed_names) == len(record["theorems"]),
            f"incomplete native axiom output for {path}")
    require(all({axiom.strip() for axiom in names.split(",") if axiom.strip()}
                <= {"propext", "Classical.choice", "Quot.sound"} for _, names in printed),
            f"unexpected foundation in {path}")
    require("verified" in result.stdout.splitlines()[-1],
            f"receipt-bound checker did not report verification: {path}")
    print(f"verified native axiom outputs: {path}", flush=True)
    for line in result.stdout.splitlines():
        if re.fullmatch(r"'[^']+' (?:depends on axioms: \[[^]]*\]|does not depend on any axioms)", line):
            print(line, flush=True)
    require(digest(file) == record["sha256"] and digest(checker) == record["checker_sha256"],
            f"receipt-bound inputs changed during audit: {path}")
    return digest(file)


def registered_mathlib_sources() -> dict:
    file = ROOT / "tools/lean/registered-mathlib-sources-20261117.json"
    record = json.loads(file.read_text())
    require(record["schema"] == "cryptanalysis.registered-mathlib-sources/v1" and
            record["toolchain"] == HECKE_TOOLCHAIN and
            record["mathlib_revision"] == HECKE_MATHLIB_REV,
            "registered Mathlib dependency pins changed")
    for path, row in record["sources"].items():
        file = ROOT / path
        require(file.resolve().is_relative_to(ROOT.resolve()) and not file.is_symlink() and
                digest(file) == row["sha256"], "registered Mathlib source changed: " + path)
        require(row["role"] in {"mathlib-proof", "verifier-program"},
                "unknown registered Mathlib source role")
        require((row["role"] == "verifier-program") ==
                (path == "experiments/ic-s3-direct-coefficients-20261115/AuditS3.lean"),
                "a registered proof cannot be reclassified as verifier code")
        require(row["project_inputs"] and
                str(Path(path).parent / "lean-toolchain") in row["project_inputs"] and
                str(Path(path).parent / "lakefile.toml") in row["project_inputs"],
                "registered Mathlib project inputs incomplete")
        for name, expected in row["project_inputs"].items():
            input_file = ROOT / name
            require(input_file.resolve().is_relative_to(ROOT.resolve()) and
                    not input_file.is_symlink() and digest(input_file) == expected,
                    "registered Mathlib project input changed: " + name)
        requested = re.findall(r"^#print axioms\s+([\w.]+)\s*$", file.read_text(), re.MULTILINE)
        require(requested == row["requested"], "registered theorem requests changed: " + path)
        native_names = row["native_names"]
        require(len(native_names) == len(requested) and
                len(set(native_names)) == len(native_names) and
                all(native == query or native.endswith("." + query)
                    for query, native in zip(requested, native_names)),
                "registered native theorem identities incomplete or inconsistent: " + path)
        if row["role"] == "mathlib-proof":
            require(requested and len(requested) == len(set(requested)),
                    "registered proof lacks exact declaration requests")
    return record["sources"]


def check_registered_mathlib_sources(paths: set[str]) -> tuple[dict[str, str], set[str]]:
    rows = registered_mathlib_sources()
    require(set(rows) <= paths, "registered source missing from added corpus")
    if not rows:
        return {}, set()
    check_known_label_project_inputs()
    lean_path = run(["lake", "env", "printenv", "LEAN_PATH"], cwd=HECKE_CI).stdout.strip()
    checked, helpers = {}, set()
    for path, row in sorted(rows.items()):
        if row["role"] == "mathlib-proof":
            # Audit every theorem in the unchanged compiled module, including
            # declarations not selected by its original #print commands.
            checked[path] = check_pinned_mathlib_source(
                path, row["sha256"], lean_path, label="registered current Mathlib",
                exact_names=frozenset(row["native_names"]))
        else:
            # A pinned audit program is source code, not a theorem module.
            # Compile its original bytes but grant it no proof standing.
            with tempfile.TemporaryDirectory(prefix="lean-verifier-code-") as temp:
                run(["lake", "env", "lean", "-R", str(ROOT), "-o",
                     str(Path(temp) / "AuditProgram.olean"), str(ROOT / path)],
                    cwd=HECKE_CI, timeout=120, failure_diagnostics=True)
            helpers.add(path)
        registered_mathlib_sources()
        check_known_label_project_inputs()
    return checked, helpers


def check_source_dispositions() -> dict:
    import importlib.util
    module_path = ROOT / "tools/lean/check_source_dispositions.py"
    spec = importlib.util.spec_from_file_location("source_dispositions", module_path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module.check(ROOT, evidence=evidence_directory() / "source-dispositions")


def tracked_corpus_sources() -> list[str]:
    """Discover every tracked Lean source; only the separate gate selftests differ."""
    return [path for path in run(["git", "ls-files", "--", "*.lean"]).stdout.splitlines()
            if not path.startswith("tools/lean/")]


FORMAL_CHECKER_SHA256 = "39651f83df07856f633765f6a89a23e5424cd7f65c85229386ee363379820839"
FORMAL_MANIFEST_SHA256 = "75840fb81416fbfff50e860c63ad5d4c6861ee4db2136fa869a1caf771c7ca82"


def check_formal_projects() -> tuple[dict[str, str], set[str]]:
    checker = ROOT / "tools/lean/check_formal_projects.py"
    manifest = ROOT / "tools/lean/formal-projects-20261117.json"
    require(checker.is_file() and not checker.is_symlink()
            and digest(checker) == FORMAL_CHECKER_SHA256,
            "formal project checker changed without review")
    require(manifest.is_file() and not manifest.is_symlink()
            and digest(manifest) == FORMAL_MANIFEST_SHA256,
            "formal project bindings changed without review")
    spec = importlib.util.spec_from_file_location("formal_project_audit", checker)
    require(spec is not None and spec.loader is not None, "cannot load formal project checker")
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    result = module.check(ROOT, argparse.Namespace(**globals()))
    require(digest(checker) == FORMAL_CHECKER_SHA256
            and digest(manifest) == FORMAL_MANIFEST_SHA256,
            "formal checker or bindings changed during native replay")
    return result


def main() -> None:
    parser = argparse.ArgumentParser()
    parser.add_argument("--check-receipt", type=Path)
    args = parser.parse_args()
    index = json.loads(INDEX.read_text())
    paths = tracked_corpus_sources()
    current = {path: digest(ROOT / path) for path in paths}
    require(len(current) == len(paths), "duplicate tracked Lean path")
    frozen_paths = {row["source"] for row in index["files"]} | set(DELTA)
    require(frozen_paths <= set(current), "frozen Lean source missing")
    additions = set(current) - frozen_paths
    frozen = {path: current[path] for path in frozen_paths}
    reused, archive = check_archive(index, frozen)
    delta = check_delta()
    output = {"schema": "cryptanalysis.current_lean_corpus_bridge.v1",
              "archive_source_commit": index["source_commit"],
              "current_lean_files": len(frozen), "archived_byte_identical_files": len(reused),
              "fresh_native_files": sorted(DELTA), "archive_evidence": archive,
              "fresh_native_source_sha256": {path: current[path] for path in sorted(DELTA)},
              "fresh_native_evidence": delta,
              "scope": "source-bound historical and fresh Lean builds with recorded allowed axiom outputs; exhaustive theorem audit, semantic fidelity and historical execution remain open"}
    encoded = (json.dumps(output, indent=2, sort_keys=True) + "\n").encode()
    if args.check_receipt:
        require(args.check_receipt.read_bytes() == encoded, "committed corpus receipt differs")
    else:
        print(encoded.decode(), end="")
    hasse_addition = HASSE_SOURCE in additions
    core_additions = {path for path in additions if core_lean_project_of(path)}
    receipt_additions = additions & set(RECEIPT_BOUND_SOURCES)
    dispositions = check_source_dispositions()
    disposition_paths = set(dispositions["proof_paths"]) | set(dispositions["archived_paths"])
    require(disposition_paths <= additions, "source disposition overlaps frozen corpus")
    registered, verifier_programs = check_registered_mathlib_sources(additions)
    formal, censored_probes = check_formal_projects()
    formal_paths = set(formal) | censored_probes
    require(formal_paths <= additions, "formal project inputs overlap frozen corpus")
    require(not formal_paths & (core_additions | receipt_additions | disposition_paths
                                | set(registered) | verifier_programs | {HASSE_SOURCE}),
            "formal project input has multiple dispositions")
    checked = check_new_hecke(additions - {HASSE_SOURCE} - core_additions - receipt_additions
                             - disposition_paths - set(registered) - verifier_programs
                             - formal_paths)
    checked.update(formal)
    checked.update(registered)
    checked.update({path: current[path] for path in dispositions["proof_paths"]})
    print(f"current core modules audited: {dispositions['unique_proof_modules']}; "
          f"theorems: {dispositions['theorems']}; "
          f"original archived diagnostic/code inputs checked without theorem standing: "
          f"{len(dispositions['archived_paths'])}; native verifier programs: {len(verifier_programs)}")
    checked.update(check_core_lean_projects(core_additions))
    for path in sorted(receipt_additions):
        checked[path] = check_receipt_bound_source(path)
    if hasse_addition:
        checked[HASSE_SOURCE] = check_new_hasse()
    print(f"native added theorem modules checked: {len(checked)}")


if __name__ == "__main__":
    main()

