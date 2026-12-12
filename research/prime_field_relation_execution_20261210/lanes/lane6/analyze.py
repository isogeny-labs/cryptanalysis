#!/usr/bin/env python3
"""Non-arithmetic row analysis and editable visuals for lane 6.

All section arithmetic, signed sums, and ranks are produced by the Rust binary.
This script only tabulates emitted rows, computes frozen Wilson intervals, and
renders the resulting summary.
"""
import argparse
import json
import math
from pathlib import Path

CATEGORIES = ["distinct", "double_and_single", "triple", "mixed_degree_two", "degree_three_closed"]
SPLIT = {"distinct", "double_and_single", "triple"}
ARMS = ["selected", "uniform_full_fiber", "randomized_section"]
COLORS = {"selected": "#d55e00", "uniform_full_fiber": "#0072b2", "randomized_section": "#009e73"}
Z = 1.959963984540054
Q2 = 83076789977792014721265417766910209
REFERENCES = {
    "Rosetta": {
        "distinct": 13846131663677971729459252257287581,
        "double_and_single": 288230445966535308,
        "triple": 1,
        "mixed_degree_two": 41538394988896007360605200283605023,
        "degree_three_closed": 27692263325218035342970519259482296,
    },
    "Archived F4": {
        "distinct": 13846131614406037435124719062291953,
        "double_and_single": 288230445453696346,
        "triple": 1,
        "mixed_degree_two": 41538394988896007232907209483067092,
        "degree_three_closed": 27692263374489969765003043767854817,
    },
}
for reference in REFERENCES.values():
    assert sum(reference.values()) == Q2
    reference["q_squared"] = Q2
    reference["fully_split_numerator"] = sum(reference[name] for name in SPLIT)
    reference["smooth2_numerator"] = reference["fully_split_numerator"] + reference["mixed_degree_two"]
    reference["fully_split_rate"] = reference["fully_split_numerator"] / Q2
    reference["smooth2_rate"] = reference["smooth2_numerator"] / Q2


def wilson(k, n):
    if n == 0:
        return {"rate": None, "lo95": None, "hi95": None}
    p = k / n
    den = 1 + Z * Z / n
    center = (p + Z * Z / (2 * n)) / den
    half = Z * math.sqrt(p * (1 - p) / n + Z * Z / (4 * n * n)) / den
    return {"rate": p, "lo95": max(0.0, center - half), "hi95": min(1.0, center + half)}


def canonical(value):
    if isinstance(value, dict):
        return {
            key: canonical(item)
            for key, item in value.items()
            if key != "timings" and not key.endswith("_ns")
        }
    if isinstance(value, list):
        return [canonical(item) for item in value]
    return value


def sum_costs(rows, field):
    names = rows[0][field].keys() if rows else []
    return {name: sum(row[field][name] for row in rows) for name in names}


def per_attempt(costs, attempts, field):
    return None if attempts == 0 else costs[field] / attempts


def cost_cheaper(selected, uniform):
    fields = selected.keys()
    return all(selected[field] <= uniform[field] for field in fields) and any(
        selected[field] < uniform[field] for field in fields
    )


def arm_analysis(arm):
    attempts = arm["attempts"]
    categories = arm["categories"]
    fully = sum(categories.get(category, 0) for category in SPLIT)
    smooth2 = fully + categories.get("mixed_degree_two", 0)
    out = dict(arm)
    out["fully_split"] = fully
    out["smooth2"] = smooth2
    out["split_interval"] = wilson(fully, attempts)
    out["smooth2_interval"] = wilson(smooth2, attempts)
    out["rank_per_attempt"] = None if attempts == 0 else arm["independent_rank"] / attempts
    out["support_rank_per_attempt"] = None if attempts == 0 else arm["support_incidence_rank"] / attempts
    out["rank_per_split"] = None if arm["split_relations"] == 0 else arm["independent_rank"] / arm["split_relations"]
    out["support_rank_per_split"] = None if arm["split_relations"] == 0 else arm["support_incidence_rank"] / arm["split_relations"]
    out["fresh_target_tautology"] = arm["split_relations"] > 0 and arm["independent_rank"] == arm["split_relations"]
    out["evaluation_per_attempt"] = {
        field: per_attempt(arm["evaluation_costs"], attempts, field)
        for field in arm["evaluation_costs"]
    }
    out["recovery_per_attempt"] = {
        field: per_attempt(arm["witness_recovery_costs"], attempts, field)
        for field in arm["witness_recovery_costs"]
    }
    return out


def fmt_rate(interval):
    if interval["rate"] is None:
        return "NA"
    return f"{interval['rate']:.4f} [{interval['lo95']:.4f},{interval['hi95']:.4f}]"


