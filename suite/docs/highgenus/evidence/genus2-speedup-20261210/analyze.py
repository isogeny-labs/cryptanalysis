#!/usr/bin/env python3
"""Frozen analysis for the Picard plane-quartic fold scaling campaign."""
import argparse
import json
import math
from pathlib import Path
import statistics as st

from run_campaign import metrics as extract_metrics

METRICS = ("external_wall_seconds", "engine_seconds_total", "relation_rows", "ic_group_ops", "la_mulmods")


def median(xs):
    return st.median(xs)


def geomean(xs):
    if not xs or any(x <= 0 for x in xs):
        return None
    return math.exp(sum(math.log(x) for x in xs) / len(xs))


def slope(points):
    points = [(x, y) for x, y in points if x > 0 and y is not None and y > 0]
    if len(points) < 2:
        return None
    lx = [math.log(x) for x, _ in points]
    ly = [math.log(y) for _, y in points]
    mx, my = sum(lx) / len(lx), sum(ly) / len(ly)
    den = sum((x - mx) ** 2 for x in lx)
    return sum((x - mx) * (y - my) for x, y in zip(lx, ly)) / den if den else None


def cell_rows(rows, nbits, replicate, arm):
    return [r for r in rows if r["requested_nbits"] == nbits and r["replicate"] == replicate and r["arm"] == arm]


def cell_summary(rows, nbits, replicate, arm):
    rs = sorted(cell_rows(rows, nbits, replicate, arm), key=lambda r: r["repetition"])
    ms = [r["metrics"] for r in rs]
    good = all(r["exit"] == 0 and not r["timed_out"] and m.get("verified") for r, m in zip(rs, ms))
    expected_fast = arm == "candidate"
    expected_comb = 8 if expected_fast else 0
    fold_ok = all(
        m.get("fast_places") is expected_fast and m.get("restart_comb") == expected_comb
        for m in ms
    )
    out = {
        "requested_nbits": nbits,
        "replicate": replicate,
        "arm": arm,
        "runs": len(rs),
        "all_verified": good,
        "fold_state_ok": fold_ok,
        "failures": [r["repetition"] for r, m in zip(rs, ms) if not (r["exit"] == 0 and m.get("verified"))],
    }
    if not ms:
        return out
    out["n"] = int(ms[0]["n"])
    out["n_bits"] = ms[0]["n_bits"]
    for metric in METRICS:
        vals = [m[metric] for m in ms]
        out[metric] = {"values": vals, "median": median(vals), "unique": sorted(set(vals))}
    for key in ("factor_base_size", "representative_columns", "la_seconds"):
        vals = [m[key] for m in ms]
        present = [v for v in vals if v is not None]
        out[key] = {
            "values": vals,
            "median": median(present) if present else None,
            "unique": sorted(set(present)),
        }
    if arm == "baseline" and len(rs) == 5:
        even = [r["metrics"]["external_wall_seconds"] for r in rs if r["repetition"] % 2 == 0]
        odd = [r["metrics"]["external_wall_seconds"] for r in rs if r["repetition"] % 2 == 1]
        out["aa_even_over_odd"] = median(even) / median(odd)
    return out


