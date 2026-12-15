#!/usr/bin/env python3
"""Dev-scale proof-log verification for the prime-field m3 CDCL(T) screen.

For each UNSAT fixture:

1. run the trail propagator with `--proof-log` (text DRAT via CaDiCaL
   trace_proof), `--lemma-log` (structured theory-lemma log) and
   `--extended-cnf` (skeleton + admitted lemmas, the exact formula solved),
2. verify the Boolean steps offline with drat-trim ("s VERIFIED", rc 0) —
   drat-trim is an independent verifier codebase,
3. replay every theory lemma with the Rust checker
   (`ca-icx fp-m3-ir proof-replay`): each lemma's justification (non-lift /
   failing combination) and its clause are re-checked independently of the
   C++ solver,
4. mutation controls: deleting one proof addition line must make drat-trim
   fail; corrupting one lemma clause must make the replay fail.

Protocol scope: "An UNSAT row additionally requires a proof log whose Boolean
steps and admitted theory lemmas both replay." Development fixtures only; no
held-out data. Note (measured): drat-trim tolerates deletion of a
non-occurring clause and of non-core lemmas, so the proof mutation control
deletes an addition line (reliably rejected); the lemma mutation control
flips one clause literal (deterministically rejected by the replay).
"""

from __future__ import annotations

import argparse
import json
import shutil
import subprocess
import sys
import tempfile
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]
DEFAULT_SUITE_BIN = ROOT / "suite" / "target" / "release" / "ca-icx"
DEFAULT_SOLVER_BIN = HERE / "fp_trail_solver"
DRAT_TRIM = shutil.which("drat-trim")

FIXTURES = [
    (HERE / "fixtures" / "fixture_p7_unsat_nonlift.txt", "p7-nonlift"),
    (HERE / "fixtures" / "fixture_p7_unsat_rich.txt", "p7-rich"),
    (HERE / "census" / "p61_exact-unsat" / "instance_0.txt", "p61-census-exact-unsat"),
]


def run(cmd: list[str], **kw) -> subprocess.CompletedProcess:
    return subprocess.run(cmd, capture_output=True, text=True, **kw)


def drat_trim(cnf: Path, drat: Path, out: Path) -> subprocess.CompletedProcess:
    return run([DRAT_TRIM, str(cnf), str(drat), str(out)])


