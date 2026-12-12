"""Freeze, execute and analyze the three-policy polynomial experiment on Linux."""

import argparse
import csv
import hashlib
import itertools
import json
import os
from pathlib import Path
import platform
from statistics import median
import subprocess
import sys

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent / "break-even"))
import study  # Reuse the frozen integer oracle, fixture format and process limits.

SEEDS = (0xD4293EC73A1B50F6, 0x6751CF20398FBA42)
DEGREES = ((31, 39, 47), (6, 10, 20), (4, 8, 12), (4, 6, 7))
COUNTS = (1, 64, 112, 256, 512, 1024, 8192)
ARMS = ("horner", "taylor", "select")
ORDERS = (*itertools.permutations(ARMS), ("horner", "horner"), ("horner", "horner"))


def generate(folder):
    folder.mkdir(parents=True, exist_ok=False)
    cases, seen = [], set()
    for seed in SEEDS:
        for dim, degrees in enumerate(DEGREES, 1):
            for degree, density, radius in itertools.product(degrees, ("dense", "sparse"), (1, 2)):
                details, payload = study.case(seed, dim, degree, density, radius)
                path = folder / (details["id"] + ".tsv")
                path.write_text(payload, encoding="ascii")
                streams = {}
                for role in ("support", "coefficients", "queries"):
                    if role == "support" and density == "dense":
                        continue
                    tag = f"break-even/v1|{seed:016x}|{dim}|{degree}|{density}|{radius}|{role}"
                    digest = hashlib.sha256(tag.encode("ascii")).hexdigest()
                    if digest in seen:
                        raise ValueError("duplicate stream")
                    streams[role] = digest
                    seen.add(digest)
                cases.append(dict(details, sha256=study.sha256(path), streams=streams))
    manifest = dict(schema="selector/v1", fixtures=cases, counts=COUNTS, orders=ORDERS,
                    limit_bytes=study.MAX_BYTES, timeout_seconds=study.TIMEOUT)
    path = folder / "manifest.json"
    path.write_text(json.dumps(manifest, indent=2) + "\n", encoding="ascii")
    print(study.sha256(path), " manifest.json")


def validate(folder):
    path = folder / "manifest.json"
    digest = (HERE / "FIXTURES.sha256").read_text().split()[0]
    if study.sha256(path) != digest:
        raise ValueError("unrecognized manifest")
    manifest = json.loads(path.read_text())
    if (manifest["schema"] != "selector/v1" or len(manifest["fixtures"]) != 96
            or manifest["counts"] != list(COUNTS) or manifest["orders"] != list(map(list, ORDERS))
            or manifest["limit_bytes"] != study.MAX_BYTES or manifest["timeout_seconds"] != study.TIMEOUT):
        raise ValueError("incompatible panel")
    for case in manifest["fixtures"]:
        if study.sha256(folder / (case["id"] + ".tsv")) != case["sha256"]:
            raise ValueError(f"modified fixture {case['id']}")
    return digest, manifest["fixtures"]


def schedule(label, count):
    for block, order in enumerate(ORDERS):
        for position, arm in enumerate(order):
            yield dict(case=label, queries=count, block=block, position=position, arm=arm)


def run(folder, binary, raw_path):
    digest, cases = validate(folder)
    binary = binary.resolve()
    cpu = min(os.sched_getaffinity(0))
    model = next(line.split(":", 1)[1].strip() for line in Path("/proc/cpuinfo").read_text().splitlines()
                 if line.startswith("model name"))
    with raw_path.open("x", encoding="ascii") as raw:
        def record(data):
            print(json.dumps(data, sort_keys=True), file=raw, flush=True)

        record(dict(schema="selector/v1", manifest=digest, worker=study.sha256(binary),
                    driver=study.sha256(Path(__file__)), generator=study.sha256(Path(study.__file__)),
                    cpu=cpu, model=model, python=platform.python_version(), host=platform.platform(),
                    revision=subprocess.check_output(["git", "rev-parse", "HEAD"], cwd=HERE, text=True).strip(),
                    limit_bytes=study.MAX_BYTES, timeout_seconds=study.TIMEOUT))
        for index, case in enumerate(cases, 1):
            path = folder / (case["id"] + ".tsv")
            failures = 0
            for count in COUNTS:
                for item in schedule(case["id"], count):
                    sample = study.invoke(binary, path, "batch-" + item["arm"], cpu, (count,))
                    record({**item, **sample})
                    failures += sample["status"] != 0
            print(f"{index}/{len(cases)} {case['id']} failures={failures}", flush=True)


