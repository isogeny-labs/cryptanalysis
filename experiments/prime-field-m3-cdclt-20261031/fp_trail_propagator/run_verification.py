#!/usr/bin/env python3
"""Exhaustive verification harness for the dev-scale F_p trail propagator.

For each development fixture (p=7 landed-parity, p=11, p=61):

1. Regenerate the fixture + ground truth with the Rust truth module
   (`ca-icx fp-trail-truth`) and byte-compare with the committed fixture
   (determinism / source-binding).
2. Run the C++ trail propagator (CaDiCaL + external F_p theory) and collect
   the enumerated model set, every emitted explanation clause, and the
   counted receipt.
3. Check, against the independent Rust exhaustive semantics:
   - oracle parity on p=7 (5 projected models, 96 FP2 candidates);
   - model-set agreement: propagator models with target sign 0 equal the
     ground-truth projected model set; target-sign-1 models equal the
     sign-negated set;
   - explanation soundness: every emitted clause is satisfied by every
     ground-truth model expansion (both target signs) — these clauses are
     the partial/full theory responses being compared with exhaustive
     semantics;
   - mutation controls: a corrupted explanation clause, a corrupted model
     sign, an overlapping-window fixture and an out-of-range-word fixture
     are all rejected; the instance-level mutations are the four recorded
     rejections inside the ground-truth receipt;
   - determinism: two independent solver runs agree byte-for-byte;
   - counters: the run actually exercised the theory (predicate evaluations,
     replay failures, explanation emissions all nonzero where expected).

Development scope only: no held-out data, no exponent claims.
"""

from __future__ import annotations

import argparse
import hashlib
import json
import subprocess
import sys
import tempfile
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]  # repo root
DEFAULT_SUITE_BIN = ROOT / "suite" / "target" / "release" / "ca-icx"
DEFAULT_SOLVER_BIN = HERE / "fp_trail_solver"
FIXTURE_DIR = HERE / "fixtures"
PRIMES = (7, 11, 61)


def sha(path: Path) -> str:
    return hashlib.sha256(path.read_bytes()).hexdigest()


def run(cmd: list[str]) -> subprocess.CompletedProcess:
    return subprocess.run(cmd, capture_output=True, text=True)


def parse_models(path: Path) -> list[list[int]]:
    return [json.loads(line) for line in path.read_text().splitlines() if line.strip()]


def parse_clauses(path: Path) -> list[list[int]]:
    return [json.loads(line) for line in path.read_text().splitlines() if line.strip()]


def projected_key(windows: list[list[int]], model: list[int]) -> str:
    return ";".join(
        f"{windows[w][model[2*w]]}:{model[2*w+1]}" for w in range(3)
    )


def negated_key(key: str) -> str:
    parts = []
    for seg in key.split(";"):
        x, s = seg.split(":")
        parts.append(f"{x}:{1 - int(s)}")
    return ";".join(parts)


def expand_assignment(varmap: dict[str, str], key: str, tsgn: int,
                     windows: list[list[int]]) -> dict[int, bool]:
    assignment: dict[int, bool] = {}
    segs = key.split(";")
    selected = {w: windows[w].index(int(seg.split(":")[0])) for w, seg in enumerate(segs)}
    signs = {w: int(seg.split(":")[1]) for w, seg in enumerate(segs)}
    for var_id, role in varmap.items():
        var = int(var_id)
        bits = role.split(":")
        if bits[0] == "sel":
            w, j = int(bits[1]), int(bits[2])
            assignment[var] = selected.get(w, -1) == j
        elif bits[0] == "sgn":
            w, j = int(bits[1]), int(bits[2])
            assignment[var] = (w in selected and selected[w] == j and signs[w] == 1)
        elif bits[0] == "tsgn":
            assignment[var] = tsgn == 1
        # aux variables: not referenced by theory clauses
    return assignment


def clause_holds(clause: list[int], assignment: dict[int, bool]) -> bool:
    for literal in clause:
        var = abs(literal)
        if var not in assignment:
            raise ValueError(f"clause references unmapped variable {var}")
        value = assignment[var]
        if (literal > 0) == value:
            return True
    return False


def all_clauses_satisfied(clauses: list[list[int]], assignments: list[dict[int, bool]]) -> bool:
    return all(clause_holds(clause, assignment)
               for clause in clauses for assignment in assignments)


def mutate_clauses(clauses: list[list[int]],
                   assignments: list[dict[int, bool]]) -> bool:
    """True when some single-literal corruption is REJECTED by the checker,
    i.e. a corrupted explanation no longer holds for every model."""
    for clause in clauses:
        for index in range(len(clause)):
            mutated = [literal if i != index else -literal
                       for i, literal in enumerate(clause)]
            if not all_clauses_satisfied([mutated], assignments):
                return True
    return False


