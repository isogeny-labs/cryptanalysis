#!/usr/bin/env python3
"""Aggregate lane-4 raw rows; no curve arithmetic or new experiment logic."""
from pathlib import Path
from collections import defaultdict
import json

HERE = Path(__file__).resolve().parent
rows = [json.loads(line) for line in (HERE / "raw.jsonl").read_text().splitlines()]
replay = (HERE / "raw_replay.jsonl").read_bytes()
assert replay == (HERE / "raw.jsonl").read_bytes(), "semantic replay differs"
assert rows[-1] == {"controls_valid": True, "kind": "run_complete"}

exhaustive = {r["arm"]: r for r in rows if r["kind"] == "exhaustive_arm"}
assert len(exhaustive) == 3
assert all(r["truth_mismatches"] == 0 and r["subset_violations"] == 0 for r in exhaustive.values())
rank = [r for r in rows if r["kind"] == "affine_rank_prefix"]
natural = [r for r in rows if r["kind"] == "natural_cell"]
special = next(r for r in rows if r["kind"] == "special_collision_cell")
assert len(natural) == 9
assert all(r["generic_cascade_set_equal"] and r["smallx_subset_violations"] == 0 for r in natural + [special])

cost_identity = []
def check_cost_identity(label, base_size, generic, cascade):
    lhs = cascade["quadratics"] + cascade["degenerate_queries"]
    rhs = base_size * generic["probes"]
    cost_identity.append({"cell": label, "base_size": base_size, "quadratics_plus_degenerate": lhs, "base_times_generic_probes": rhs, "holds": lhs == rhs})

check_cost_identity("exhaustive", 8, exhaustive["generic_full"]["stats"], exhaustive["cascade_full"]["stats"])
rank_first = next(r for r in rank if r["arm"] == "generic_full" and r["prefix"] == 1)
rank_cascade = next(r for r in rank if r["arm"] == "cascade_full" and r["prefix"] == 1)
check_cost_identity("affine_rank", 35, rank_first["stats"], rank_cascade["stats"])
for r in natural + [special]:
    check_cost_identity(f"{r['kind']}:{r['curve_seed']}:B{r['base_size']}", r["base_size"], r["arms"]["generic_full"]["stats"], r["arms"]["cascade_full"]["stats"])
assert all(r["holds"] for r in cost_identity)


def ratio(a, b):
    return None if b == 0 else a / b


def cell_view(r):
    g = r["arms"]["generic_full"]
    c = r["arms"]["cascade_full"]
    s = r["arms"]["cascade_smallx"]
    return {
        "curve_seed": r["curve_seed"],
        "p": r["p"],
        "n": r["n"],
        "base_size": r["base_size"],
        "generic_witnesses": sum(g["witness_counts"]),
        "cascade_witnesses": sum(c["witness_counts"]),
        "smallx_witnesses": sum(s["witness_counts"]),
        "generic_found": sum(g["found"]),
        "cascade_found": sum(c["found"]),
        "smallx_found": sum(s["found"]),
        "generic_probes": g["stats"]["probes"],
        "cascade_quadratics": c["stats"]["quadratics"],
        "smallx_quadratics": s["stats"]["quadratics"],
        "cascade_outer_pairs_admitted": c["stats"]["outer_pairs_admitted"],
        "smallx_outer_pairs_admitted": s["stats"]["outer_pairs_admitted"],
        "cascade_over_generic_work": ratio(c["stats"]["quadratics"], g["stats"]["probes"]),
        "smallx_over_cascade_quadratics": ratio(s["stats"]["quadratics"], c["stats"]["quadratics"]),
        "smallx_witness_recall": ratio(sum(s["witness_counts"]), sum(g["witness_counts"])),
        "generic_accepted": g["analysis"]["accepted"],
        "cascade_accepted": c["analysis"]["accepted"],
        "smallx_accepted": s["analysis"]["accepted"],
        "smallx_rank_valid": s["analysis"]["rank_valid"],
        "smallx_target_unique": s["analysis"]["matrix"]["target_unique"],
    }

cells = [cell_view(r) for r in natural]
aggregates = []
for b in [12, 20, 28]:
    group = [r for r in natural if r["base_size"] == b]
    views = [cell_view(r) for r in group]
    def total(key):
        return sum(v[key] for v in views)
    aggregates.append({
        "base_size": b,
        "cells": len(group),
        "residuals": sum(r["residual_count"] for r in group),
        "generic_probes": total("generic_probes"),
        "cascade_quadratics": total("cascade_quadratics"),
        "smallx_quadratics": total("smallx_quadratics"),
        "cascade_over_generic_work": ratio(total("cascade_quadratics"), total("generic_probes")),
        "smallx_over_cascade_quadratics": ratio(total("smallx_quadratics"), total("cascade_quadratics")),
        "smallx_outer_pairs_admitted": total("smallx_outer_pairs_admitted"),
        "cascade_outer_pairs_admitted": total("cascade_outer_pairs_admitted"),
        "smallx_outer_admission": ratio(total("smallx_outer_pairs_admitted"), total("cascade_outer_pairs_admitted")),
        "generic_witnesses": total("generic_witnesses"),
        "smallx_witnesses": total("smallx_witnesses"),
        "smallx_witness_recall": ratio(total("smallx_witnesses"), total("generic_witnesses")),
        "smallx_found": total("smallx_found"),
        "generic_accepted_cells": sum(v["generic_accepted"] for v in views),
        "cascade_accepted_cells": sum(v["cascade_accepted"] for v in views),
        "smallx_accepted_cells": sum(v["smallx_accepted"] for v in views),
        "smallx_rank_valid_but_not_accepted": sum(v["smallx_rank_valid"] and not v["smallx_accepted"] for v in views),
    })

