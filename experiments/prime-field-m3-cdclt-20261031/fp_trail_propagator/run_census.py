#!/usr/bin/env python3
"""Census runner for the typed IR + seeded generator (continuation lead 1).

For each development prime and each semantic class (planted / natural /
exact-UNSAT):

1. generate the census with `ca-icx fp-m3-ir census` (canonical IR files +
   independent ground-truth receipts + seed manifest),
2. drive the C++ trail propagator (PR #2756) on each generated IR,
3. check per instance against the independent ground truth:
   - model-set agreement under both target-sign expansions,
   - explanation soundness of every emitted clause against every model
     expansion,
   - solver completed with UNSAT after full enumeration (no cap),
   - planted class: the witness projects to a member of the ground-truth
     model set and of the propagator's target-sign-0 set.

Development scope: disclosed fixtures only; the protocol stays draft (no
held-out data, no exponent claims).
"""

from __future__ import annotations

import argparse
import json
import subprocess
import sys
import tempfile
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import run_verification as rv  # noqa: E402  (reuse the verified machinery)

ROOT = HERE.parents[2]
DEFAULT_SUITE_BIN = ROOT / "suite" / "target" / "release" / "ca-icx"
DEFAULT_SOLVER_BIN = HERE / "fp_trail_solver"
CLASSES = ("planted", "natural", "exact-unsat")
DEFAULT_PRIMES = (7, 11, 61)


def run(cmd: list[str]) -> subprocess.CompletedProcess:
    return subprocess.run(cmd, capture_output=True, text=True)


def parse_ir(ir_path: Path) -> tuple[int, list[list[int]]]:
    p = None
    windows = []
    for line in ir_path.read_text().splitlines():
        if line.startswith("p="):
            p = int(line[2:])
        elif line.startswith("window"):
            windows.append([int(x) for x in line.split("=", 1)[1].split(",")])
    assert p is not None
    return p, windows


def oracle_sign(y: int, p: int) -> int:
    """The landed oracle's sign convention: 0 when y <= p - y."""
    opposite = 0 if y == 0 else p - y
    return 0 if y <= opposite else 1


def check_instance(ir_path: Path, truth: dict, solver_bin: Path,
                   workdir: Path) -> dict:
    p, windows = parse_ir(ir_path)
    ground_keys = set(truth["model_keys"])

    result = run([
        str(solver_bin), "--fixture", str(ir_path),
        "--models-out", str(workdir / "models.jsonl"),
        "--clauses-out", str(workdir / "clauses.jsonl"),
        "--map-out", str(workdir / "varmap.json"),
    ])
    if result.returncode != 0:
        return {"pass": False, "error": f"solver rc={result.returncode}: {result.stderr.strip()}"}
    receipt = json.loads(result.stdout)
    models = rv.parse_models(workdir / "models.jsonl")
    clauses = rv.parse_clauses(workdir / "clauses.jsonl")
    varmap = json.loads((workdir / "varmap.json").read_text())

    tsgn0 = {rv.projected_key(windows, m) for m in models if m[6] == 0}
    tsgn1 = {rv.negated_key(rv.projected_key(windows, m)) for m in models if m[6] == 1}
    model_agreement = (tsgn0 == ground_keys and tsgn1 == ground_keys
                       and len(models) == 2 * len(ground_keys))

    assignments = []
    for key in sorted(ground_keys):
        assignments.append(rv.expand_assignment(varmap, key, 0, windows))
        assignments.append(rv.expand_assignment(varmap, rv.negated_key(key), 1, windows))
    try:
        soundness = rv.all_clauses_satisfied(clauses, assignments)
    except ValueError:
        soundness = False

    checks = {
        "solver_completed_unsat": receipt["status"] == 20 and receipt.get("capped", 0) == 0,
        "model_set_agreement": model_agreement,
        "explanation_soundness": soundness,
    }

    witness = truth.get("planted_witness")
    if witness:
        witness_key = ";".join(f"{x}:{oracle_sign(y, p)}" for x, y in witness)
        checks["planted_witness"] = (witness_key in ground_keys and witness_key in tsgn0)

    return {
        "checks": checks,
        "ground_truth_models": len(ground_keys),
        "propagator_models_tsgn0": len(tsgn0),
        "clauses_emitted": receipt["clauses_emitted"],
        "pass": all(checks.values()),
        "solver_receipt": receipt,
    }


def main() -> int:
    parser = argparse.ArgumentParser()
    parser.add_argument("--suite-bin", type=Path, default=DEFAULT_SUITE_BIN)
    parser.add_argument("--solver-bin", type=Path, default=DEFAULT_SOLVER_BIN)
    parser.add_argument("--out", type=Path, default=HERE / "census_receipt.json")
    parser.add_argument("--count", type=int, default=2)
    args = parser.parse_args()

    if not args.suite_bin.is_file() or not args.solver_bin.is_file():
        print("missing binaries (build ca-icx and fp_trail_solver first)", file=sys.stderr)
        return 2
    args.suite_bin = args.suite_bin.resolve()
    args.solver_bin = args.solver_bin.resolve()

    receipts = []
    overall = True
    with tempfile.TemporaryDirectory(prefix="fp-m3-census-") as tmp:
        root = Path(tmp)
        for prime in DEFAULT_PRIMES:
            for class_name in CLASSES:
                census_dir = root / f"p{prime}_{class_name}"
                result = run([
                    str(args.suite_bin), "fp-m3-ir", "census",
                    "--prime", str(prime), "--class", class_name,
                    "--count", str(args.count), "--out", str(census_dir),
                ])
                if result.returncode != 0:
                    receipts.append({"prime": prime, "class": class_name, "pass": False,
                                     "error": result.stderr.strip()})
                    overall = False
                    continue
                for entry in json.loads(result.stdout)["instances"]:
                    ir_path = census_dir / Path(entry["ir_file"]).name
                    truth_path = census_dir / Path(entry["truth_file"]).name
                    truth = json.loads(truth_path.read_text())
                    workdir = census_dir / f"work_{entry['index']}"
                    workdir.mkdir(exist_ok=True)
                    check = check_instance(ir_path, truth, args.solver_bin, workdir)
                    check.update({
                        "prime": prime,
                        "class": class_name,
                        "index": entry["index"],
                        "child_seed": truth.get("child_seed"),
                        "fp2_candidates": truth["fp2_candidates"],
                    })
                    receipts.append(check)
                    overall &= check["pass"]

    summary = {
        "kind": "fp_m3_census_verification_summary/v1",
        "overall_pass": overall,
        "count_per_class": args.count,
        "instances": receipts,
    }
    args.out.write_text(json.dumps(summary, indent=2, sort_keys=True) + "\n")
    for r in receipts:
        status = "PASS" if r.get("pass") else "FAIL"
        print(f"p={r['prime']} {r['class']}[{r.get('index')}]: {status} "
              f"models={r.get('propagator_models_tsgn0')}/{r.get('ground_truth_models')} "
              f"clauses={r.get('clauses_emitted')}"
              + (f" error={r.get('error')}" if r.get("error") else ""))
    print(f"overall: {'PASS' if overall else 'FAIL'} -> {args.out}")
    return 0 if overall else 1


if __name__ == "__main__":
    sys.exit(main())