def verify_fixture(prime: int, suite_bin: Path, solver_bin: Path,
                   workdir: Path) -> dict:
    fixture_committed = FIXTURE_DIR / f"fixture_p{prime}.txt"
    truth_committed = FIXTURE_DIR / f"truth_p{prime}.json"

    # 1. regenerate fixture + ground truth (determinism / source binding)
    regen_dir = workdir / f"regen_p{prime}"
    regen_dir.mkdir(parents=True, exist_ok=True)
    result = run([str(suite_bin), "fp-trail-truth", "--prime", str(prime),
                  "--fixture-out", str(regen_dir / "fixture.txt"),
                  "--truth-out", str(regen_dir / "truth.json")])
    if result.returncode != 0:
        return {"prime": prime, "pass": False,
                "error": f"truth generation failed: {result.stderr.strip()}"}
    fixture_regen = (regen_dir / "fixture.txt").read_bytes()
    fixture_deterministic = fixture_regen == fixture_committed.read_bytes()
    truth = json.loads((regen_dir / "truth.json").read_text())
    truth_deterministic = truth == json.loads(truth_committed.read_text())

    windows = [line.split("=", 1)[1].split(",") for line in fixture_committed.read_text().splitlines()
               if line.startswith("window")]
    windows = [[int(x) for x in w] for w in windows]

    # 2. run the propagator
    run_dir = workdir / f"run_p{prime}"
    run_dir.mkdir(parents=True, exist_ok=True)
    models_path = run_dir / "models.jsonl"
    clauses_path = run_dir / "clauses.jsonl"
    map_path = run_dir / "varmap.json"
    result = run([str(solver_bin), "--fixture", str(fixture_committed),
                  "--models-out", str(models_path),
                  "--clauses-out", str(clauses_path),
                  "--map-out", str(map_path)])
    if result.returncode != 0:
        return {"prime": prime, "pass": False,
                "error": f"solver failed rc={result.returncode}: {result.stderr.strip()}"}
    receipt = json.loads(result.stdout)
    models = parse_models(models_path)
    clauses = parse_clauses(clauses_path)
    varmap = json.loads(map_path.read_text())

    # 3a. model-set agreement against independent ground truth
    ground_keys = set(truth["model_keys"])
    tsgn0 = {projected_key(windows, m) for m in models if m[6] == 0}
    tsgn1 = {negated_key(projected_key(windows, m)) for m in models if m[6] == 1}
    model_agreement = (tsgn0 == ground_keys and tsgn1 == ground_keys
                       and len(models) == 2 * len(ground_keys))

    # 3b. explanation soundness over every model expansion (both target
    # signs). The tsgn=1 satisfying assignments carry the NEGATED signs:
    # sum == -Q iff the flipped-sign triple sums to Q.
    assignments = []
    for key in sorted(ground_keys):
        assignments.append(expand_assignment(varmap, key, 0, windows))
        assignments.append(expand_assignment(varmap, negated_key(key), 1, windows))
    try:
        soundness = all_clauses_satisfied(clauses, assignments)
        soundness_error = None
    except ValueError as error:
        soundness = False
        soundness_error = str(error)

    # 3c. mutation controls
    clause_mutation_rejected = mutate_clauses(clauses, assignments)
    first_model = sorted(ground_keys)[0]
    x0, s0 = first_model.split(";")[0].split(":")
    corrupted = f"{x0}:{1 - int(s0)}" + ";" + ";".join(first_model.split(";")[1:])
    model_mutation_rejected = corrupted not in ground_keys
    overlap_dir = run_dir / "mutation"
    overlap_dir.mkdir(exist_ok=True)
    overlap_fixture = overlap_dir / "fixture_overlap.txt"
    lines = fixture_committed.read_text().splitlines()
    mutated = [line if not line.startswith("window0=") else
               line + "," + str(windows[1][0]) for line in lines]
    overlap_fixture.write_text("\n".join(mutated) + "\n")
    result = run([str(solver_bin), "--fixture", str(overlap_fixture),
                  "--models-out", str(overlap_dir / "m.jsonl"),
                  "--clauses-out", str(overlap_dir / "c.jsonl"),
                  "--map-out", str(overlap_dir / "v.json")])
    overlap_rejected = result.returncode == 2 and "overlap" in result.stderr
    oor_fixture = overlap_dir / "fixture_oor.txt"
    mutated = [line if not line.startswith("window0=") else
               line + f",{prime}" for line in lines]
    oor_fixture.write_text("\n".join(mutated) + "\n")
    result = run([str(solver_bin), "--fixture", str(oor_fixture),
                  "--models-out", str(overlap_dir / "m2.jsonl"),
                  "--clauses-out", str(overlap_dir / "c2.jsonl"),
                  "--map-out", str(overlap_dir / "v2.json")])
    oor_rejected = result.returncode == 2 and "outside field domain" in result.stderr

    # 3d. determinism: second independent run
    run_dir2 = workdir / f"run2_p{prime}"
    run_dir2.mkdir(parents=True, exist_ok=True)
    result = run([str(solver_bin), "--fixture", str(fixture_committed),
                  "--models-out", str(run_dir2 / "models.jsonl"),
                  "--clauses-out", str(run_dir2 / "clauses.jsonl"),
                  "--map-out", str(run_dir2 / "varmap.json")])
    deterministic = (result.returncode == 0
                     and (run_dir2 / "models.jsonl").read_bytes() == models_path.read_bytes()
                     and (run_dir2 / "clauses.jsonl").read_bytes() == clauses_path.read_bytes())

    # 3e. oracle parity on the landed fixture
    oracle_parity = None
    if prime == 7:
        oracle_parity = {
            "expected_projected_models": 5,
            "expected_fp2_candidates": 96,
            "observed_projected_models_tsgn0": len(tsgn0),
            "observed_fp2_candidates": truth["fp2_candidates"],
            "pass": (len(tsgn0) == 5 and truth["fp2_candidates"] == 96
                     and truth["group_order"] == 13
                     and truth["curve"] == {"a": 0, "b": 3}),
        }

    counters = receipt["field_counts"]
    checks = {
        "fixture_deterministic": fixture_deterministic,
        "truth_deterministic": truth_deterministic,
        "solver_status_unsat_after_enumeration": receipt["status"] == 20,
        "model_set_agreement": model_agreement,
        "explanation_soundness": soundness,
        "clause_mutation_rejected": clause_mutation_rejected,
        "model_mutation_rejected": model_mutation_rejected,
        "fixture_overlap_rejected": overlap_rejected,
        "fixture_out_of_range_rejected": oor_rejected,
        "instance_mutations_rejected": len(truth["mutation_rejections"]) == 4,
        "two_window_parity": truth["two_window_parity"],
        "planted_model_present": truth["planted_model_present"],
        "determinism": deterministic,
        "theory_exercised": (counters["predicate_eval"] > 0
                             and counters["replay_failures"] > 0
                             and receipt["clauses_emitted"] > 0),
    }
    if oracle_parity is not None:
        checks["oracle_parity"] = oracle_parity["pass"]

    return {
        "kind": "fp_trail_verification_receipt/v1",
        "prime": prime,
        "fixture": str(fixture_committed.relative_to(ROOT)),
        "fixture_sha256": sha(fixture_committed),
        "curve": truth["curve"],
        "group_order": truth["group_order"],
        "windows": truth["windows"],
        "fp2_candidates": truth["fp2_candidates"],
        "ground_truth_models": len(ground_keys),
        "propagator_models": len(models),
        "clauses_emitted": receipt["clauses_emitted"],
        "explanation_literals": receipt["explanation_literals"],
        "checks": checks,
        "soundness_error": soundness_error,
        "oracle_parity": oracle_parity,
        "solver_receipt": receipt,
        "pass": all(checks.values()),
    }