special_view = {
    "residuals": special["residual_count"],
    "arms": {},
}
for name, arm in special["arms"].items():
    special_view["arms"][name] = {
        "witnesses": sum(arm["witness_counts"]),
        "accepted": arm["analysis"]["accepted"],
        "special_collision": arm["analysis"]["special_collision"],
        "matrix_rank": arm["analysis"]["matrix"]["matrix_rank"],
        "descriptor_rank": arm["analysis"]["descriptor_rank"],
    }

summary = {
    "schema": "lane4.summary.v1",
    "semantic_replay_equal": True,
    "cost_identity": cost_identity,
    "exhaustive": exhaustive,
    "rank_prefixes": rank,
    "natural_cells": cells,
    "natural_aggregates": aggregates,
    "special_collision": special_view,
}
(HERE / "SUMMARY.json").write_text(json.dumps(summary, indent=2, sort_keys=True) + "\n")

lines = [
    "# Lane 4 measured summary",
    "",
    "Semantic replay: byte-identical JSONL (repeatability only). All generic/full-cascade witness sets match; all small-x outputs are subsets.",
    "",
    f"Exact full-cascade loop identity holds in all {len(cost_identity)} checked cells: S3 quadratics + degenerate queries = B * generic probes.",
    "",
    "## Exhaustive signed F_101/B8 control (108 residuals)",
    "",
    "| arm | witnesses | probes | S3 quadratics | outer triples | admitted outer pairs | group ops | truth mismatches | unknown filtered |",
    "|---|---:|---:|---:|---:|---:|---:|---:|---:|",
]
for name in ["generic_full", "cascade_full", "cascade_smallx"]:
    r = exhaustive[name]
    s = r["stats"]
    lines.append(f"| {name} | {s['verified_witnesses']} | {s['probes']} | {s['quadratics']} | {s['outer_triples']} | {s['outer_pairs_admitted']} | {s['group_ops']} | {r['truth_mismatches']} | {r['unknown_filtered']} |")
lines += [
    "",
    "Small-x returned at least one witness on every one of the 108 residuals (unknown_filtered=0), but retained 1234/1770 witnesses. This is a toy coverage observation, not an exact-miss certificate.",
    "",
    "## Affine-rank control (all-positive F_101/B35)",
    "",
    "| arm | prefix | witness rows | descriptor rank | matrix rank | target unique | accepted |",
    "|---|---:|---:|---:|---:|---|---|",
]
for r in rank:
    a = r["analysis"]
    lines.append(f"| {r['arm']} | {r['prefix']} | {a['witness_rows']} | {a['descriptor_rank']} | {a['matrix']['matrix_rank']} | {a['matrix']['target_unique']} | {a['accepted']} |")
lines += [
    "",
    "## Natural residual aggregates (three 12-bit curves, eight residuals per cell)",
    "",
    "| B | generic probes | cascade S3 | cascade/generic | small-x S3 | small-x/cascade S3 | small-x admission | small-x/generic witnesses | small-x found /24 | generic accepted cells | small-x accepted cells |",
    "|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|",
]
for a in aggregates:
    def fmt(x):
        return "null" if x is None else f"{x:.6f}"
    lines.append(
        f"| {a['base_size']} | {a['generic_probes']} | {a['cascade_quadratics']} | {fmt(a['cascade_over_generic_work'])} | "
        f"{a['smallx_quadratics']} | {fmt(a['smallx_over_cascade_quadratics'])} | {fmt(a['smallx_outer_admission'])} | "
        f"{fmt(a['smallx_witness_recall'])} | {a['smallx_found']} | {a['generic_accepted_cells']}/3 | {a['smallx_accepted_cells']}/3 |"
    )
lines += [
    "",
    "The B28 small-x arm has one cell with descriptor rank 3 but matrix rank 5 and no unique target. Thus descriptor rank alone is not the scalar gate.",
    "",
    "## Unselected special-collision panel (F_101/B12, 24 residuals)",
    "",
    "| arm | witnesses | descriptor rank | matrix rank | collision batches | residual | (alpha_i,beta_i) | (alpha_j,beta_j) | recovered | u64 verified | BigUint verified | accepted |",
    "|---|---:|---:|---:|---|---|---|---|---:|---|---|---|",
]
for name in ["generic_full", "cascade_full", "cascade_smallx"]:
    a = special_view["arms"][name]
    c = a["special_collision"]
    lines.append(f"| {name} | {a['witnesses']} | {a['descriptor_rank']} | {a['matrix_rank']} | {c['batch_i']},{c['batch_j']} | {c['residual']} | ({c['alpha_i']},{c['beta_i']}) | ({c['alpha_j']},{c['beta_j']}) | {c['recovered']} | {c['verified_u64']} | {c['verified_biguint']} | {a['accepted']} |")
lines += [
    "",
    "Direct check: (73-100)/(53-61) = 27/8 = 17 (mod 109), and both representations give residual log 20. The collision was found in the unselected stream, with witnesses in both batches.",
    "",
]
(HERE / "SUMMARY.md").write_text("\n".join(lines))
print(json.dumps({"natural_aggregates": aggregates, "special_collision": special_view}, indent=2))