def fit_sizes(cells, sizes, replicates, metric, arm, excluded=None):
    points = []
    for nb in sizes:
        cs = [cells[(nb, r, arm)] for r in replicates if r != excluded]
        ns = [c["n"] for c in cs]
        ys = [c[metric]["median"] for c in cs]
        points.append((geomean(ns), geomean(ys)))
    return slope(points), points


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("raw", type=Path)
    ap.add_argument("--out", type=Path, required=True)
    args = ap.parse_args()
    rows = [json.loads(line) for line in args.raw.read_text().splitlines()]
    # The raw reports are immutable. Recompute derived metrics with the fixed
    # schema adapter so early rows retain their evidence even if their cached
    # metrics used the historical top-level `fold` field.
    for row in rows:
        if isinstance(row.get("report"), dict):
            row["metrics"] = extract_metrics(row)
    sizes = sorted(set(r["requested_nbits"] for r in rows))
    replicates = sorted(set(r["replicate"] for r in rows))
    cells = {}
    cell_list = []
    for nb in sizes:
        for rep in replicates:
            pair = {}
            for arm in ("candidate", "baseline"):
                c = cell_summary(rows, nb, rep, arm)
                cells[(nb, rep, arm)] = c
                cell_list.append(c)
                pair[arm] = c
            if pair["candidate"]["runs"] == 5 and pair["baseline"]["runs"] == 5:
                pair["ratios_n_over_f"] = {
                    metric: pair["baseline"][metric]["median"] / pair["candidate"][metric]["median"]
                    for metric in METRICS
                }
                pair["column_ratio_n_over_f"] = (
                    pair["baseline"]["factor_base_size"]["median"] /
                    pair["candidate"]["factor_base_size"]["median"]
                )
    size_list = []
    fits = {}
    for metric in METRICS:
        fits[metric] = {}
        for arm in ("candidate", "baseline"):
            s, points = fit_sizes(cells, sizes, replicates, metric, arm)
            loo = [fit_sizes(cells, sizes, replicates, metric, arm, excluded=r)[0] for r in replicates]
            fits[metric][arm] = {
                "slope": s,
                "points_n_geomean_metric_geomean": points,
                "leave_one_seed_out_slopes": loo,
                "leave_one_seed_out_range": [min(loo), max(loo)] if all(x is not None for x in loo) else None,
            }
        a, b = fits[metric]["candidate"]["slope"], fits[metric]["baseline"]["slope"]
        fits[metric]["candidate_minus_baseline_slope"] = a - b if a is not None and b is not None else None
    for nb in sizes:
        item = {"requested_nbits": nb, "replicates": {}}
        for metric in METRICS:
            ratios = []
            for rep in replicates:
                f, n = cells[(nb, rep, "candidate")], cells[(nb, rep, "baseline")]
                ratios.append(n[metric]["median"] / f[metric]["median"])
            fs = [cells[(nb, rep, "candidate")][metric]["median"] for rep in replicates]
            ns = [cells[(nb, rep, "baseline")][metric]["median"] for rep in replicates]
            item[metric] = {
                "per_seed_n_over_f": dict(zip(replicates, ratios)),
                "geomean_fold": geomean(fs),
                "geomean_baseline": geomean(ns),
                "ratio_n_over_f": geomean(ns) / geomean(fs),
                "per_seed_ratio_range": [min(ratios), max(ratios)],
            }
        item["n_geomean"] = geomean([cells[(nb, rep, "candidate")]["n"] for rep in replicates])
        item["column_ratios_n_over_f"] = {
            rep: cells[(nb, rep, "baseline")]["factor_base_size"]["median"] /
                 cells[(nb, rep, "candidate")]["factor_base_size"]["median"]
            for rep in replicates
        }
        size_list.append(item)
    all_verified = all(c["all_verified"] and c["fold_state_ok"] and c["runs"] == 5 for c in cell_list)
    doc = {
        "schema": "genus2-walk-fast-comb-summary/v1",
        "study": "genus2-walk-fast-comb-20261210",
        "raw_runs": len(rows),
        "expected_runs": len(sizes) * len(replicates) * 2 * 5,
        "all_verified": all_verified,
        "cells": cell_list,
        "sizes": size_list,
        "fits": fits,
        "interpretation": "Toy-regime fitted slopes are observations, not an asymptotic proof; equal slopes with ratio > 1 mean constant-factor speedup only.",
        "pcc": "unverified",
    }
    args.out.mkdir(parents=True, exist_ok=True)
    (args.out / "summary.json").write_text(json.dumps(doc, indent=2) + "\n")
    lines = [
        "# Genus-2 fast-place and restart-comb tables", "",
        "All entries are `[pcc:unverified]`. Ratios are BASELINE/CANDIDATE; values above 1 favor the candidate.", "",
        "| requested bits | N geomean | external-wall ratio | engine-total ratio | relation-row ratio | IC group-op ratio | LA mulmod ratio | column ratio |",
        "|---:|---:|---:|---:|---:|---:|---:|---:|",
    ]
    for s in size_list:
        lines.append(
            f"| {s['requested_nbits']} | {s['n_geomean']:.3g} | "
            f"{s['external_wall_seconds']['ratio_n_over_f']:.4f} | "
            f"{s['engine_seconds_total']['ratio_n_over_f']:.4f} | "
            f"{s['relation_rows']['ratio_n_over_f']:.4f} | "
            f"{s['ic_group_ops']['ratio_n_over_f']:.4f} | "
            f"{s['la_mulmods']['ratio_n_over_f']:.4f} | "
            f"{st.median(s['column_ratios_n_over_f'].values()):.4f} |"
        )
    lines += ["", "| metric | candidate slope | baseline slope | difference | candidate leave-one-seed-out range | baseline leave-one-seed-out range |", "|---|---:|---:|---:|---:|---:|"]
    for metric in METRICS:
        f = fits[metric]
        lines.append(
            f"| {metric} | {f['candidate']['slope']:.5f} | {f['baseline']['slope']:.5f} | "
            f"{f['candidate_minus_baseline_slope']:.5f} | {f['candidate']['leave_one_seed_out_range']} | "
            f"{f['baseline']['leave_one_seed_out_range']} |"
        )
    lines += ["", f"Correctness gate: **{all_verified}** ({len(rows)}/{doc['expected_runs']} runs).", ""]
    (args.out / "tables.md").write_text("\n".join(lines))
    print("\n".join(lines))
    print(f"wrote {args.out / 'summary.json'} and {args.out / 'tables.md'}")
    if not all_verified:
        raise SystemExit(2)


if __name__ == "__main__":
    main()
