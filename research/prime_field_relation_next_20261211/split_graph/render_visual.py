#!/usr/bin/env python3
"""Render the frozen result summary as an editable SVG; presentation glue only."""
from __future__ import annotations

import html
import json
from pathlib import Path


def main() -> None:
    lane = Path(__file__).resolve().parent
    data = json.loads((lane / "results-r1-summary.json").read_text())
    rows = []
    for cell in data["cells"]:
        for comparison in cell["comparisons"]:
            rows.append((cell["cell"], comparison))
    height = 260 + 42 * len(rows)
    out = [
        f'<svg xmlns="http://www.w3.org/2000/svg" width="1200" height="{height}" viewBox="0 0 1200 {height}">',
        '<title>Degree-preserving four-branch sharing versus same-base dense</title>',
        '<desc>Editable exact operation-count chart. The common g1,g2 basis is computed once, each original sign branch is completed without sign products, and duplicate full-root secant work is cached.</desc>',
        f'<rect width="1200" height="{height}" fill="#ffffff"/>',
        '<style>text{font-family:Arial,sans-serif;fill:#17232d}.small{font-size:12px}.label{font-size:13px}.value{font-size:12px;font-weight:bold}.axis{stroke:#526575;stroke-width:1}.grid{stroke:#d8e0e6;stroke-width:1}</style>',
        '<text x="40" y="38" font-size="23" font-weight="bold">Degree-preserving four-branch sharing vs same-base dense</text>',
        '<text x="40" y="64" font-size="14">Charged field operations: setup + common basis + four completions + misses + witnesses + rank + recovery</text>',
        '<text x="40" y="91" font-size="13">g1,g2 → common DRL normal forms once → (++),(+-),(-+),(--) completions → exact roots → full-root secant cache</text>',
        '<text x="40" y="113" font-size="13" fill="#8b2e2e">No h^2-L^2 or other sign-equation product; two summands only; higher arity not attempted.</text>',
    ]
    verdict = data["summary"]["overall_verdict"]
    color = "#2b8a5e" if verdict == "degree_preserving_below_dense_all_prospective" else "#8b2e2e"
    out.append(f'<text x="40" y="139" font-size="14" font-weight="bold" fill="{color}">Outcome: {html.escape(verdict)}</text>')
    x0 = 390
    scale = 460
    for tick in (0.5, 0.75, 1.0, 1.25, 1.5):
        x = x0 + (tick - 0.5) * scale
        out.append(f'<line x1="{x:.1f}" y1="155" x2="{x:.1f}" y2="{height-105}" class="{"axis" if tick == 1.0 else "grid"}" stroke-dasharray="{"none" if tick == 1.0 else "4 4"}"/>')
        out.append(f'<text x="{x:.1f}" y="151" text-anchor="middle" class="small">{tick:.2f}×</text>')
    y = 190
    for cell, comparison in rows:
        ratio = comparison["degree_preserving_over_dense_charged_field_ops"]
        width = max(0.0, (ratio - 0.5) * scale)
        fill = "#2b8a5e" if ratio < 1 else "#b44a4a"
        geometry = comparison["geometry"]
        out.extend([
            f'<text x="40" y="{y+3}" class="label">{html.escape(cell)} / {html.escape(geometry)}</text>',
            f'<rect x="{x0}" y="{y-10}" width="{width:.2f}" height="18" rx="2" fill="{fill}" opacity="0.88"/>',
            f'<text x="{x0+width+8:.2f}" y="{y+3}" class="value">{ratio:.6f}×</text>',
        ])
        y += 42
    summary = data["summary"]
    out.extend([
        f'<line x1="{x0+230}" y1="155" x2="{x0+230}" y2="{height-105}" stroke="#263746" stroke-width="2"/>',
        f'<text x="40" y="{height-82}" font-size="14" font-weight="bold">Correctness: {summary["target_run_count"]} target runs; all guards={summary["all_correctness_checks_pass"]}; semantic replays={summary["all_semantic_replays_match"]}.</text>',
        f'<text x="40" y="{height-58}" font-size="14">Historical extraction tests: {summary["historical_cap_extraction_complete_count"]}/26 complete; original capped records remain censored and unchanged.</text>',
        f'<text x="40" y="{height-32}" class="small">Exact CPU operation counts, L0 non-isolated diagnostic; no wall-time or higher-arity claim. [pcc:unverified]</text>',
        f'<text x="40" y="{height-10}" class="small">Source: <a href="results-r1-summary.json">results-r1-summary.json</a> and results-r1-summary-evidence/aggregate-arms.json.xz; editable SVG text and rectangles.</text>',
        '</svg>',
    ])
    (lane / "split_graph.svg").write_text("\n".join(out) + "\n")
    print(lane / "split_graph.svg")


if __name__ == "__main__":
    main()
