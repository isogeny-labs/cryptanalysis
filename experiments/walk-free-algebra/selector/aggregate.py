"""Aggregate matched panel rows into descriptive strata and paired block totals."""

import csv
from pathlib import Path
from statistics import median
import sys

from panel import ARMS, COUNTS, SEEDS


def aggregate(rows):
    stats = dict(batches=len(rows), taylor_choices=sum(r["choice"] == "taylor" for r in rows),
                 misses=sum(float(r["miss_ns"]) > 0 for r in rows),
                 unresolved=sum(r["clear"] == "unresolved" for r in rows),
                 clear_misses=sum(r["clear"] in ARMS[:2] and r["choice"] != r["clear"] for r in rows),
                 miss_ms=sum(float(r["miss_ns"]) for r in rows) / 1e6)
    for arm in (*ARMS, "best"):
        stats[arm + "_ms"] = sum(float(r[arm + "_total"]) for r in rows) / 1e6
        stats[arm + "_peak_kib"] = median(float(r[arm + "_peak"]) for r in rows)
    for arm in ARMS:
        stats[arm + "_max_kib"] = max(int(r[arm + "_max_peak"]) for r in rows)
        stats[arm + "_dispatch_ns"] = median(float(r[arm + "_dispatch"]) for r in rows)
        for block in range(6):
            field = f"{arm}_total_{block}"
            stats[field + "_ms"] = sum(int(r[field]) for r in rows) / 1e6
    return stats


def groups(rows):
    yield "panel", "all", rows
    for field in ("seed", "queries", "radius", "density", "dimension"):
        for key in dict.fromkeys(r[field] for r in rows):
            yield field, key, [r for r in rows if r[field] == key]
    for fields in (("radius", "density"), ("dimension", "degree", "density", "radius")):
        def label(row):
            return "/".join(row[f] for f in fields)
        for key in dict.fromkeys(map(label, rows)):
            yield "/".join(fields), key, [r for r in rows if label(r) == key]


def main(source, destination):
    with source.open(newline="") as stream:
        rows = list(csv.DictReader(stream))
    if len(rows) != 96 * len(COUNTS) or len({(r["id"], r["queries"]) for r in rows}) != len(rows):
        raise ValueError("expected complete panel")
    results = [dict(group=group, value=key, **aggregate(part)) for group, key, part in groups(rows)]
    with destination.open("x", newline="") as stream:
        writer = csv.DictWriter(stream, fieldnames=list(results[0]))
        writer.writeheader()
        writer.writerows(results)
    panel = results[0]
    replicates = [r for r in results if r["group"] == "seed"]
    favorable = (len(replicates) == len(SEEDS)
                 and panel["select_ms"] <= 0.95 * min(panel["horner_ms"], panel["taylor_ms"])
                 and all(r["select_ms"] < min(r["horner_ms"], r["taylor_ms"]) for r in replicates))
    print("Frozen mixed panel criterion met:", favorable)


if __name__ == "__main__":
    main(*map(Path, sys.argv[1:]))