def analyze(small, s59, replay):
    fixtures = []
    positives = []
    for fixture in s59["fixtures"]:
        frow = {
            "fixture": fixture["fixture"],
            "full_fiber_reference": REFERENCES[fixture["fixture"]],
            "guards_passed": fixture["guards_passed"],
            "setup_costs": fixture["setup_costs"],
            "target_generation_costs": sum_costs(fixture["cases"], "target_generation_costs"),
            "inversion_correctness_costs": fixture["inversion_correctness_costs"],
            "inversion_checks": fixture["inversion_checks"],
            "inversion_failures": fixture["inversion_failures"],
            "split_population": fixture["split_population"],
            "split_closed_under_negation": fixture["split_closed_under_negation"],
            "negation_pairs": fixture["negation_pairs"],
            "cohorts": {},
        }
        for key, arm in fixture["arms"].items():
            split, replicate, name = key.split("/")
            if split != "holdout" or name not in ARMS:
                continue
            cohort = f"{split}/{replicate}"
            frow["cohorts"].setdefault(cohort, {})[name] = arm_analysis(arm)
        for cohort, arms in frow["cohorts"].items():
            if not all(name in arms for name in ARMS):
                continue
            selected = arms["selected"]
            uniform = arms["uniform_full_fiber"]
            frequency = (
                selected["split_interval"]["lo95"] is not None
                and selected["split_interval"]["lo95"]
                > max(frow["full_fiber_reference"]["fully_split_rate"], uniform["split_interval"]["hi95"])
            )
            rank_yield = (
                selected["rank_per_attempt"] is not None
                and selected["rank_per_attempt"] > uniform["rank_per_attempt"]
                and (
                    (
                        selected["rank_per_split"] is not None
                        and uniform["rank_per_split"] is not None
                        and selected["rank_per_split"] > uniform["rank_per_split"]
                    )
                    or (
                        selected["support_rank_per_split"] is not None
                        and uniform["support_rank_per_split"] is not None
                        and selected["support_rank_per_split"] > uniform["support_rank_per_split"]
                    )
                )
            )
            cheaper = cost_cheaper(selected["costs"], uniform["costs"])
            positive = frequency and rank_yield and cheaper
            positives.append(positive)
            frow["cohorts"][cohort]["decision"] = {
                "frequency_exceeds": frequency,
                "independent_rank_advantage": rank_yield,
                "componentwise_cheaper": cheaper,
                "positive": positive,
            }
        fixtures.append(frow)
    replay_exact = canonical(s59) == canonical(replay)
    guards = bool(small["order_seven"]["guards_passed"] and small["order_three_subgroup"]["guards_passed"])
    guards = guards and all(fixture["guards_passed"] for fixture in s59["fixtures"])
    small_out = {}
    for name in ["order_seven", "order_three_subgroup"]:
        row = small[name]
        small_out[name] = {
            "guards_passed": row["guards_passed"],
            "negation_parity_ok": row["negation_parity_ok"],
            "selected": arm_analysis(row["selected_arm"]),
            "uniform": arm_analysis(row["uniform_arm"]),
            "setup_costs": row["setup_costs"],
            "target_generation_costs": row["target_generation_costs"],
            "inversion_correctness_costs": row["inversion_correctness_costs"],
        }
    joint_positive = len(positives) == 4 and all(positives)
    return {
        "schema": "prime-field-relation-lane6-analysis/v1",
        "claim_status": "pcc:unverified",
        "guards_passed": guards,
        "replay_exact_excluding_timings": replay_exact,
        "positive_cohorts": sum(positives),
        "decision": ("positive" if joint_positive else "negative") if guards and replay_exact else "inconclusive",
        "small": small_out,
        "fixtures": fixtures,
        "cost_limit": "RadicalRootCtx and residual_walk::sqrt_mod internal operations are unpriced; all operation totals are outer-operation lower bounds, never complete totals.",
    }