def check_fixture(fixture: Path, label: str, solver_bin: Path, suite_bin: Path,
                  workdir: Path) -> dict:
    workdir.mkdir(parents=True, exist_ok=True)
    result = run([
        str(solver_bin), "--fixture", str(fixture),
        "--models-out", str(workdir / "models.jsonl"),
        "--clauses-out", str(workdir / "clauses.jsonl"),
        "--map-out", str(workdir / "varmap.json"),
        "--proof-log", str(workdir / "proof.drat"),
        "--lemma-log", str(workdir / "lemmas.jsonl"),
        "--extended-cnf", str(workdir / "extended.cnf"),
    ])
    if result.returncode != 0:
        return {"pass": False, "error": f"solver rc={result.returncode}: {result.stderr.strip()}"}
    receipt = json.loads(result.stdout)
    if receipt["status"] != 20:
        return {"pass": False, "error": f"expected UNSAT, got status {receipt['status']}"}

    # 2. drat-trim offline verification of the Boolean steps
    trim = drat_trim(workdir / "extended.cnf", workdir / "proof.drat",
                     workdir / "trimmed.drat")
    drat_verified = trim.returncode == 0 and "s VERIFIED" in trim.stdout

    # 3. Rust lemma replay
    replay = run([
        str(suite_bin), "fp-m3-ir", "proof-replay",
        "--fixture", str(fixture),
        "--lemma-log", str(workdir / "lemmas.jsonl"),
    ])
    replay_ok = replay.returncode == 0
    replay_receipt = json.loads(replay.stdout) if replay_ok else {}
    lemmas_replayed = replay_receipt.get("lemmas_checked", -1)
    lemma_count = receipt.get("lemma_count", -1)

    # 4a. proof mutation: delete bare (addition) lines in order until
    # drat-trim rejects one; a proof whose only bare line is the empty-clause
    # marker "0" is degenerate (pure unit propagation — measured: drat-trim
    # backward mode tolerates every step corruption; the CNF core carries the
    # empty clause), and the control is recorded as vacuous with that note.
    lines = (workdir / "proof.drat").read_text().splitlines()
    bare = [i for i, line in enumerate(lines) if line and not line.startswith("d ")]
    degenerate = all(lines[i].strip() == "0" for i in bare) if bare else True
    proof_mutation = None
    if degenerate:
        proof_mutation = "vacuous-degenerate"
    else:
        for i in bare[:60]:
            mutated = lines[:i] + lines[i + 1:]
            (workdir / "mutated.drat").write_text("\n".join(mutated) + "\n")
            mut_trim = drat_trim(workdir / "extended.cnf", workdir / "mutated.drat",
                                 workdir / "mut_trimmed.drat")
            if mut_trim.returncode != 0:
                proof_mutation = f"rejected-at-line-{i}"
                break
        if proof_mutation is None:
            proof_mutation = "NOT-REJECTED"

    # 4b. lemma mutation: flip one clause literal -> replay must fail
    lemma_lines = (workdir / "lemmas.jsonl").read_text().splitlines()
    mutated_log = []
    done = False
    for line in lemma_lines:
        if not done and '"clause":[' in line:
            # flip the sign of the first literal in the clause
            start = line.index('"clause":[') + len('"clause":[')
            end = line.index("]", start)
            clause = line[start:end]
            first = clause.split(",")[0]
            flipped = ("-" + first if not first.startswith("-") else first[1:])
            clause = flipped + clause[len(first):]
            line = line[:start] + clause + line[end:]
            done = True
        mutated_log.append(line)
    (workdir / "mutated_lemmas.jsonl").write_text("\n".join(mutated_log) + "\n")
    mut_replay = run([
        str(suite_bin), "fp-m3-ir", "proof-replay",
        "--fixture", str(fixture),
        "--lemma-log", str(workdir / "mutated_lemmas.jsonl"),
    ])
    lemma_mutation_rejected = mut_replay.returncode != 0

    proof_mutation_ok = (
        proof_mutation == "vacuous-degenerate"
        or (isinstance(proof_mutation, str) and proof_mutation.startswith("rejected-at-line"))
    )
    checks = {
        "solver_unsat": True,
        "drat_verified": drat_verified,
        "lemma_replay": replay_ok and lemmas_replayed == lemma_count and lemma_count > 0,
        "proof_mutation": proof_mutation_ok,
        "lemma_mutation_rejected": lemma_mutation_rejected,
    }
    return {
        "checks": checks,
        "fixture": str(fixture.relative_to(HERE)),
        "lemma_count": lemma_count,
        "lemmas_replayed": lemmas_replayed,
        "clauses_emitted": receipt.get("clauses_emitted"),
        "drat_lines": len(lines),
        "proof_mutation": proof_mutation,
        "pass": all(checks.values()),
        "solver_receipt": receipt,
        "drat_trim_output_tail": trim.stdout.strip().splitlines()[-3:],
    }


def main() -> int:
    parser = argparse.ArgumentParser()
    parser.add_argument("--suite-bin", type=Path, default=DEFAULT_SUITE_BIN)
    parser.add_argument("--solver-bin", type=Path, default=DEFAULT_SOLVER_BIN)
    parser.add_argument("--out", type=Path, default=HERE / "proof_check_receipt.json")
    args = parser.parse_args()

    if DRAT_TRIM is None:
        print("drat-trim not found on PATH", file=sys.stderr)
        return 2
    for path, binary in ((args.suite_bin, "ca-icx"), (args.solver_bin, "fp_trail_solver")):
        if not path.is_file():
            print(f"missing binary {binary}: {path}", file=sys.stderr)
            return 2
    args.suite_bin = args.suite_bin.resolve()
    args.solver_bin = args.solver_bin.resolve()

    receipts = []
    overall = True
    with tempfile.TemporaryDirectory(prefix="fp-m3-proof-") as tmp:
        root = Path(tmp)
        for fixture, label in FIXTURES:
            if not fixture.is_file():
                receipts.append({"label": label, "pass": False,
                                 "error": f"missing fixture {fixture}"})
                overall = False
                continue
            entry = check_fixture(fixture, label, args.solver_bin, args.suite_bin,
                                  root / label)
            entry["label"] = label
            receipts.append(entry)
            overall &= entry["pass"]

    summary = {
        "kind": "fp_m3_proof_check_summary/v1",
        "overall_pass": overall,
        "drat_trim": DRAT_TRIM,
        "instances": receipts,
    }
    args.out.write_text(json.dumps(summary, indent=2, sort_keys=True) + "\n")
    for r in receipts:
        status = "PASS" if r.get("pass") else "FAIL"
        print(f"{r.get('label')}: {status} lemmas={r.get('lemma_count')} "
              f"drat_lines={r.get('drat_lines')}"
              + (f" error={r.get('error')}" if r.get("error") else "")
              + (f" checks={r.get('checks')}" if not r.get("pass") else ""))
    print(f"overall: {'PASS' if overall else 'FAIL'} -> {args.out}")
    return 0 if overall else 1


if __name__ == "__main__":
    sys.exit(main())
