#!/usr/bin/env python3
"""Render retained replay/fresh summaries as editable SVG; presentation only."""
from __future__ import annotations

import html
import json
from pathlib import Path


def main() -> None:
    lane = Path(__file__).resolve().parent
    fresh = json.loads((lane / "fresh-r1-summary.json").read_text())
    replay = json.loads((lane / "VALIDATION.json").read_text())
    rows = [(cell["cell"], row) for cell in fresh["cells"] for row in cell["comparisons"]]
    height = 310 + 42 * len(rows)
    out = [
        f'<svg xmlns="http://www.w3.org/2000/svg" width="1200" height="{height}" viewBox="0 0 1200 {height}">',
        '<title>Independent split-graph replay and fresh same-arity ablation</title>',
        '<desc>Editable exact operation-count chart. Common normal forms, branch order and secant caching are separately charged on fresh public toy cells.</desc>',
        f'<rect width="1200" height="{height}" fill="#ffffff"/>',
        '<style>text{font-family:Arial,sans-serif;fill:#17232d}.small{font-size:12px}.label{font-size:13px}.value{font-size:12px;font-weight:bold}.axis{stroke:#526575;stroke-width:1}.grid{stroke:#d8e0e6;stroke-width:1}</style>',
        '<text x="40" y="38" font-size="23" font-weight="bold">Split-graph independent replay + fresh-cell ablation</text>',
        '<text x="40" y="65" font-size="14">Charged field operations: setup + common normal forms + four completions + misses + witnesses + rank</text>',
        f'<text x="40" y="91" font-size="13">Historical replay: {replay["target_runs_independently_checked"]} targets, {replay["historical_caps_independently_checked"]}/26 caps, byte-identical={replay["replay_byte_identical"]}</text>',
        '<text x="40" y="116" font-size="13" fill="#8b2e2e">Two summands only; no sign products, higher arity, wall-time, IC1, rho or asymptotic claim.</text>',
        f'<text x="40" y="143" font-size="14" font-weight="bold">Fresh correctness: {html.escape(str(fresh["summary"]["all_correctness_checks_pass"]))}; ablation identities: {html.escape(str(fresh["summary"]["all_ablation_identities_pass"]))}</text>',
    ]
    x0 = 390
    scale = 460
    for tick in (0.5, 0.75, 1.0, 1.25, 1.5):
        x = x0 + (tick - 0.5) * scale
        out.append(f'<line x1="{x:.1f}" y1="170" x2="{x:.1f}" y2="{height-120}" class="{"axis" if tick == 1.0 else "grid"}" stroke-dasharray="{"none" if tick == 1.0 else "4 4"}"/>')
        out.append(f'<text x="{x:.1f}" y="166" text-anchor="middle" class="small">{tick:.2f}×</text>')
    y = 200
    for cell, comparison in rows:
        ratio = comparison["common_over_dense_charged_field_ops"]
        width = max(0.0, (ratio - 0.5) * scale) if ratio is not None else 0.0
        fill = "#2b8a5e" if ratio is not None and ratio < 1 else "#b44a4a" if ratio is not None else "#7b858c"
        label = f"{ratio:.6f}×" if ratio is not None else "n/a"
        geometry = comparison["geometry"]
        out.extend([
            f'<text x="40" y="{y+3}" class="label">{html.escape(cell)} / {html.escape(geometry)}</text>',
            f'<rect x="{x0}" y="{y-10}" width="{width:.2f}" height="18" rx="2" fill="{fill}" opacity="0.88"/>',
            f'<text x="{x0+width+8:.2f}" y="{y+3}" class="value">{label}</text>',
        ])
        y += 42
    summary = fresh["summary"]
    out.extend([
        f'<line x1="{x0+230}" y1="170" x2="{x0+230}" y2="{height-120}" stroke="#263746" stroke-width="2"/>',
        f'<text x="40" y="{height-94}" font-size="14" font-weight="bold">Fresh target runs: {summary["target_run_count"]}; relation parity={summary["all_relation_sets_match"]}; scalar replay={summary["all_scalar_replays_pass"]}.</text>',
        f'<text x="40" y="{height-70}" font-size="13">Ordering compares fixed/reversed completions without cache; cache arms isolate full-root witness reuse. Zero hits remain a valid null result.</text>',
        f'<text x="40" y="{height-44}" class="small">Exact CPU operation counts, L0 non-isolated diagnostic; all outcomes [pcc:unverified].</text>',
        f'<text x="40" y="{height-20}" class="small">Sources: <a href="VALIDATION.json">VALIDATION.json</a>, <a href="fresh-r1-summary.json">fresh-r1-summary.json</a> and deterministic evidence shards.</text>',
        '</svg>',
    ])
    (lane / "split_graph_replay.svg").write_text("\n".join(out) + "\n")
    print(lane / "split_graph_replay.svg")


if __name__ == "__main__":
    main()