def markdown(summary):
    lines = [
        "# Lane 6 compact analysis",
        "",
        f"Decision: **{summary['decision']}**; guards={summary['guards_passed']}; exact replay excluding timings={summary['replay_exact_excluding_timings']}. `[pcc:unverified]`",
        "",
        "Intervals are two-sided 95% Wilson intervals. Rank is target-bearing exact relation rank; support rank deletes the target column.",
        "",
    ]
    for fixture in summary["fixtures"]:
        reference = fixture["full_fiber_reference"]
        lines += [
            f"## {fixture['fixture']} holdout",
            "",
            f"Exact full-fiber reference: split={reference['fully_split_numerator']}/{Q2} ({reference['fully_split_rate']:.12f}); 2-smooth={reference['smooth2_numerator']}/{Q2} ({reference['smooth2_rate']:.12f}).",
            "",
        ]
        lines += [
            "| cohort | arm | n | distinct | double | triple | mixed | deg3 | split [95%] | 2-smooth [95%] | rank | support rank | rejected |",
            "|---|---|---:|---:|---:|---:|---:|---:|---|---|---:|---:|---:|",
        ]
        for cohort, arms in sorted(fixture["cohorts"].items()):
            for name in ARMS:
                arm = arms[name]
                cat = arm["categories"]
                lines.append(
                    f"| {cohort} | {name} | {arm['attempts']} | {cat.get('distinct',0)} | {cat.get('double_and_single',0)} | {cat.get('triple',0)} | {cat.get('mixed_degree_two',0)} | {cat.get('degree_three_closed',0)} | {fmt_rate(arm['split_interval'])} | {fmt_rate(arm['smooth2_interval'])} | {arm['independent_rank']} | {arm['support_incidence_rank']} | {arm['rejected_divisors']} |"
                )
            decision = arms.get("decision")
            if decision:
                lines += ["", f"Decision components for {cohort}: `{json.dumps(decision, sort_keys=True)}`.", ""]
        lines += [
            "",
            "| cohort | arm | eval mul/attempt | eval square/attempt | eval inv/attempt | Miller double/add per attempt | recovery root calls/attempt | LA outer ops (all fields) |",
            "|---|---|---:|---:|---:|---|---:|---:|",
        ]
        for cohort, arms in sorted(fixture["cohorts"].items()):
            for name in ARMS:
                arm = arms[name]
                ev = arm["evaluation_per_attempt"]
                rec = arm["recovery_per_attempt"]
                la = sum(arm["linear_algebra_costs"].values())
                lines.append(
                    f"| {cohort} | {name} | {ev['field_multiplications']:.2f} | {ev['field_squares']:.2f} | {ev['field_inversions']:.2f} | {ev['miller_doublings']:.2f}/{ev['miller_additions']:.2f} | {rec['root_calls']:.2f} | {la} |"
                )
        lines += [
            "",
            f"Negation closure by cohort: `{json.dumps(fixture['split_closed_under_negation'], sort_keys=True)}`; pairs: `{json.dumps(fixture['negation_pairs'], sort_keys=True)}`.",
            "",
            f"Full-panel setup outer operations: `{json.dumps(fixture['setup_costs'], sort_keys=True)}`; target fixture construction: `{json.dumps(fixture['target_generation_costs'], sort_keys=True)}`; inversion correctness: `{json.dumps(fixture['inversion_correctness_costs'], sort_keys=True)}`.",
            "",
        ]
    lines += ["## Exact small controls", "", "| control | arm | attempts | split | 2-smooth | rank | support rank | parity/guard |", "|---|---|---:|---:|---:|---:|---:|---|"]
    for control, row in summary["small"].items():
        for name in ["selected", "uniform"]:
            arm = row[name]
            lines.append(
                f"| {control} | {name} | {arm['attempts']} | {arm['fully_split']} | {arm['smooth2']} | {arm['independent_rank']} | {arm['support_incidence_rank']} | {row['negation_parity_ok']}/{row['guards_passed']} |"
            )
    lines += ["", summary["cost_limit"], ""]
    return "\n".join(lines)


def esc(text):
    return str(text).replace("&", "&amp;").replace("<", "&lt;").replace(">", "&gt;")