def parse(event, expected):
    if event["status"] != 0 or any(event[field] != value for field, value in expected.items()):
        raise ValueError(f"failed or out-of-order worker at {expected}")
    tag, count, method, dispatch, setup, warm, peak, checksum = event["stdout"].strip().split("\t")
    method = method.lower()
    arm = expected["arm"]
    if (tag != "batch" or int(count) != expected["queries"] or method not in ARMS[:2]
            or (arm != "select" and arm != method)):
        raise ValueError(f"invalid worker response at {expected}")
    row = dict(dispatch=int(dispatch), setup=int(setup), warm=int(warm), peak=int(peak))
    row["total"] = row["dispatch"] + row["setup"] + row["warm"]
    if min(row.values()) < 0 or not row["total"] or not row["peak"]:
        raise ValueError(f"invalid measurement at {expected}")
    return dict(row, method=method, checksum=int(checksum))


def summarize_batch(case, count, events):
    samples = {arm: [] for arm in ARMS}
    controls, checksums = [], set()
    for item in schedule(case["id"], count):
        event = next(events, None)
        if event is None:
            raise ValueError(f"missing worker at {item}")
        sample = parse(event, item)
        checksums.add(sample["checksum"])
        if item["block"] < 6:
            samples[item["arm"]].append(sample)
        else:
            controls.append(sample["total"])
    choices = {v["method"] for v in samples["select"]}
    if len(checksums) != 1 or len(choices) != 1:
        raise ValueError(f"inconsistent answers or routing for {case['id']} / {count}")
    result = {k: v for k, v in case.items() if k != "streams"}
    result.update(queries=count, choice=choices.pop(), checksum=checksums.pop())
    for arm, group in samples.items():
        for key in ("dispatch", "setup", "warm", "total", "peak"):
            result[f"{arm}_{key}"] = median(v[key] for v in group)
        result[f"{arm}_max_peak"] = max(v["peak"] for v in group)
        for block, sample in enumerate(group):
            result[f"{arm}_total_{block}"] = sample["total"]
    best = min(ARMS[:2], key=lambda arm: result[arm + "_total"])
    result["best"] = best
    result["best_total"] = result[best + "_total"]
    result["best_peak"] = result[best + "_peak"]
    result["miss_ns"] = result[result["choice"] + "_total"] - result["best_total"]
    result["select_minus_best_ns"] = result["select_total"] - result["best_total"]
    ratios = [h["total"] / t["total"] for h, t in zip(samples["horner"], samples["taylor"])]
    result["clear"] = study.verdict(ratios)
    result["aa_1"] = controls[0] / controls[1]
    result["aa_2"] = controls[2] / controls[3]
    return result


def summarize(folder, raw_path, output):
    digest, cases = validate(folder)
    with raw_path.open(encoding="ascii") as raw:
        events = (json.loads(line) for line in raw)
        header = next(events)
        if (header["manifest"] != digest or header["schema"] != "selector/v1"
                or header["limit_bytes"] != study.MAX_BYTES or header["timeout_seconds"] != study.TIMEOUT):
            raise ValueError("unmatched provenance")
        rows = [summarize_batch(case, count, events) for case in cases for count in COUNTS]
        if next(events, None) is not None:
            raise ValueError("unexpected trailing event")
    with output.open("x", encoding="ascii", newline="") as stream:
        writer = csv.DictWriter(stream, fieldnames=list(rows[0]))
        writer.writeheader()
        writer.writerows(rows)
    print(f"{len(rows)} complete matched batches, {sum(r['miss_ns'] > 0 for r in rows)} misses")
    for arm in (*ARMS, "best"):
        print(arm, "sum of medians (ns)", sum(r[arm + "_total"] for r in rows))


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    commands = parser.add_subparsers(dest="command", required=True)
    commands.add_parser("generate").add_argument("folder", type=Path)
    launch = commands.add_parser("run")
    launch.add_argument("folder", type=Path)
    launch.add_argument("binary", type=Path)
    launch.add_argument("raw", type=Path)
    summary = commands.add_parser("summarize")
    summary.add_argument("folder", type=Path)
    summary.add_argument("raw", type=Path)
    summary.add_argument("output", type=Path)
    args = parser.parse_args()
    if args.command == "generate":
        generate(args.folder)
    elif args.command == "run":
        run(args.folder, args.binary, args.raw)
    else:
        summarize(args.folder, args.raw, args.output)


if __name__ == "__main__":
    main()
