"""Generate, run, and summarize the frozen polynomial break-even experiment."""

import argparse
import csv
import hashlib
import itertools
import json
import math
import os
from pathlib import Path
import platform
import random
import resource
from statistics import median
import subprocess

SEEDS = (0x2D9CE04B950A73D1, 0x7B089CA6D4362FE5)
DEGREES = ((13, 41), (7, 19), (5, 11), (3, 8))
PREFIXES = (1, 64, 1024, 8192)
REFINED_PREFIXES = (64, 80, 96, 112, 128, 160, 192, 256, 1024)
MAX_BYTES = 128 << 20
TIMEOUT = 45


def sha256(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def stream(seed, dimension, degree, density, radius, purpose):
    tag = f"break-even/v1|{seed:016x}|{dimension}|{degree}|{density}|{radius}|{purpose}"
    return random.Random(int.from_bytes(hashlib.sha256(tag.encode("ascii")).digest(), "big"))


def reference(point, terms, degree):
    powers = [[x ** e for e in range(degree + 1)] for x in point]
    return sum(coefficient * math.prod(axis[e] for axis, e in zip(powers, exponents))
               for exponents, coefficient in terms)


def case(seed, dimension, degree, density, radius):
    full = list(itertools.product(range(degree + 1), repeat=dimension))
    if density == "dense":
        support = full
    else:
        rng = stream(seed, dimension, degree, density, radius, "support")
        support = [full[0], *sorted(rng.sample(full[1:-1], max(2, len(full) // 10) - 2)), full[-1]]
    rng = stream(seed, dimension, degree, density, radius, "coefficients")
    terms = [(exp, rng.choice((-3, -2, -1, 1, 2, 3))) for exp in support]
    points = list(itertools.product(range(-radius, radius + 1), repeat=dimension))
    rng = stream(seed, dimension, degree, density, radius, "queries")
    queries = []
    while len(queries) < PREFIXES[-1]:
        cycle = list(range(len(points)))
        rng.shuffle(cycle)
        queries.extend(cycle)
    code = f"{seed:016x}-{dimension}v-d{degree:02d}-{density}-r{radius}"
    records = [f"{dimension} {radius} {len(terms)} {len(points)}"]
    records.extend(f"{coefficient}\t" + " ".join(map(str, exponents)) for exponents, coefficient in terms)
    records.extend(f"{reference(point, terms, degree)}\t" + " ".join(map(str, point)) for point in points)
    records.append(" ".join(map(str, queries[:PREFIXES[-1]])))
    return {
        "id": code,
        "seed": f"{seed:016x}",
        "dimension": dimension,
        "degree": degree,
        "density": density,
        "radius": radius,
        "terms": len(terms),
        "points": len(points),
    }, "\n".join(records) + "\n"


def generate(folder):
    folder.mkdir(parents=True, exist_ok=False)
    cases = []
    for seed in SEEDS:
        for dimension, degrees in enumerate(DEGREES, 1):
            for degree, density, radius in itertools.product(degrees, ("dense", "sparse"), (1, 2)):
                details, payload = case(seed, dimension, degree, density, radius)
                fixture = folder / f"{details['id']}.tsv"
                fixture.write_text(payload, encoding="ascii")
                cases.append({**details, "sha256": sha256(fixture)})
    manifest = {"schema": "break-even/v1", "fixtures": cases, "prefixes": PREFIXES,
                "rss_limit_kind": "RLIMIT_AS", "limit_bytes": MAX_BYTES, "timeout_seconds": TIMEOUT}
    (folder / "manifest.json").write_text(json.dumps(manifest, indent=2) + "\n", encoding="ascii")
    print(f"Frozen {len(cases)} fixtures. Manifest SHA-256 {sha256(folder / 'manifest.json')}")


def invoke(binary, fixture, arm, cpu, prefixes):
    def restrict():
        os.sched_setaffinity(0, {cpu})
        resource.setrlimit(resource.RLIMIT_AS, (MAX_BYTES, MAX_BYTES))

    try:
        arguments = [binary, fixture, arm, ",".join(map(str, prefixes))]
        command = subprocess.run(arguments, capture_output=True, text=True,
                                 preexec_fn=restrict, timeout=TIMEOUT)
    except subprocess.TimeoutExpired as exc:
        return {"status": "timeout",
                "stdout": (exc.stdout or b"").decode(errors="replace"),
                "stderr": (exc.stderr or b"").decode(errors="replace")}
    return {"status": command.returncode, "stdout": command.stdout, "stderr": command.stderr}


def run(binary, folder, expected_hash, raw_path, refine):
    manifest_path = folder / "manifest.json"
    assert sha256(manifest_path) == expected_hash, "fixture manifest hash mismatch"
    manifest = json.loads(manifest_path.read_text())
    assert manifest["schema"] == "break-even/v1" and len(manifest["fixtures"]) == 64
    for entry in manifest["fixtures"]:
        fixture = folder / f"{entry['id']}.tsv"
        assert sha256(fixture) == entry["sha256"], f"input mismatch for {entry['id']}"
    selected = manifest["fixtures"]
    prefixes = PREFIXES
    if refine:
        prefixes = REFINED_PREFIXES
        selected = [case for case in selected if case["density"] == "dense" and case["radius"] == 1
                    and (case["dimension"], case["degree"]) in ((3, 11), (4, 8))]
        assert len(selected) == 4
    cpu = min(os.sched_getaffinity(0))
    binary = binary.resolve()
    with raw_path.open("x", encoding="utf-8") as raw:
        def write(event):
            print(json.dumps(event, sort_keys=True), file=raw, flush=True)

        write({"kind": "provenance", "fixture_sha256": expected_hash, "worker_sha256": sha256(binary),
               "python": platform.python_version(), "host": platform.platform(), "cpu": cpu,
               "as_limit_bytes": MAX_BYTES, "timeout_seconds": TIMEOUT,
               "prefixes": prefixes, "cases": [case["id"] for case in selected]})
        for index, entry in enumerate(selected, 1):
            label = entry["id"]
            fixture = folder / f"{label}.tsv"
            check = invoke(binary, fixture, "check", cpu, prefixes)
            write({"kind": "check", "case": label, **check})
            for kind, count in (("ab", 6), ("aa", 2)):
                for replicate in range(count):
                    order = ("horner", "taylor") if kind == "ab" else ("horner", "horner")
                    if replicate % 2:
                        order = order[::-1]
                    for position, arm in enumerate(order):
                        result = invoke(binary, fixture, arm, cpu, prefixes)
                        write({"kind": kind, "case": label, "replicate": replicate, "position": position,
                               "arm": arm, **result})
            print(f"{index}/{len(selected)} {label} parity_status={check['status']}", flush=True)


def parse_worker(event, prefixes):
    rows = [line.split("\t") for line in event["stdout"].splitlines()]
    if event["status"] != 0 or len(rows) != len(prefixes) + 1 or rows[0][0] != "setup":
        return None
    setup, rss, baseline_peak, setup_peak, model = map(int, rows[0][1:])
    measurements = {}
    for row, prefix in zip(rows[1:], prefixes):
        assert row[0] == "query" and int(row[1]) == prefix
        warm, peak, checksum = map(int, row[2:])
        measurements[prefix] = {"setup": setup, "rss": rss, "baseline_peak": baseline_peak,
                                "setup_peak": setup_peak, "model": model, "warm": warm, "peak": peak,
                                "checksum": checksum, "total": warm + setup}
    return measurements


def median_value(sides, key):
    return median(value[key] for value in sides)


def verdict(ratios):
    if len(ratios) != 6:
        return "incomplete"
    if min(ratios) > 1 and median(ratios) >= 1.05:
        return "taylor"
    if max(ratios) < 1 and median(ratios) <= 1 / 1.05:
        return "horner"
    return "unresolved"


def summarize(folder, raw_path, output):
    manifest = json.loads((folder / "manifest.json").read_text())
    events = [json.loads(line) for line in raw_path.read_text().splitlines()]
    assert events[0]["fixture_sha256"] == sha256(folder / "manifest.json")
    prefixes = events[0].get("prefixes", PREFIXES)
    selected = set(events[0].get("cases", (entry["id"] for entry in manifest["fixtures"])))
    by_case = {label: [] for label in selected}
    for event in events[1:]:
        by_case[event["case"]].append(event)
    rows = []
    checks = []
    for case_spec in manifest["fixtures"]:
        label = case_spec["id"]
        if label not in selected:
            continue
        measurements = by_case[label]
        assert len(measurements) == 17, f"incomplete recording for {label}"
        check = measurements[0]
        assert check["kind"] == "check"
        checks.append(check["status"] == 0 and check["stdout"].strip() == "check\t8192\t8192")
        ab = {}
        aa = {}
        for event in measurements[1:]:
            parsed = parse_worker(event, prefixes)
            if event["kind"] == "ab":
                ab.setdefault(event["replicate"], {})[event["arm"]] = parsed
            else:
                aa.setdefault(event["replicate"], {})[event["position"]] = parsed
        for prefix in prefixes:
            h, t = [], []
            for pair in ab.values():
                if pair.get("horner") and pair.get("taylor"):
                    h.append(pair["horner"][prefix])
                    t.append(pair["taylor"][prefix])
                    assert h[-1]["checksum"] == t[-1]["checksum"], label
            row = {**case_spec, "queries": prefix, "matched_pairs": len(h),
                   "exact": checks[-1], "total_winner": "incomplete", "warm_winner": "incomplete"}
            for metric in ("setup", "warm", "total", "peak", "model", "baseline_peak", "setup_peak"):
                for name, values in (("horner", h), ("taylor", t)):
                    row[f"{name}_{metric}"] = median_value(values, metric) if values else ""
            for metric in ("warm", "total"):
                ratios = [a[metric] / b[metric] for a, b in zip(h, t)]
                row[f"{metric}_winner"] = verdict(ratios) if checks[-1] else "incomplete"
                row[f"{metric}_h_over_t"] = median(ratios) if ratios else ""
                row[f"{metric}_ratio_min"] = min(ratios, default="")
                row[f"{metric}_ratio_max"] = max(ratios, default="")
            noise = [pair[0][prefix]["warm"] / pair[1][prefix]["warm"]
                     for pair in aa.values() if pair.get(0) and pair.get(1)]
            row["aa_warm_ratio_min"] = min(noise, default="")
            row["aa_warm_ratio_max"] = max(noise, default="")
            rows.append(row)
    with output.open("x", encoding="utf-8", newline="") as stream_file:
        writer = csv.DictWriter(stream_file, fieldnames=list(rows[0]))
        writer.writeheader()
        writer.writerows(rows)
    print(f"{sum(checks)}/{len(checks)} fixtures passed exact parity. Wrote {len(rows)} paired rows.")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    commands = parser.add_subparsers(dest="command", required=True)
    new = commands.add_parser("generate")
    new.add_argument("fixtures", type=Path)
    launch = commands.add_parser("run")
    launch.add_argument("binary", type=Path)
    launch.add_argument("fixtures", type=Path)
    launch.add_argument("manifest_sha256")
    launch.add_argument("raw", type=Path)
    launch.add_argument("--refine", action="store_true")
    summary = commands.add_parser("summarize")
    summary.add_argument("fixtures", type=Path)
    summary.add_argument("raw", type=Path)
    summary.add_argument("summary", type=Path)
    args = parser.parse_args()
    if args.command == "generate":
        generate(args.fixtures)
    elif args.command == "run":
        run(args.binary, args.fixtures, args.manifest_sha256, args.raw, args.refine)
    else:
        summarize(args.fixtures, args.raw, args.summary)


if __name__ == "__main__":
    main()