def svg(summary):
    width, height = 1400, 1000
    out = [
        f'<svg xmlns="http://www.w3.org/2000/svg" width="{width}" height="{height}" viewBox="0 0 {width} {height}">',
        '<rect width="1400" height="1000" fill="white"/>',
        '<style>text{font-family:DejaVu Sans,Arial,sans-serif;fill:#17202a}.title{font-size:25px;font-weight:bold}.subtitle{font-size:14px}.label{font-size:11px}.small{font-size:10px}.axis{stroke:#555;stroke-width:1}.grid{stroke:#ddd;stroke-width:1}.ref{stroke:#7b241c;stroke-width:2;stroke-dasharray:7 4}</style>',
        '<text class="title" x="35" y="38">Lane 6: selected generalized-Jacobian section falsifier</text>',
        f'<text class="subtitle" x="35" y="62">Decision: {esc(summary["decision"])}; exact replay={summary["replay_exact_excluding_timings"]}; all results [pcc:unverified]</text>',
    ]

    def panel(x, y, w, h, title):
        out.append(f'<rect x="{x}" y="{y}" width="{w}" height="{h}" fill="#fbfcfc" stroke="#aab"/>')
        out.append(f'<text class="subtitle" x="{x+12}" y="{y+24}">{esc(title)}</text>')

    def bars(panel_spec, rows, value_fn, ymax, ref=None, log=False):
        x, y, w, h = panel_spec
        px, py, pw, ph = x + 55, y + 48, w - 75, h - 105
        for i in range(6):
            val = math.expm1(math.log1p(ymax) * i / 5) if log else ymax * i / 5
            yy = py + ph - ph * i / 5
            out.append(f'<line class="grid" x1="{px}" y1="{yy}" x2="{px+pw}" y2="{yy}"/>')
            label = f"{val:.2f}" if ymax <= 2 else f"{val:.0f}"
            out.append(f'<text class="small" x="{px-45}" y="{yy+3}">{label}</text>')
        out.append(f'<line class="axis" x1="{px}" y1="{py+ph}" x2="{px+pw}" y2="{py+ph}"/>')
        if ref is not None:
            yy = py + ph - ph * ref / ymax
            out.append(f'<line class="ref" x1="{px}" y1="{yy}" x2="{px+pw}" y2="{yy}"/>')
            out.append(f'<text class="small" x="{px+pw-95}" y="{yy-5}">reference {ref:.3f}</text>')
        group_w = pw / max(1, len(rows))
        bar_w = min(22, group_w * 0.65)
        for index, (label, arm_name, arm) in enumerate(rows):
            value = value_fn(arm)
            value = 0 if value is None else value
            scaled = math.log10(1 + value) / math.log10(1 + ymax) if log else value / ymax
            bh = max(0, ph * scaled)
            xx = px + index * group_w + (group_w - bar_w) / 2
            yy = py + ph - bh
            out.append(f'<rect x="{xx:.2f}" y="{yy:.2f}" width="{bar_w:.2f}" height="{bh:.2f}" fill="{COLORS[arm_name]}"><title>{esc(label)} {esc(arm_name)}: {value:.6g}</title></rect>')
            out.append(f'<text class="small" transform="translate({xx+bar_w/2:.2f},{py+ph+13}) rotate(55)">{esc(label)}</text>')

    split_rows = []
    rank_rows = []
    cost_rows = []
    for fixture in summary["fixtures"]:
        short = "Rosetta" if fixture["fixture"] == "Rosetta" else "F4"
        for cohort, arms in sorted(fixture["cohorts"].items()):
            rep = cohort.split("/")[1]
            for name in ARMS:
                label = f"{short} {rep}"
                split_rows.append((label, name, arms[name]))
                rank_rows.append((label, name, arms[name]))
                cost_rows.append((label, name, arms[name]))
    panel(30, 82, 665, 405, "Held-out fully split yield (reference 1/6)")
    bars((30, 82, 665, 405), split_rows, lambda a: a["split_interval"]["rate"], 0.5, 1 / 6)
    panel(705, 82, 665, 405, "Held-out target-bearing relation rank / attempt")
    bars((705, 82, 665, 405), rank_rows, lambda a: a["rank_per_attempt"], 1.0)
    panel(30, 510, 665, 405, "Evaluation field multiplications / attempt (log scale)")
    max_cost = max((a["evaluation_per_attempt"]["field_multiplications"] for _, _, a in cost_rows), default=1)
    bars((30, 510, 665, 405), cost_rows, lambda a: a["evaluation_per_attempt"]["field_multiplications"], max_cost, log=True)
    small_rows = []
    for control, row in summary["small"].items():
        for name in ["selected", "uniform"]:
            small_rows.append((control.replace("order_", "r"), name if name == "selected" else "uniform_full_fiber", row[name]))
    panel(705, 510, 665, 405, "Exact small-control fully split yield")
    bars((705, 510, 665, 405), small_rows, lambda a: a["split_interval"]["rate"], 1.0, 1 / 6)
    out += [
        '<text class="label" x="35" y="944">Orange=selected; blue=uniform fiber; green=independent randomized section. Wilson intervals and all categories are in analysis.md.</text>',
        '<text class="label" x="35" y="965">Root-finder internals are unpriced: operation totals are outer lower bounds. Wall time is diagnostic only; no speedup or PCC claim.</text>',
        '</svg>',
    ]
    return "\n".join(out)


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--small", required=True)
    parser.add_argument("--s59", required=True)
    parser.add_argument("--replay", required=True)
    parser.add_argument("--outdir", required=True)
    args = parser.parse_args()
    small = json.loads(Path(args.small).read_text())
    s59 = json.loads(Path(args.s59).read_text())
    replay = json.loads(Path(args.replay).read_text())
    summary = analyze(small, s59, replay)
    outdir = Path(args.outdir)
    outdir.mkdir(parents=True, exist_ok=True)
    (outdir / "summary.json").write_text(json.dumps(summary, indent=2, sort_keys=True) + "\n")
    (outdir / "analysis.md").write_text(markdown(summary))
    (outdir / "lane6.svg").write_text(svg(summary) + "\n")
    print(json.dumps({"decision": summary["decision"], "guards": summary["guards_passed"], "replay": summary["replay_exact_excluding_timings"]}))


if __name__ == "__main__":
    main()
