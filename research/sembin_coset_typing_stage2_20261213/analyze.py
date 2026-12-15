#!/usr/bin/env python3
"""Row-analysis glue for the coset-typing Stage-2 measurements (PR #2763).

Reads the measurement JSON (CellSummary records) and prints the report table:
per cell x seed x arm — domain, image, both cap readings and ratios,
image/domain near-injectivity, verified relations (random targets: train =
first half, held-out = second half; planted), independent rank, and the
charged phase costs.  This file is non-arithmetic glue around already-produced
rows (AGENTS.md Rust-first exception 3).

Usage: python3 analyze.py [measurements-b-primary.json]
"""
import json
import sys
from collections import defaultdict

PATH = sys.argv[1] if len(sys.argv) > 1 else "measurements-b-primary.json"


def fmt(x, w=12, prec=3):
    if x is None:
        return "-".rjust(w)
    return f"{x:,.{prec}f}".rjust(w) if isinstance(x, float) else f"{x:,}".rjust(w)


def main():
    summaries = json.load(open(PATH))
    for s in summaries:
        n, k, m = s["cell"]
        print(f"\n=== cell (n={n}, k={k}, m={m}) ===")
        print(f"cap identity holds: {s['cap_identity_holds']}")
        print(f"cap_2^mk = {s['cap_pow2_mk']:,}   cap_multiset = {s['cap_multiset']:,}")
        print(f"degenerate control: {'pass' if s['degenerate_control_pass'] else 'FAIL'}"
              f"   planted control: {'pass' if s['planted_control_pass'] else 'FAIL'}")
        print(f"C1 median typed img/cap1 = {s['c1_median_image_over_cap_pow2_typed']:.4f}"
              f"   img/cap2 = {s['c1_median_image_over_cap_multiset_typed']:.4f}"
              f"   passes(>=0.9 either): {s['c1_passes']}")
        print()
        print(f"{'seed':>10} {'arm':>22} {'fam':>6} {'domain':>13} {'image':>13}"
              f" {'img/dom':>8} {'img/cap1':>9} {'img/cap2':>9} {'rel_train':>10}"
              f" {'rel_hold':>9} {'rel_plant':>10} {'rank':>5} {'search_s':>9} {'adds':>13}")
        by_arm = defaultdict(list)
        for r in s["instances"]:
            by_arm[r["arm"]].append(r)
        for arm in ("untyped", "additive_coset_typed", "degenerate_typed", "randomized_typed_null"):
            for r in by_arm.get(arm, []):
                rel = r["relations_random_targets"]
                train = sum(rel[: len(rel) // 2])
                hold = sum(rel[len(rel) // 2:])
                plant = r["relations_planted_target"] or 0
                print(f"{r['seed']:>10} {arm:>22} "
                      f"{fmt(sum(r['base_points_per_family']), 6, 0)} "
                      f"{fmt(r['domain_size'], 13, 0)} {fmt(r['image_size'], 13, 0)} "
                      f"{fmt(r['image_size'] / max(r['domain_size'], 1), 8, 4)} "
                      f"{fmt(r['image_over_cap_pow2'], 9, 4)} {fmt(r['image_over_cap_multiset'], 9, 4)} "
                      f"{fmt(train, 10, 0)} {fmt(hold, 9, 0)} {fmt(plant, 10, 0)} "
                      f"{fmt(r['independent_relation_rank'], 5, 0)} "
                      f"{fmt(r['search']['wall_ms'] / 1000, 9, 1)} {fmt(r['search']['group_adds'], 13, 0)}")
        # per-arm aggregate for the report
        print()
        for arm in ("untyped", "additive_coset_typed", "degenerate_typed", "randomized_typed_null"):
            rs = by_arm.get(arm, [])
            if not rs:
                continue
            dom = sum(r["domain_size"] for r in rs)
            img = sum(r["image_size"] for r in rs)
            rel = sum(sum(r["relations_random_targets"]) + (r["relations_planted_target"] or 0) for r in rs)
            print(f"{arm}: total domain {dom:,}, image {img:,}, img/dom {img / max(dom, 1):.4f}, "
                  f"total verified relations {rel:,}")


if __name__ == "__main__":
    main()