def main() -> int:
    parser = argparse.ArgumentParser()
    parser.add_argument("--suite-bin", type=Path, default=DEFAULT_SUITE_BIN)
    parser.add_argument("--solver-bin", type=Path, default=DEFAULT_SOLVER_BIN)
    parser.add_argument("--out", type=Path, default=HERE / "verification_receipt.json")
    args = parser.parse_args()

    if not args.suite_bin.is_file():
        print(f"missing suite binary: {args.suite_bin}", file=sys.stderr)
        return 2
    if not args.solver_bin.is_file():
        print(f"missing solver binary: {args.solver_bin}", file=sys.stderr)
        return 2
    # subprocess resolves bare relative names via PATH; pin to absolute
    args.suite_bin = args.suite_bin.resolve()
    args.solver_bin = args.solver_bin.resolve()

    with tempfile.TemporaryDirectory(prefix="fp-trail-verify-") as tmp:
        workdir = Path(tmp)
        receipts = [verify_fixture(p, args.suite_bin, args.solver_bin, workdir)
                    for p in PRIMES]

    overall = all(r["pass"] for r in receipts)
    summary = {
        "kind": "fp_trail_verification_summary/v1",
        "overall_pass": overall,
        "fixtures": receipts,
    }
    args.out.write_text(json.dumps(summary, indent=2, sort_keys=True) + "\n")
    for r in receipts:
        status = "PASS" if r["pass"] else "FAIL"
        failed = [k for k, v in r.get("checks", {}).items() if v is not True]
        print(f"p={r['prime']}: {status} models={r.get('propagator_models')} "
              f"ground={r.get('ground_truth_models')} clauses={r.get('clauses_emitted')}"
              + (f" failed={failed}" if failed else "")
              + (f" error={r.get('error')}" if r.get("error") else ""))
        if not r["pass"]:
            print(json.dumps(r.get("checks", r), indent=2), file=sys.stderr)
    print(f"overall: {'PASS' if overall else 'FAIL'} -> {args.out}")
    return 0 if overall else 1


if __name__ == "__main__":
    sys.exit(main())
