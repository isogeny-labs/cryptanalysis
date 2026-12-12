"""Execute, validate, replay and summarize the frozen exponent gap panel."""

import argparse
import csv
import json
import os
from pathlib import Path
import platform
from statistics import median
import subprocess

from fixtures import ARMS, COUNTS, HERE, ORDERS, SCHEMA, SEEDS, study, validate

BLOCKS = len(ORDERS) - 1
POLICIES = ARMS[2:]


def schedule(case, count, replay=False):
    orders = [ARMS] if replay else ORDERS
    for block, group in enumerate(orders):
        for position, arm in enumerate(group):
            yield dict(case=case["id"], count=count, block=block, position=position, arm=arm)


def parse(event, expected, case):
    if event is None or event["status"] != 0 or any(event[k] != v for k, v in expected.items()):
        raise ValueError(f"missing, failed or out-of-order process at {expected}")
    tag, count, method, *values = event["stdout"].strip().split("\t")
    arm = expected["arm"]
    route = case["routes"][str(expected["count"])].get(arm, arm)
    if tag != "batch" or int(count) != expected["count"] or method.lower() != route:
        raise ValueError(f"count or routing mismatch at {expected}")
    dispatch, setup, warm, peak, checksum = map(int, values)
    total = dispatch + setup + warm
    if min(dispatch, setup, warm) < 0 or min(total, peak) <= 0:
        raise ValueError(f"invalid observation at {expected}")
    return dict(dispatch=dispatch, setup=setup, warm=warm, total=total, peak=peak, checksum=checksum)


def run(folder, binary, raw_path, replay):
    digest, cases = validate(folder)
    binary = binary.resolve()
    cpu = min(os.sched_getaffinity(0))
    model = next(line.split(":", 1)[1].strip() for line in Path("/proc/cpuinfo").read_text().splitlines()
                 if line.startswith("model name"))
    failures = checked = 0
    with raw_path.open("x", encoding="ascii") as raw:
        def record(data):
            print(json.dumps(data, sort_keys=True), file=raw, flush=True)

        record(dict(schema=SCHEMA, manifest=digest, worker=study.sha256(binary), replay=replay,
                    sources={f.name: study.sha256(f) for f in
                             (HERE / "fixtures.py", HERE / "compare.py", Path(study.__file__))},
                    revision=subprocess.check_output(["git", "rev-parse", "HEAD"], cwd=HERE, text=True).strip(),
                    cpu=cpu, model=model, host=platform.platform(), python=platform.python_version(),
                    limit_bytes=study.MAX_BYTES, timeout_seconds=study.TIMEOUT))
        for index, case in enumerate(cases, 1):
            path = folder / (case["id"] + ".tsv")
            for count in COUNTS:
                checksums = set()
                for item in schedule(case, count, replay):
                    event = {**item, **study.invoke(binary, path, "batch-" + item["arm"], cpu, (count,))}
                    record(event)
                    try:
                        checksums.add(parse(event, item, case)["checksum"])
                        checked += count
                    except ValueError as error:
                        print(error, flush=True)
                        failures += 1
                if len(checksums) != 1:
                    failures += 1
            print(f"{index}/{len(cases)} {case['id']} cumulative failures={failures}", flush=True)
    if failures:
        raise ValueError(f"{failures} failures, retained in {raw_path}")
    print(f"{checked} exact output checks")


def summarize_batch(case, count, events):
    samples = {arm: [] for arm in ARMS}
    controls, checksums = [], set()
    for item in schedule(case, count):
        sample = parse(next(events, None), item, case)
        checksums.add(sample["checksum"])
        if item["block"] < BLOCKS:
            samples[item["arm"]].append(sample)
        else:
            controls.append(sample["total"])
    if len(checksums) != 1:
        raise ValueError(f"checksum mismatch for {case['id']} / {count}")
    row = {k: v for k, v in case.items() if k != "routes"}
    primary = (case["layout"] != "dense" and case["radius"] == 1
               and count >= {3: 1024, 4: 2048}[case["dimension"]])
    row.update(queries=count, primary=primary, checksum=checksums.pop(),
               noise=max(controls) / min(controls))
    for arm, group in samples.items():
        for field in ("dispatch", "setup", "warm", "total", "peak"):
            row[f"{arm}_{field}"] = median(value[field] for value in group)
        row[arm + "_max_kib"] = max(value["peak"] for value in group)
        for block, value in enumerate(group):
            row[f"{arm}_{block}"] = value["total"]
    best, other = sorted(ARMS[:2], key=lambda arm: row[arm + "_total"])
    ratios = [x["total"] / y["total"] for x, y in zip(samples[other], samples[best])]
    row.update(best=best, best_total=row[best + "_total"], best_peak=row[best + "_peak"],
               clear=min(ratios) > 1 and median(ratios) >= 1.05)
    for arm in POLICIES:
        choice = case["routes"][str(count)][arm]
        row[arm + "_choice"] = choice
        row[arm + "_loss"] = row[choice + "_total"] - row["best_total"]
        row[arm + "_excess"] = row[arm + "_total"] - row["best_total"]
    return row


