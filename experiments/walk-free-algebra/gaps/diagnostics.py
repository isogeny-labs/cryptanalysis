"""Matched tree-shape contrasts and post-hoc layout sensitivity from summary.csv."""

from collections import Counter
import csv
from pathlib import Path
from statistics import median
import sys


def matched(rows, layout):
    subset = [r for r in rows if r["layout"] == layout]
    index = {tuple(r[k] for k in ("seed", "dimension", "degree", "terms", "radius", "queries")): r
             for r in subset}
    if len(index) != len(subset) or len(index) != 30:
        raise ValueError(f"incomplete or duplicate {layout} cases")
    return index


def main(path):
    with path.open(newline="") as stream:
        rows = list(csv.DictReader(stream))
    primary = [r for r in rows if r["primary"] == "True"]
    if len(rows) != 330 or len(primary) != 120:
        raise ValueError("incomplete summary")
    adjacent = matched(primary, "adjacent")
    spaced = matched(primary, "spaced")
    if adjacent.keys() != spaced.keys():
        raise ValueError("unmatched supports")
    pairs = [(adjacent[k], spaced[k]) for k in adjacent]
    for arm in ("horner", "taylor"):
        field = arm + "_total"
        ratios = [float(s[field]) / float(a[field]) for a, s in pairs]
        print(arm, "median spaced/adjacent", median(ratios), "above one", sum(x > 1 for x in ratios))
    print("Adjacent and spaced winners", Counter((a["best"], s["best"]) for a, s in pairs))
    print("Both clear", Counter((a["best"], s["best"]) for a, s in pairs
                                if a["clear"] == s["clear"] == "True"))
    for name, part in (("all eligible", primary),
                       ("matched only", [r for pair in pairs for r in pair]),
                       ("omit compact", [r for r in primary if r["layout"] != "compact"])):
        sums = {arm: sum(float(r[arm + "_total"]) for r in part) / 1e6
                for arm in ("select", "cutoff", "gaps")}
        print(name, len(part), "ms", sums, "reduction vs cutoff", 1 - sums["gaps"] / sums["cutoff"])


if __name__ == "__main__":
    main(Path(sys.argv[1]))
