#!/usr/bin/env python3
"""Render the source-linked Markdown, SVG, and combined PDF replay report."""
from __future__ import annotations

import json
import math
from pathlib import Path
import statistics
from xml.sax.saxutils import escape

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]
COLORS = {"0lp": "#536878", "1lp": "#2a9d8f", "2lp": "#e76f51",
          "embed2lp": "#9b5de5", "rho": "#1565c0"}


def fmt(x, digits=4) -> str:
    if x is None:
        return "—"
    if isinstance(x, int):
        return str(x)
    return f"{x:.{digits}f}"


def fit_cell(f: dict) -> str:
    if f.get("slope") is None:
        return f"insufficient (n={f.get('curve_points', 0)})"
    ci = f.get("ci95")
    interval = f" [{ci[0]:.4f},{ci[1]:.4f}]" if ci else ""
    r2 = f.get("r2")
    r2_text = f"{r2:.4f}" if isinstance(r2, (int, float)) else "—"
    return f"{f['slope']:.4f}{interval}; R²={r2_text}; n={f['curve_points']}"


def geo(values: list[float]) -> float | None:
    return math.exp(statistics.mean(math.log(x) for x in values)) if values else None


def make_svg(analysis: dict, rows: list[dict], outcome: str) -> None:
    fresh = [r for r in rows if r["replicate"] == "fresh-r0" and r.get("status") == "completed" and r.get("evaluator_match")]
    panels = [("cold_total_fp_muls", "Cold charged field multiplications (counter gaps noted)", False),
              ("online_ms", "Online single-target wall (L0 exploratory)", True)]
    width, height = 1200, 760
    parts = [f'<svg xmlns="http://www.w3.org/2000/svg" width="{width}" height="{height}" viewBox="0 0 {width} {height}">',
             '<rect width="100%" height="100%" fill="#ffffff"/>',
             '<style>text{font-family:DejaVu Sans,Arial,sans-serif;fill:#17202a}.axis{stroke:#52616b;stroke-width:1}.grid{stroke:#d9e2e8;stroke-width:1}.series{fill:none;stroke-width:2}.pt{stroke:#fff;stroke-width:.7}</style>',
             '<text x="600" y="32" text-anchor="middle" font-size="22" font-weight="bold">Track 26 two-LP independent replay</text>',
             f'<text x="600" y="56" text-anchor="middle" font-size="14">{escape(outcome)} — [pcc:unverified]</text>']
    for panel_index, (metric, title, include_rho) in enumerate(panels):
        ox = 85 + panel_index * 575
        oy = 120
        pw, ph = 475, 500
        arms = ["0lp", "1lp", "2lp", "embed2lp"] + (["rho"] if include_rho else [])
        by = {}
        for arm in arms:
            for r in fresh:
                if r["arm"] != arm:
                    continue
                value = r.get(metric)
                if isinstance(value, (int, float)) and value > 0:
                    by.setdefault(arm, {}).setdefault(r["curve"], []).append((r["bits"], value))
        means = {arm: {c: (statistics.mean(v[0] for v in vals), statistics.mean(v[1] for v in vals))
                       for c, vals in cells.items()} for arm, cells in by.items()}
        all_points = [p for cells in means.values() for p in cells.values()]
        if not all_points:
            continue
        xmin, xmax = 15, 43
        ymin = math.floor(min(math.log2(p[1]) for p in all_points)) - 1
        ymax = math.ceil(max(math.log2(p[1]) for p in all_points)) + 1
        def sx(x): return ox + (x - xmin) / (xmax - xmin) * pw
        def sy(y): return oy + ph - (y - ymin) / (ymax - ymin) * ph
        parts.append(f'<text x="{ox + pw/2}" y="90" text-anchor="middle" font-size="16" font-weight="bold">{escape(title)}</text>')
        for y in range(int(ymin), int(ymax) + 1, max(1, int((ymax - ymin) / 8))):
            parts.append(f'<line class="grid" x1="{sx(xmin):.1f}" y1="{sy(y):.1f}" x2="{sx(xmax):.1f}" y2="{sy(y):.1f}"/>')
            parts.append(f'<text x="{ox-10}" y="{sy(y)+4:.1f}" text-anchor="end" font-size="11">{y}</text>')
        for x in range(16, 43, 4):
            parts.append(f'<line class="grid" x1="{sx(x):.1f}" y1="{oy}" x2="{sx(x):.1f}" y2="{oy+ph}"/>')
            parts.append(f'<text x="{sx(x):.1f}" y="{oy+ph+20}" text-anchor="middle" font-size="11">{x}</text>')
        parts.append(f'<line class="axis" x1="{ox}" y1="{oy+ph}" x2="{ox+pw}" y2="{oy+ph}"/>')
        parts.append(f'<line class="axis" x1="{ox}" y1="{oy}" x2="{ox}" y2="{oy+ph}"/>')
        parts.append(f'<text x="{ox+pw/2}" y="{oy+ph+48}" text-anchor="middle" font-size="13">prime-field bits</text>')
        parts.append(f'<text x="{ox-55}" y="{oy+ph/2}" text-anchor="middle" font-size="13" transform="rotate(-90 {ox-55},{oy+ph/2})">log2({escape(metric)})</text>')
        for arm in arms:
            points = sorted(means.get(arm, {}).values())
            if not points:
                continue
            color = COLORS[arm]
            coords = " ".join(f"{sx(x):.1f},{sy(math.log2(y)):.1f}" for x, y in points)
            parts.append(f'<polyline class="series" stroke="{color}" points="{coords}"/>')
            for x, y in points:
                parts.append(f'<circle class="pt" cx="{sx(x):.1f}" cy="{sy(math.log2(y)):.1f}" r="4" fill="{color}"/>')
        for i, arm in enumerate(arms):
            x = ox + (i % 3) * 155
            y = 675 + (i // 3) * 24
            parts.append(f'<line x1="{x}" y1="{y-4}" x2="{x+25}" y2="{y-4}" stroke="{COLORS[arm]}" stroke-width="3"/>')
            parts.append(f'<text x="{x+32}" y="{y}" font-size="12">{arm}</text>')
    parts.append('<text x="600" y="742" text-anchor="middle" font-size="12">Five fresh public targets per curve; curve means shown. No universal 3/4 floor or cube-root claim.</text>')
    parts.append('</svg>')
    (HERE / "REPORT.svg").write_text("\n".join(parts) + "\n")


def make_pdf() -> None:
    from reportlab.lib import colors
    from reportlab.lib.enums import TA_CENTER
    from reportlab.lib.pagesizes import A4, landscape
    from reportlab.lib.styles import getSampleStyleSheet, ParagraphStyle
    from reportlab.lib.units import mm
    from reportlab.platypus import SimpleDocTemplate, Paragraph, Spacer, Preformatted, PageBreak
    from svglib.svglib import svg2rlg

    styles = getSampleStyleSheet()
    styles.add(ParagraphStyle(name="SmallCode", fontName="Courier", fontSize=6.5, leading=8))
    styles.add(ParagraphStyle(name="Centered", parent=styles["Normal"], alignment=TA_CENTER))
    doc = SimpleDocTemplate(str(HERE / "REPORT.pdf"), pagesize=landscape(A4),
                            rightMargin=16 * mm, leftMargin=16 * mm,
                            topMargin=14 * mm, bottomMargin=14 * mm,
                            title="Track 26 two-LP independent replay [pcc:unverified]")
    story = []
    in_code = False
    code = []
    for raw in (HERE / "REPORT.md").read_text().splitlines():
        line = raw.rstrip()
        if line.startswith("```"):
            if in_code:
                story.append(Preformatted("\n".join(code), styles["SmallCode"]))
                code = []
                in_code = False
            else:
                in_code = True
            continue
        if in_code:
            code.append(line)
            continue
        if not line:
            story.append(Spacer(1, 3 * mm))
        elif line.startswith("|"):
            story.append(Preformatted(line, styles["SmallCode"]))
        elif line.startswith("### "):
            story.append(Paragraph(escape(line[4:]), styles["Heading3"]))
        elif line.startswith("## "):
            story.append(Paragraph(escape(line[3:]), styles["Heading2"]))
        elif line.startswith("# "):
            story.append(Paragraph(escape(line[2:]), styles["Title"]))
        elif line.startswith("- "):
            story.append(Paragraph("• " + escape(line[2:]), styles["BodyText"]))
        else:
            story.append(Paragraph(escape(line), styles["BodyText"]))
    story.append(PageBreak())
    story.append(Paragraph("Replay scaling visual — [pcc:unverified]", styles["Heading1"]))
    drawing = svg2rlg(str(HERE / "REPORT.svg"))
    max_w, max_h = 250 * mm, 115 * mm
    scale = min(max_w / drawing.width, max_h / drawing.height)
    drawing.width *= scale
    drawing.height *= scale
    drawing.scale(scale, scale)
    story.append(drawing)
    doc.build(story)


def main() -> None:
    analysis = json.loads((HERE / "analysis.json").read_text())
    rows = json.loads(Path("/tmp/opencode/track26-two-lp-replay-evaluator/analyzed_rows.json").read_text())
    fresh = [r for r in rows if r["replicate"] == "fresh-r0"]
    counts = analysis["counts"]
    complete = (counts["failed_cells"] == 0 and counts["evaluator_mismatches"] == 0
                and counts["historical_rows"] == counts["historical_expected"]
                and counts["aa_rows"] == counts["aa_expected"]
                and counts["replay_rows"] == counts["replay_expected"]
                and analysis["aa"]["all_scalars_equal"] and analysis["replay"]["all_scalars_equal"]
                and all(counts["actual_completed_by_arm"][a] == counts["expected_completed_by_arm"][a]
                        for a in counts["expected_completed_by_arm"]))
    slopes_ok = all(v["in_preregistered_interval"] for v in analysis["slope_checks"].values())
    outcome = "CONFIRMED (broad replay criteria)" if complete and slopes_ok and analysis["historical_comparison"]["row_coverage_equal"] else "INCONCLUSIVE / REGRESSION — see failures and fits"
    lines = [
        "# Track 26 two-large-prime S3 gain-graph independent replay",
        "",
        f"**Outcome: {outcome}.** All numerical results are `[pcc:unverified]`. Wall-time ratios are L0 exploratory on a shared host, not admitted speedups. No universal `3/4` floor or cube-root ECDLP claim is made.",
        "",
        "## Question and frozen design",
        "",
        "Replay the unchanged Track 26 engine, then compare existing 0-LP, 1-LP, two-stage 2-LP, target-embedded 2-LP, and strong same-target rho on 26 public synthetic curves and five fresh public points per curve. The original algorithmic translation unit is included unchanged; the harness adds coordinate input, accounting, and receipts only. No `B,L1,L` tuning was performed.",
        "",
        f"Base commit: `4243f4d4080ea2eba3ee2d27eeb45791501ba3df`. Public panel: 130 targets, SHA-256 `{analysis['panel']['public_targets_sha256']}`. Protocol, predictions, seed manifest, candidate IDs, workload IDs, and hardware are linked from this directory.",
        "",
        "Benchrec record: `benchmarks/records/20261212T0225Z-track26-two-lp-replay.json`; 556 raw files are indexed there and in `RAW_MANIFEST.json`. The record closed as measured and the benchrec gate passed, but this metadata does not verify mathematical claims.",
        "",
        "## Coverage and correctness",
        "",
        "| Arm | Expected completed targets | Actual completed targets |",
        "|---|---:|---:|",
    ]
    for arm in ["0lp", "1lp", "2lp", "embed2lp", "rho"]:
        lines.append(f"| {arm} | {counts['expected_completed_by_arm'][arm]} | {counts['actual_completed_by_arm'][arm]} |")
    lines += [
        "",
        f"Historical unchanged replay: {analysis['historical_comparison']['replay_rows']} rows versus {analysis['historical_comparison']['reference_rows']} historical rows; applicability coverage equal = `{analysis['historical_comparison']['row_coverage_equal']}`. Its embedded assertions checked {analysis['historical_comparison']['embedded_verified_targets']} targets, but the unchanged JSONL omits coordinates/scalars and therefore is not independent coordinate-only evidence.",
        "",
        f"Fresh/A/A/replay evaluator scalar mismatches: **{counts['evaluator_mismatches']}**. Failed or invalid cells: **{counts['failed_cells']}**. Every fresh completed row also carries the C coordinate-only `[x]G=Q` check; the evaluator compared the recovered scalar to its custodial fixture after execution.",
        "",
        "## Fitted cold-multiplication slopes",
        "",
        "OLS is `log2(cost) = intercept + slope log2(n)`, with one mean per curve. Intervals are normal-approximation 95% intervals, not proof of asymptotics. Fresh charged totals add post-LA and scalar-replay counts; locus and DSU-internal modular operations remain incompletely counted, so these are not complete operation-count upper bounds.",
        "",
        "| Arm | Historical reference, bits≥20 | Unchanged replay, bits≥20 | Fresh panel, bits≥20 |",
        "|---|---|---|---|",
    ]
    for arm in ["0lp", "1lp", "2lp", "embed2lp"]:
        lines.append(f"| {arm} | {fit_cell(analysis['fits']['historical_reference'][arm]['cold_fmul_20plus'])} | {fit_cell(analysis['fits']['historical_replay'][arm]['cold_fmul_20plus'])} | {fit_cell(analysis['fits']['fresh'][arm]['cold_fmul_20plus'])} |")
    lines += ["", "### Fresh wall and rho slopes (separate units)", "",
              "| Arm | Cold wall slope, bits≥20 | Online wall slope, bits≥20 | Rho group-op slope, bits≥20 |",
              "|---|---|---|---|"]
    for arm in ["0lp", "1lp", "2lp", "embed2lp", "rho"]:
        f = analysis["fits"]["fresh"][arm]
        lines.append(f"| {arm} | {fit_cell(f['cold_wall_20plus']) if arm != 'rho' else '—'} | {fit_cell(f['online_wall_20plus'])} | {fit_cell(f['group_ops_20plus']) if arm == 'rho' else '—'} |")
    lines += ["", "## Same-target online comparison", "",
              "For each IC target the ratio is `rho_online_ms / IC_online_ms`; values above 1 would mean lower IC wall time, and values below 1 mean lower rho wall time. These are unqualified L0 observations, not a speedup claim. `[pcc:unverified]`", "",
              "| IC arm | Paired targets | Geometric mean rho/IC | Minimum | Maximum |",
              "|---|---:|---:|---:|---:|"]
    for arm in ["0lp", "1lp", "2lp", "embed2lp"]:
        vals = [r["rho_over_ic"] for r in analysis["online_ratios"] if r["arm"] == arm]
        lines.append(f"| {arm} | {len(vals)} | {fmt(geo(vals))} | {fmt(min(vals) if vals else None)} | {fmt(max(vals) if vals else None)} |")
    lines += ["", "### Supplementary cold IC versus same-target rho", "",
              "`IC_cold_ms / rho_cold_ms` is the fully charged one-target cold distance; values above 1 favor rho. This prevents reusable two-stage setup from disappearing behind the online metric.", "",
              "| IC arm | Paired targets | Geometric mean IC cold/rho | Minimum | Maximum |",
              "|---|---:|---:|---:|---:|"]
    for arm in ["0lp", "1lp", "2lp", "embed2lp"]:
        vals = [r["ic_cold_over_rho"] for r in analysis["online_ratios"] if r["arm"] == arm]
        lines.append(f"| {arm} | {len(vals)} | {fmt(geo(vals))} | {fmt(min(vals) if vals else None)} | {fmt(max(vals) if vals else None)} |")
    two_cold = geo([r["ic_cold_over_rho"] for r in analysis["online_ratios"] if r["arm"] == "2lp"])
    lines += ["", f"The two-stage online advantage on some cells coexists with a geometric-mean fully charged cold cost {fmt(two_cold)}× rho; this is not a sub-rho cold result.", "", "## Supplementary cold IC-vs-IC comparison", "",
              "Ratios below 1 favor the numerator arm. Setup is charged once per single-target cold row, never divided across the five-target panel.", "",
              "| Comparison | Curve points | Geometric mean | Minimum | Maximum |", "|---|---:|---:|---:|---:|"]
    for name, value in analysis["cold_comparisons"].items():
        lines.append(f"| {name} | {value['curve_points']} | {fmt(value['geometric_mean'])} | {fmt(value['min'])} | {fmt(value['max'])} |")
    lines += ["", f"The improvement is not uniform: 2-LP/1-LP reaches {fmt(analysis['cold_comparisons']['2lp_over_1lp']['max'])} and embedded/two-stage 2-LP reaches {fmt(analysis['cold_comparisons']['embed2lp_over_2lp']['max'])}, so some paired curves regress. `[pcc:unverified]`", "", "## Fully charged phase accounting", "",
              "Each row is the mean at that arm's largest applicable rung. `relation` includes every S3 evaluation, failed probe, graph construction/compression, and compressed matrix construction. `post-LA` includes log verification/back-substitution/scan preparation. Online includes scalar replay. Peak RSS is the maximum observed among the five target rows.", "",
              "| Arm | Curve | Locus ms | Relation ms | LA ms | Post-LA ms | Descent ms | Replay ms | Online ms | Cold ms | Peak RSS KiB | Workers (relation/online) |",
              "|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|"]
    for arm in ["0lp", "1lp", "2lp", "embed2lp"]:
        cells = [r for r in fresh if r.get("arm") == arm and r.get("status") == "completed"]
        if not cells:
            continue
        maxbits = max(r["bits"] for r in cells)
        cells = [r for r in cells if r["bits"] == maxbits]
        def mean(key): return statistics.mean(float(r.get(key, 0)) for r in cells)
        curve_names = sorted({r["curve"] for r in cells})
        curve_label = curve_names[0] if len(curve_names) == 1 else f"{maxbits}-bit mean ({len(curve_names)} curves)"
        lines.append(f"| {arm} | {curve_label} | {mean('locus_ms'):.3f} | {mean('relation_ms'):.3f} | {mean('la_ms'):.3f} | {mean('post_la_ms'):.3f} | {mean('descent_ms'):.3f} | {mean('replay_ms'):.3f} | {mean('online_ms'):.3f} | {mean('cold_total_ms'):.3f} | {max(r['peak_rss_kib'] for r in cells)} | {cells[0]['workers_relation']}/{cells[0]['workers_online']} |")
    rho_cells = [r for r in fresh if r.get("arm") == "rho" and r.get("status") == "completed"]
    if rho_cells:
        maxbits = max(r["bits"] for r in rho_cells)
        cells = [r for r in rho_cells if r["bits"] == maxbits]
        curve_names = sorted({r["curve"] for r in cells})
        curve_label = curve_names[0] if len(curve_names) == 1 else f"{maxbits}-bit mean ({len(curve_names)} curves)"
        lines.append(f"| rho | {curve_label} | 0 | {statistics.mean(r['solve_ms'] for r in cells):.3f} (rho solve) | — | — | — | {statistics.mean(r['replay_ms'] for r in cells):.3f} | {statistics.mean(r['online_ms'] for r in cells):.3f} | {statistics.mean(r['cold_total_ms'] for r in cells):.3f} | {max(r['peak_rss_kib'] for r in cells)} | {cells[0]['rho_threads']}/{cells[0]['workers_online']} |")
    lines += ["", "## Failures, A/A, and replay", ""]
    if analysis["failures"]:
        for f in analysis["failures"]:
            lines.append(f"- `{f['stage']}:{f['cell']}` returncode={f['returncode']}, timeout={f['timed_out']}, receipt `{f['receipt']}`.")
    else:
        lines.append("- No failed, timed-out, OOM, invalid, or evaluator-mismatched cell was recorded. Original applicability skips are not failures and remain visible in raw rows.")
    lines += ["",
              f"A/A rows: {len(analysis['aa']['rows'])}; scalar equality `{analysis['aa']['all_scalars_equal']}`, coordinate equality `{analysis['aa']['all_coordinates_equal']}`. Replay rows: {len(analysis['replay']['rows'])}; scalar equality `{analysis['replay']['all_scalars_equal']}`, coordinate equality `{analysis['replay']['all_coordinates_equal']}`. Repeated seeds are repeatability checks, not independent samples.",
              "",
              "## Interpretation and limits",
              "",
              "- The fits concern this finite toy panel and the original implementation/model. A model-specific `3/4` statement is not a universal lower bound on prime-field PDP, and no cube-root behavior is claimed.",
              "- IC field multiplications and rho group operations are different units and are never mixed. Wall ratios are exploratory because CPUs were affined but not reserved, frequency was not fixed, and co-runners were uncontrolled.",
              "- Locus/base construction and all requested phases are charged in wall time. Existing counters omit some locus and DSU-internal modular operations; the report does not convert the partial multiplication total into a complete operation bound.",
              "- Target-embedded online cost includes its target-dependent relation graph, compressed matrix, LA, verification, and scalar replay. Two-stage online cost includes descent and replay only after reusable logs exist; supplementary cold cost includes all setup.",
              "- No canonical graph source was modified. The historical Track 26 tables/graph claims were checked as producer evidence; this new finite replay adds only this directory's REPORT.svg/PDF and does not rewrite historical figures.",
              "- No result is promoted by a benchrec record or by this producer-side replay. All remain `[pcc:unverified]`.",
              "",
              "## Exact next action",
              ""]
    if complete and slopes_ok and analysis["historical_comparison"]["row_coverage_equal"]:
        lines.append("Open a new, separately frozen paired protocol for `B,L1,L` tuning; do not treat this replay itself as tuning or as evidence of sub-rho performance.")
    else:
        lines.append("Diagnose the failed coverage/correctness/accounting/slope cells from the retained receipts and do not tune the unreplicated schedule. Rerun only under a new replay record after the specific defect is resolved.")
    lines += ["", "## Sources checked", "",
              "- Local primary source/data: `research/prime_ecdlp_cuberoot_ic_20261209/` and `research_notes/prime_field_relation_execution_20261210/baseline_inventory.md` §4 item 2.",
              "- Research KB catalog revision `d47bbc4827ae4884b5df841f6110b2f2` (last refresh 2026-11-20, predating Track 26): `source:e3470db840e3ebe4e73b1c96564f3dc5` (`crypto-autoresearcher:ledger/proposals/IDEA-20261011-6bdbe2.yaml`, evidence_level none) and `source:4599364b40231216372d4d14a5c619bb` (`crypto:docs/ic/IC_TECHNIQUE_INTEGRATION_20261012.md`). These informed controls but do not verify Track 26. Searches included the negative form `no matched same target rho two LP S3`; a catalog miss is not evidence of absence.",
              "- Strong rho implementation: `src/rho.c`, `include/cryptanalysis/ca_rho.h`; exact executable/library hashes are in `FREEZE.json` and cell receipts.",
              "", "## Reproduction", "",
              "```sh",
              "python3 derive_seeds.py",
              "python3 generate_panel.py",
              "python3 make_manifests.py",
              "# Build commands and per-cell commands are pinned in raw/*/receipt.json and FREEZE.json.",
              "python3 run_panel.py --stage historical-r0",
              "python3 run_panel.py --stage fresh-r0",
              "python3 run_panel.py --stage replay-r1",
              "python3 analyze.py",
              "python3 report.py",
              "```",
              ""]
    (HERE / "REPORT.md").write_text("\n".join(lines))
    make_svg(analysis, rows, outcome)
    make_pdf()
    print(json.dumps({"outcome": outcome, "report": str(HERE / "REPORT.md"),
                      "svg": str(HERE / "REPORT.svg"), "pdf": str(HERE / "REPORT.pdf")}))


if __name__ == "__main__":
    main()