def aggregate(rows):
    stats = dict(batches=len(rows), clear=sum(r["clear"] for r in rows))
    for arm in (*ARMS, "best"):
        stats[arm + "_ms"] = sum(r[arm + "_total"] for r in rows) / 1e6
        stats[arm + "_peak_kib"] = median(r[arm + "_peak"] for r in rows)
    for arm in ARMS:
        stats[arm + "_dispatch_ns"] = median(r[arm + "_dispatch"] for r in rows)
        stats[arm + "_max_kib"] = max(r[arm + "_max_kib"] for r in rows)
        for block in range(BLOCKS):
            stats[f"{arm}_{block}_ms"] = sum(r[f"{arm}_{block}"] for r in rows) / 1e6
    for arm in POLICIES:
        misses = [r for r in rows if r[arm + "_loss"] > 0]
        stats[arm + "_misses"] = len(misses)
        stats[arm + "_clear_misses"] = sum(r["clear"] for r in misses)
        stats[arm + "_loss_ms"] = sum(r[arm + "_loss"] for r in rows) / 1e6
        stats[arm + "_excess_ms"] = sum(r[arm + "_excess"] for r in rows) / 1e6
    return stats


def groups(rows):
    for name, subset in (("all", rows), ("primary", [r for r in rows if r["primary"]])):
        yield dict(panel=name, group="total", value="all", **aggregate(subset))
        for fields in [("seed",), ("layout",), ("queries",), ("radius",),
                       ("dimension", "degree", "terms", "radius", "layout")]:
            parts = {}
            for row in subset:
                parts.setdefault("/".join(str(row[k]) for k in fields), []).append(row)
            for value, part in parts.items():
                yield dict(panel=name, group="/".join(fields), value=value, **aggregate(part))


def passes(total, seeds, arm):
    return (len(seeds) == len(SEEDS)
            and total["gaps_ms"] <= 0.95 * total[arm + "_ms"]
            and total["gaps_loss_ms"] < total[arm + "_loss_ms"]
            and all(r["gaps_ms"] < r[arm + "_ms"] for r in seeds))


def summarize(folder, raw_path, output):
    digest, cases = validate(folder)
    with raw_path.open(encoding="ascii") as raw:
        events = (json.loads(line) for line in raw)
        header = next(events)
        if (header["manifest"] != digest or header["schema"] != SCHEMA or header["replay"]
                or header["limit_bytes"] != study.MAX_BYTES or header["timeout_seconds"] != study.TIMEOUT):
            raise ValueError("mismatched provenance or replay in place of measurements")
        rows = [summarize_batch(case, count, events) for case in cases for count in COUNTS]
        if next(events, None) is not None:
            raise ValueError("unexpected trailing process")
    stats = list(groups(rows))
    primary = [r for r in stats if r["panel"] == "primary"]
    total = primary[0]
    seeds = [r for r in primary if r["group"] == "seed"]
    if len(rows) != 330 or total["batches"] != 120:
        raise ValueError("incorrect denominator")
    output.mkdir(parents=True, exist_ok=False)
    for name, table in (("summary", rows), ("groups", stats)):
        with (output / (name + ".csv")).open("x", newline="") as stream:
            writer = csv.DictWriter(stream, fieldnames=list(table[0]))
            writer.writeheader()
            writer.writerows(table)
    for arm in ("select", "cutoff"):
        print(f"Primary comparison with {arm} passed: {passes(total, seeds, arm)}")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    commands = parser.add_subparsers(dest="mode", required=True)
    for mode in ("run", "replay", "summarize"):
        command = commands.add_parser(mode)
        command.add_argument("folder", type=Path)
        if mode != "summarize":
            command.add_argument("binary", type=Path)
        command.add_argument("raw", type=Path)
        if mode == "summarize":
            command.add_argument("output", type=Path)
    args = parser.parse_args()
    if args.mode == "summarize":
        summarize(args.folder, args.raw, args.output)
    else:
        run(args.folder, args.binary, args.raw, args.mode == "replay")
