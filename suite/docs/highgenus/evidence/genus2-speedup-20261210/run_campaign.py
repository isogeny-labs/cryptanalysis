#!/usr/bin/env python3
"""Run the frozen, resumable Picard fold/no-fold campaign."""
import argparse
import datetime as dt
import hashlib
import json
import os
from pathlib import Path
import subprocess
import time

STUDY = "genus2-walk-fast-comb-20261210"
ARMS = ("baseline", "candidate")


def sha256(path: Path) -> str:
    h = hashlib.sha256()
    with path.open("rb") as f:
        for block in iter(lambda: f.read(1 << 20), b""):
            h.update(block)
    return h.hexdigest()


def command_text(argv) -> str:
    return subprocess.run(argv, capture_output=True, text=True, check=True).stdout.strip()


def environment(root: Path, binary: Path, seeds_path: Path, amendment: Path | None = None) -> dict:
    cpu = None
    cpuinfo = Path("/proc/cpuinfo")
    if cpuinfo.exists():
        for line in cpuinfo.read_text().splitlines():
            if line.startswith("model name"):
                cpu = line.split(":", 1)[1].strip()
                break
    return {
        "schema": "genus2-walk-fast-comb-environment/v1",
        "study": STUDY,
        "captured_utc": dt.datetime.now(dt.timezone.utc).isoformat(),
        "source_commit": command_text(["git", "rev-parse", "HEAD"]),
        "source_status": command_text(["git", "status", "--porcelain"]),
        "binary": str(binary),
        "binary_sha256": sha256(binary),
        "seeds_sha256": sha256(seeds_path),
        "prereg_sha256": sha256(Path(__file__).with_name("PREREG.md")),
        "amendment_sha256": sha256(amendment.resolve()) if amendment else None,
        "cargo_lock_sha256": sha256(root / "suite" / "Cargo.lock"),
        "rustc": command_text(["rustc", "--version"]),
        "cargo": command_text(["cargo", "--version"]),
        "platform": command_text(["uname", "-a"]),
        "cpu": cpu,
        "cpus_online": os.cpu_count(),
        "thread_environment": {k: v for k, v in os.environ.items() if k in {
            "RAYON_NUM_THREADS", "OMP_NUM_THREADS", "OPENBLAS_NUM_THREADS",
            "MKL_NUM_THREADS", "CARGO_BUILD_JOBS", "CA_ARCH", "CA_LTO",
        }},
    }


def invoke(binary: Path, cell: dict, arm: str, timeout: int, fb_cap: int | None = None) -> dict:
    argv = [
        str(binary), "hec", "run", "--model", "hyperelliptic", "--genus", "2",
        "--source", "jacobi", "--relations", "walk",
        "--n-bits", f"{cell['requested_nbits']},56",
        "--seed", str(cell["curve_seed"]),
        "--run-seed", str(cell["run_seed"]), "--json",
    ]
    if arm == "candidate":
        argv.extend(["--fast-places", "--restart-comb", "8"])
    if fb_cap is not None:
        argv.extend(["--fb-cap", str(fb_cap)])
    started = dt.datetime.now(dt.timezone.utc).isoformat()
    t0 = time.monotonic_ns()
    timed_out = False
    try:
        proc = subprocess.run(argv, capture_output=True, text=True, timeout=timeout)
        code, stdout, stderr = proc.returncode, proc.stdout, proc.stderr
    except subprocess.TimeoutExpired as e:
        code, timed_out = None, True
        stdout = e.stdout.decode() if isinstance(e.stdout, bytes) else (e.stdout or "")
        stderr = e.stderr.decode() if isinstance(e.stderr, bytes) else (e.stderr or "")
    wall_ns = time.monotonic_ns() - t0
    report = None
    parse_error = None
    try:
        report = json.loads(stdout)
    except Exception as e:
        parse_error = str(e)
    return {
        "argv": argv,
        "started_utc": started,
        "exit": code,
        "timed_out": timed_out,
        "external_wall_ns": wall_ns,
        "stdout_sha256": hashlib.sha256(stdout.encode()).hexdigest(),
        "stderr": stderr,
        "parse_error": parse_error,
        "report": report,
    }


