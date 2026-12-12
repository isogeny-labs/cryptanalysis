"""Check exact outputs and deterministic choices without a new timing comparison."""

import argparse
from pathlib import Path
import os

from panel import ARMS, COUNTS, HERE, parse, study, validate


def replay(folder, binary, destination):
    _, cases = validate(folder)
    cpu = min(os.sched_getaffinity(0))
    checked = 0
    with destination.open("x", encoding="ascii") as routes:
        for case in cases:
            path = folder / (case["id"] + ".tsv")
            for count in COUNTS:
                results = {}
                for arm in ARMS:
                    meta = dict(arm=arm, queries=count)
                    worker = study.invoke(binary, path, "batch-" + arm, cpu, (count,))
                    results[arm] = parse({**meta, **worker}, meta)
                    checked += count
                if len({r["checksum"] for r in results.values()}) != 1:
                    raise ValueError(f"replay disagreement at {case['id']} / {count}")
                selected = results["select"]
                print(case["id"], count, selected["method"], selected["checksum"],
                      sep="\t", file=routes)
    if study.sha256(destination) != (HERE / "ROUTES.sha256").read_text().split()[0]:
        raise ValueError("routing or answer trace changed")
    print(f"Replayed all choices and checked {checked} exact outputs.")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("folder", type=Path)
    parser.add_argument("binary", type=Path)
    parser.add_argument("destination", type=Path)
    args = parser.parse_args()
    replay(args.folder, args.binary.resolve(), args.destination)