def metrics(row: dict) -> dict:
    report = row.get("report")
    if not isinstance(report, dict):
        return {"verified": False}
    try:
        ic = report["index_calculus"]
        la = report["linear_algebra"]
        factor_base_size = report["factor_base"]["size"]
        matrix_columns = la["stats"]["columns_in"]
        # Current reports have no top-level `fold` object. The unfolded arm
        # sends every factor-base column to LA; folding is witnessed by the
        # smaller input matrix, not by the requested arm label.
        fold_applied = matrix_columns < factor_base_size
        return {
            "verified": ic["verified"] is True,
            "status": report.get("status"),
            "n": report["group"]["n"],
            "n_bits": report["group"]["n_bits"],
            "factor_base_size": factor_base_size,
            "fold_applied": fold_applied,
            "fast_places": report["relations"]["fast_places"],
            "restart_comb": report["relations"]["restart_comb"],
            "matrix_columns": matrix_columns,
            "representative_columns": matrix_columns if fold_applied else None,
            "ic_group_ops": ic["group_ops"],
            "relation_rows": report["relations"]["total"],
            "la_rounds": la["rounds"],
            "la_mulmods": la["stats"]["mulmods"],
            "la_seconds": la["seconds"],
            "engine_seconds_total": report["seconds_total"],
            "external_wall_seconds": row["external_wall_ns"] / 1e9,
        }
    except (KeyError, TypeError) as e:
        return {"verified": False, "metrics_error": repr(e)}


def main() -> None:
    ap = argparse.ArgumentParser()
    ap.add_argument("--binary", type=Path, required=True)
    ap.add_argument("--seeds", type=Path, required=True)
    ap.add_argument("--out", type=Path, required=True)
    ap.add_argument("--timeout", type=int, default=300)
    ap.add_argument("--only-nbits", type=int)
    ap.add_argument("--fb-cap", type=int)
    ap.add_argument("--amendment", type=Path)
    args = ap.parse_args()
    root = Path.cwd()
    binary = args.binary.resolve()
    seeds_path = args.seeds.resolve()
    out = args.out.resolve()
    out.mkdir(parents=True, exist_ok=True)
    seeds = json.loads(seeds_path.read_text())
    if seeds["study"] != STUDY or seeds["schema"] != "genus2-walk-fast-comb-seeds/v1":
        raise SystemExit("wrong seed manifest")
    if args.only_nbits is not None:
        seeds["cells"] = [c for c in seeds["cells"] if c["requested_nbits"] == args.only_nbits]
        if not seeds["cells"]:
            raise SystemExit("no cells selected")
    env = environment(root, binary, seeds_path, args.amendment)
    env_path = out / "environment.json"
    if env_path.exists():
        old = json.loads(env_path.read_text())
        for key in ("source_commit", "binary_sha256", "seeds_sha256", "prereg_sha256", "amendment_sha256", "cargo_lock_sha256"):
            if old[key] != env[key]:
                raise SystemExit(f"resume identity mismatch: {key}")
    else:
        env_path.write_text(json.dumps(env, indent=2) + "\n")
    raw_path = out / "runs.jsonl"
    done = set()
    if raw_path.exists():
        with raw_path.open() as f:
            for line in f:
                row = json.loads(line)
                done.add((row["requested_nbits"], row["replicate"], row["repetition"], row["arm"]))
    total = len(seeds["cells"]) * seeds["timing_repetitions"] * len(ARMS)
    with raw_path.open("a") as raw:
        for cell in seeds["cells"]:
            for rep in range(seeds["timing_repetitions"]):
                order = ARMS if (cell["replicate_index"] + rep) % 2 == 0 else ARMS[::-1]
                for arm in order:
                    key = (cell["requested_nbits"], cell["replicate"], rep, arm)
                    if key in done:
                        continue
                    result = invoke(binary, cell, arm, args.timeout, args.fb_cap)
                    row = {
                        "schema": "genus2-walk-fast-comb-run/v1",
                        "study": STUDY,
                        "requested_nbits": cell["requested_nbits"],
                        "replicate": cell["replicate"],
                        "replicate_index": cell["replicate_index"],
                        "repetition": rep,
                        "arm": arm,
                        "fb_cap": args.fb_cap,
                        **result,
                    }
                    row["metrics"] = metrics(row)
                    raw.write(json.dumps(row, separators=(",", ":")) + "\n")
                    raw.flush()
                    m = row["metrics"]
                    print(
                        f"nb={key[0]} {key[1]} rep={rep} {arm:6s} "
                        f"exit={row['exit']} verified={m.get('verified')} "
                        f"wall={m.get('external_wall_seconds', row['external_wall_ns'] / 1e9):.3f}s",
                        flush=True,
                    )
    rows = [json.loads(line) for line in raw_path.read_text().splitlines()]
    print(f"raw={raw_path} rows={len(rows)}/{total}")
    if len(rows) != total:
        raise SystemExit("campaign incomplete")


if __name__ == "__main__":
    main()
