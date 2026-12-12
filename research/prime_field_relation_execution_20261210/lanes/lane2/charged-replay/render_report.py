#!/usr/bin/env python3
"""Render the charged-replay editable SVG and combined PDF; reporting glue only."""
from __future__ import annotations

import csv
import hashlib
import html
import json
import lzma
import math
import re
import xml.etree.ElementTree as ET
from collections import Counter
from datetime import datetime, timezone
from pathlib import Path

from pypdf import PdfReader
from reportlab.lib import colors
from reportlab.lib.enums import TA_CENTER
from reportlab.lib.pagesizes import A4
from reportlab.lib.styles import ParagraphStyle, getSampleStyleSheet
from reportlab.lib.units import mm
from reportlab.pdfbase import pdfmetrics
from reportlab.pdfbase.ttfonts import TTFont
from reportlab.platypus import PageBreak, Paragraph, Preformatted, SimpleDocTemplate
from svglib.svglib import svg2rlg

ROOT = Path(__file__).resolve().parent
REPORT = ROOT / "REPORT.md"
SVG = ROOT / "charged-replay.svg"
PDF = ROOT / "REPORT.pdf"
ANALYSIS = ROOT / "analysis.json.xz"
VALIDATION = ROOT / "validation.json"
FONT_DIR = Path("/usr/share/fonts/truetype/dejavu")
pdfmetrics.registerFont(TTFont("LaneSans", FONT_DIR / "DejaVuSans.ttf"))
pdfmetrics.registerFont(TTFont("LaneSansBold", FONT_DIR / "DejaVuSans-Bold.ttf"))
pdfmetrics.registerFont(TTFont("LaneMono", FONT_DIR / "DejaVuSansMono.ttf"))
LINK = re.compile(r"\[([^]]+)]\(([^)]+)\)")
CODE = re.compile(r"`([^`]+)`")
BOLD = re.compile(r"\*\*([^*]+)\*\*")


def sha256(path: Path) -> str:
    return hashlib.sha256(path.read_bytes()).hexdigest()


def esc(value: object) -> str:
    return html.escape(str(value), quote=True)


def short_cell(cell: str) -> str:
    if cell.startswith("p=17"):
        base = "F17-C" if "base=candidate" in cell else "F17-N"
        return f"{base}-m{re.search(r'm=([234])', cell).group(1)}"
    p = re.search(r"p=(\d+)", cell).group(1)
    d = re.search(r"d=(\d+)", cell).group(1)
    m = re.search(r"m=([234])", cell).group(1)
    return f"F{p}-d{d}-m{m}"


def make_svg(analysis: dict) -> None:
    coverage = analysis["coverage"]
    controls = [row for row in analysis["direct_controls"] if row["replicate"] == 0]
    if not controls:
        raise RuntimeError("no retained replicate-0 direct controls")
    complete = coverage["complete_six_arm_cell_replicates"]
    partial = len(coverage["partial_cell_replicates"])
    untouched = len(coverage["untouched_cell_replicates"])
    status = analysis["status"].upper()
    height = 510 + 34 * len(controls)
    out = [
        f'<svg xmlns="http://www.w3.org/2000/svg" width="1200" height="{height}" viewBox="0 0 1200 {height}">',
        '<title>Lane 2 charged group replay accounting</title>',
        '<desc>Editable vector report. Corrected direct charges, exact witness and rank controls, original panel censoring. All results pcc unverified.</desc>',
        '<style>text{font-family:DejaVu Sans,Arial,sans-serif;fill:#172033}.title{font-size:25px;font-weight:700}.subtitle{font-size:14px;fill:#475569}.h{font-size:16px;font-weight:700}.label{font-size:11px}.small{font-size:10px;fill:#475569}.num{font-size:12px;font-weight:700}.grid{stroke:#dbe3ec;stroke-width:1}.box{fill:#f8fafc;stroke:#cbd5e1}.warn{fill:#fff7ed;stroke:#ea580c}</style>',
        f'<rect width="1200" height="{height}" fill="white"/>',
        '<text class="title" x="36" y="40">Lane 2: charged exact-scan group replay</text>',
        f'<text class="subtitle" x="36" y="66">{esc(status)} • independent witness/rank controls • no speedup or end-to-end claim • [pcc:unverified]</text>',
        '<rect class="box" x="36" y="88" width="1128" height="154" rx="8"/>',
        '<text class="h" x="54" y="116">Original frozen schedule and retained boundary</text>',
    ]
    bar_x, bar_y, bar_w = 250, 132, 650
    cursor = bar_x
    for value, color, label in ((complete, "#16a34a", "complete"), (partial, "#d97706", "partial"), (untouched, "#94a3b8", "untouched")):
        width = bar_w * value / 63
        if width:
            out.append(f'<rect x="{cursor:.3f}" y="{bar_y}" width="{width:.3f}" height="25" fill="{color}"><title>{value} {label}</title></rect>')
        cursor += width
    totals = analysis["totals"]
    out.extend([
        f'<text class="label" x="250" y="178">{complete} complete six-arm cells • {partial} partial • {untouched} untouched</text>',
        f'<text class="num" x="54" y="207">{coverage["raw_main_arms"]} / 378 main raw arms</text>',
        f'<text class="label" x="300" y="207">{totals["rows"]:,} target rows • {totals["f4_timeouts"]:,} F4 timeouts • {totals["missing_witnesses"]} missing / {totals["unexpected_witnesses"]} unexpected</text>',
        f'<text class="label" x="54" y="229">{coverage["summaries"]} flushed summaries • {coverage["reference_receipts"]} independent reference receipts • rank mismatches: {analysis["rank_mismatches"]}</text>',
        '<rect class="warn" x="36" y="260" width="1128" height="100" rx="8"/>',
        '<text class="h" x="54" y="286">Exact F17 candidate / m=2 / target [0,6] control</text>',
        '<text class="num" x="54" y="312">64 sign candidates → 128 group calls • 8 doubles • 344 adds • 192 muls • 56 inversions</text>',
        '<text class="num" x="54" y="338">Charged work = 344 + 192 + 32×56 = 2,328 (historical defective row: 0)</text>',
        '<text class="h" x="36" y="398">Direct target charge equals independent full-reference charge</text>',
        '<text class="small" x="36" y="418">Replicate 0; log scale. Every point is a measured accounting control, not a performance ratio.</text>',
    ])
    values = [int(row["expected_each_target_charge"]) for row in controls]
    lo = 10 ** math.floor(math.log10(min(values)))
    hi = 10 ** math.ceil(math.log10(max(values)))
    if lo == hi:
        hi = lo * 10
    x0, x1 = 300, 1110

    def xpos(value: int) -> float:
        return x0 + (math.log10(value) - math.log10(lo)) / (math.log10(hi) - math.log10(lo)) * (x1 - x0)

    plot_top = 450
    tick = lo
    while tick <= hi:
        x = xpos(tick)
        out.append(f'<line class="grid" x1="{x:.2f}" y1="432" x2="{x:.2f}" y2="{plot_top + 34 * len(controls) - 12}"/>')
        out.append(f'<text class="label" x="{x:.2f}" y="{plot_top + 34 * len(controls) + 8}" text-anchor="middle">{tick:g}</text>')
        tick *= 10
    for index, row in enumerate(controls):
        y = plot_top + 34 * index
        value = int(row["expected_each_target_charge"])
        x = xpos(value)
        label = short_cell(row["cell"])
        out.append(f'<text class="label" x="36" y="{y + 4}">{esc(label)}</text>')
        out.append(f'<line class="grid" x1="210" y1="{y}" x2="1110" y2="{y}"/>')
        out.append(f'<circle cx="{x:.2f}" cy="{y}" r="6" fill="#2563eb"><title>{esc(label)} direct charge {value}; group calls {row["reference_ops"]["group_calls"]}</title></circle>')
        out.append(f'<text class="label" x="{min(x + 10, 1040):.2f}" y="{y - 8}">{value:,}</text>')
    out.extend([
        f'<text class="small" x="36" y="{height - 24}">Sources: REPORT.md, analysis.json.xz, comparison.csv, run-full JSONL/JSON, Rust exact controls. Historical rows unchanged.</text>',
        '</svg>',
    ])
    SVG.write_text("\n".join(out) + "\n")


def inline(text: str) -> str:
    escaped = html.escape(text, quote=True)
    escaped = LINK.sub(lambda m: f'<link href="{m.group(2)}" color="#1d4ed8">{m.group(1)}</link>', escaped)
    escaped = BOLD.sub(lambda m: f"<b>{m.group(1)}</b>", escaped)
    return CODE.sub(lambda m: f'<font name="LaneMono">{m.group(1)}</font>', escaped)


def footer(canvas, document) -> None:
    canvas.saveState()
    canvas.setFont("LaneSans", 7.5)
    canvas.setFillColor(colors.HexColor("#64748b"))
    canvas.drawString(36, 22, "Lane 2 charged replay • [pcc:unverified]")
    canvas.drawRightString(A4[0] - 36, 22, f"Page {document.page}")
    canvas.restoreState()


def styles() -> dict:
    base = getSampleStyleSheet()
    return {
        "title": ParagraphStyle("LaneTitle", parent=base["Title"], fontName="LaneSansBold", fontSize=17, leading=22, textColor=colors.HexColor("#0f172a"), spaceAfter=10),
        "h2": ParagraphStyle("LaneH2", parent=base["Heading2"], fontName="LaneSansBold", fontSize=12, leading=15, textColor=colors.HexColor("#1e3a8a"), spaceBefore=9, spaceAfter=5),
        "h3": ParagraphStyle("LaneH3", parent=base["Heading3"], fontName="LaneSansBold", fontSize=10, leading=13, textColor=colors.HexColor("#334155"), spaceBefore=7, spaceAfter=4),
        "body": ParagraphStyle("LaneBody", parent=base["BodyText"], fontName="LaneSans", fontSize=8.2, leading=11.4, spaceAfter=4),
        "bullet": ParagraphStyle("LaneBullet", parent=base["BodyText"], fontName="LaneSans", fontSize=8.2, leading=11.4, leftIndent=13, firstLineIndent=-7, spaceAfter=3),
        "code": ParagraphStyle("LaneCode", parent=base["Code"], fontName="LaneMono", fontSize=5.8, leading=7.4, leftIndent=4, rightIndent=4, backColor=colors.HexColor("#f1f5f9"), borderPadding=4, spaceBefore=3, spaceAfter=5),
        "figure": ParagraphStyle("LaneFigure", parent=base["Title"], fontName="LaneSansBold", fontSize=15, leading=19, alignment=TA_CENTER, spaceAfter=8),
    }


def markdown_story(text: str, style: dict) -> list:
    story, paragraph, code_lines, table_lines = [], [], [], []
    in_code = False

    def flush_paragraph() -> None:
        if paragraph:
            story.append(Paragraph(inline(" ".join(paragraph)), style["body"]))
            paragraph.clear()

    def flush_table() -> None:
        if table_lines:
            story.append(Preformatted("\n".join(table_lines), style["code"]))
            table_lines.clear()

    for line in text.splitlines():
        if line.startswith("```"):
            flush_paragraph()
            flush_table()
            if in_code:
                story.append(Preformatted("\n".join(code_lines), style["code"]))
                code_lines.clear()
                in_code = False
            else:
                in_code = True
            continue
        if in_code:
            code_lines.append(line)
            continue
        if line.startswith("|"):
            flush_paragraph()
            table_lines.append(line)
            continue
        flush_table()
        if not line.strip():
            flush_paragraph()
        elif line.startswith("### "):
            flush_paragraph()
            story.append(Paragraph(inline(line[4:]), style["h3"]))
        elif line.startswith("## "):
            flush_paragraph()
            story.append(Paragraph(inline(line[3:]), style["h2"]))
        elif line.startswith("# "):
            flush_paragraph()
            story.append(Paragraph(inline(line[2:]), style["title"]))
        elif line.startswith("- "):
            flush_paragraph()
            story.append(Paragraph("• " + inline(line[2:]), style["bullet"]))
        elif re.match(r"^\d+\. ", line):
            flush_paragraph()
            story.append(Paragraph(inline(line), style["bullet"]))
        elif line.startswith("!["):
            flush_paragraph()
            story.append(Paragraph("The editable charged-replay.svg is appended as the combined visual.", style["body"]))
        else:
            paragraph.append(line.strip())
    flush_paragraph()
    flush_table()
    if code_lines:
        story.append(Preformatted("\n".join(code_lines), style["code"]))
    return story


def make_report(analysis: dict) -> None:
    coverage = analysis["coverage"]
    totals = analysis["totals"]
    status = analysis["status"].upper()
    controls = [row for row in analysis["direct_controls"] if row["replicate"] == 0]
    recon = analysis["charge_reconciliations"]
    comparison = list(csv.DictReader((ROOT / "comparison.csv").open()))
    retained_r0 = [row for row in comparison if row["replicate"] == "0" and row["status"] != "untouched"]
    censor = (analysis["censored_marker"] or "none; the complete original schedule finished").strip()
    lines = [
        "# Lane 2 successor: charged exact-scan group replay",
        "",
        f"**Status: `{status}; COUNTED_GROUP_REPLAY_CONTROLS_PASS; NO_SPEEDUP_OR_END_TO_END_CLAIM`.**",
        "Every mathematical, implementation and empirical statement is producer-side `[pcc:unverified]`. No PCC claim, relation-source improvement, wall-time speedup, sub-rho result, or ECDLP solve is asserted. `[pcc:unverified]`",
        "",
        "![Charged replay evidence](charged-replay.svg)",
        "",
        "## 1. Repair and exact controls",
        "",
        "Production `exact_scan` now computes every full sum with `CountField::point_sum`, folding through counted `point_add`. The original `ToyCurve::add/sum` implementation remains only as a `cfg(test)` oracle. Witness acceptance still compares the full public group sum with the target independently of polynomial-zero classification; expected witnesses come from the separately enumerated direct reference. `[pcc:unverified]`",
        "",
        "The unchanged baseline passed 8/8 lane tests. After the repair, the exact direct control passed and the full lane passed 9/9; the existing F4 controls passed 23/23. The required Clippy invocation exited 101 with 33 pre-existing errors outside `prime_field_relation_lane2.rs`; no lint was suppressed and no clean-Clippy claim is made. `[pcc:unverified]`",
        "",
        "| F17 candidate, m=2, target [0,6] | Exact required and observed value |",
        "| --- | ---: |",
        "| X candidates / sign candidates / witnesses | 16 / 64 / 3 |",
        "| Group calls / doubles | 128 / 8 |",
        "| Field adds / muls / inversions | 344 / 192 / 56 |",
        "| Charged equivalents | 344 + 192 + 32×56 = **2,328** |",
        "| Historical defective direct charge | 0 (historical row retained unchanged) |",
        "",
        "The test also checks all 64 counted sums against the original test-only arithmetic and requires exact `FieldOps` equality with the independent full reference. `[pcc:unverified]`",
        "",
        "## 2. Frozen panel and retained coverage",
        "",
        "The fresh protocol, predictions, seed manifest, source pins and analyzer were committed at `a12d36e6eb2522eb2fcfbf8b5d7f76fcc69899c8` before panel outcomes. The original study ID and random streams were reused intentionally for pairing, not independent sampling. The command requested all 63 original cell-replicates, all six arms and the thin-cone diagnostic with no `--only` filter. `[pcc:unverified]`",
        "",
        "| Coverage | Retained |",
        "| --- | ---: |",
        f"| Main raw arms | {coverage['raw_main_arms']} / 378 |",
        f"| Complete six-arm cell-replicates | {coverage['complete_six_arm_cell_replicates']} / 63 |",
        f"| Partial cell-replicates | {len(coverage['partial_cell_replicates'])} |",
        f"| Untouched cell-replicates | {len(coverage['untouched_cell_replicates'])} |",
        f"| Flushed arm summaries | {coverage['summaries']} |",
        f"| Construction / independent reference receipts | {coverage['construction_receipts']} / {coverage['reference_receipts']} |",
        f"| Thin-cone diagnostic rows | {coverage['cone_diagnostic_rows']} |",
        "",
        f"Exact stop/resource boundary: `{censor}`. A 20-minute cap is a censored resource outcome, not proof of infeasibility. `comparison.csv` retains every partial and untouched cell with its missing arms; none is replaced by a filtered run. `[pcc:unverified]`",
        "",
        "## 3. Witness, rank and charge validation",
        "",
        "| Check | Exact retained outcome |",
        "| --- | ---: |",
        f"| Main target rows | {totals['rows']:,} |",
        f"| Expected / recovered witness occurrences | {totals['expected_witnesses']:,} / {totals['recovered_witnesses']:,} |",
        f"| Missing / unexpected witnesses | {totals['missing_witnesses']} / {totals['unexpected_witnesses']} |",
        f"| Cold / replay false negatives | {totals['false_negatives']} / {totals['replay_false_negatives']} |",
        f"| F4 timeouts / caps | {totals['f4_timeouts']} / {totals['f4_capped']} |",
        f"| Independent panel-rank mismatches | {analysis['rank_mismatches']} |",
        f"| Direct arms checked against independent reference charges | {len(analysis['direct_controls'])} |",
        f"| Analyzer errors | {len(analysis['validation']['errors'])} |",
        "",
        "Every completed direct target row must equal the independent full-reference charge, and every eight-target direct summary must have exactly eight times the reference group/field counters. These checks cover every retained direct arm, not only the F17 unit fixture. `[pcc:unverified]`",
        "",
        "| Charge component over retained arms | Charged equivalents |",
        "| --- | ---: |",
        f"| Target-row sum | {sum(row['target_row_sum'] for row in recon):,} |",
        f"| Aggregate independent-rank work | {sum(row['rank_charge'] for row in recon):,} |",
        f"| Derived GAG planning-extra rank work | {sum(row['planning_extra_rank_charge_derived'] for row in recon):,} |",
        f"| Cone compiler learning work | {sum(row['cone_compiler_charge'] for row in recon):,} |",
        f"| Reconciled ArmSummary total | {sum(row['summary_charge'] for row in recon):,} |",
        "",
        "Fixture construction, rejected graph proposals, independent reference construction and full-reference rank remain in `run-full/result.json` receipts. Planning, cone learning, replay/fallback and exact recovery remain in their raw rows and summaries. Missing cells are not zero-filled. `[pcc:unverified]`",
        "",
        "### Replicate-0 direct/reference controls",
        "",
        "| Cell | Charge per direct target | Group calls | Doubles | Field adds / muls / inversions |",
        "| --- | ---: | ---: | ---: | ---: |",
    ]
    for row in controls:
        ops = row["reference_ops"]
        lines.append(f"| {short_cell(row['cell'])} | {row['expected_each_target_charge']:,} | {ops['group_calls']:,} | {ops['group_doubles']:,} | {ops['adds']:,} / {ops['muls']:,} / {ops['inversions']:,} |")
    lines.extend([
        "",
        "### Retained replicate-0 paired accounting diagnostics",
        "",
        "Ratios are incumbent/arm under the corrected declared accounting model. They are not called improvements and do not satisfy wall-time, growing-size, matched-rho, or end-to-end gates. Blank cells are censored. `[pcc:unverified]`",
        "",
        "| Cell | Arms | I work | B work | GAG work | Cone work | Random work | Direct work |",
        "| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |",
    ])
    for row in retained_r0:
        def value(key: str) -> str:
            raw = row[f"{key}_summary_work"]
            return f"{int(raw):,}" if raw else "—"
        lines.append(f"| {short_cell(row['cell'])} | {row['arms_retained']} | {value('incumbent')} | {value('balanced')} | {value('gag')} | {value('cone')} | {value('random')} | {value('direct')} |")
    cone_statuses = Counter(row["cone_status"] for row in recon if row["arm"] == "cone")
    lines.extend([
        "",
        "## 4. Cone, timeout and prediction review",
        "",
        f"Retained cone statuses: `{dict(sorted(cone_statuses.items()))}`. All certified misses, fallbacks, false negatives and two-second F4 timeouts remain in raw rows. The separate thin diagnostic runs only if the original schedule reaches it. `[pcc:unverified]`",
        "",
        "| Frozen prediction | Outcome |",
        "| --- | --- |",
        f"| Nonzero direct work and exact reference equality | {'Supported on every retained direct arm' if analysis['validation']['all_direct_rows_match_independent_reference_charge'] else 'Falsified; see analyzer errors'} |",
        f"| Exact witness and independent-rank invariance | {totals['missing_witnesses']} missing, {totals['unexpected_witnesses']} unexpected, {analysis['rank_mismatches']} rank mismatches |",
        "| Corrected totals exceed incomplete historical totals where sums ran | Evaluated only as accounting; historical rows were not rewritten |",
        f"| Original cap may censor before completion | {status}; exact boundary above |",
        "| No wall/sub-rho/end-to-end claim | Preserved |",
        "",
        "Witness parity and equal panel rank argue against a changed relation distribution on these retained public fixtures; they do not prove that no other relation source exists. A bounded toy panel establishes no asymptotic result. `[pcc:unverified]`",
        "",
        "## 5. Evidence and reproduction",
        "",
        "Primary artifacts are `run-full/`, `analysis.json.xz`, `comparison.csv`, `controls-*.log`, `input-manifest.json`, `hardware.json`, `validation.json`, `charged-replay.svg`, and `REPORT.pdf`. The benchmark record is `benchmarks/records/20261212T0417Z-prime-field-lane2-charged-replay.json`; its status and raw hashes are retained separately from scientific standing. `[pcc:unverified]`",
        "",
        "```sh",
        "cargo test --release --lib prime_field_relation_lane2",
        "python3 research/prime_field_relation_execution_20261210/lanes/lane2/charged-replay/analyze_outputs.py",
        "python3 research/prime_field_relation_execution_20261210/lanes/lane2/charged-replay/render_report.py",
        "```",
        "",
        "No canonical IC leaderboard, curve-transfer graph, validation ledger, historical lane-2 row, or historical F127 cap is changed. The lane-specific SVG/PDF is the required visual report; canonical graphs remain current because no verified graphable result was produced. `[pcc:unverified]`",
        "",
    ])
    REPORT.write_text("\n".join(lines))


def main() -> None:
    analysis = json.loads(lzma.decompress(ANALYSIS.read_bytes()))
    make_report(analysis)
    make_svg(analysis)
    style = styles()
    story = markdown_story(REPORT.read_text(), style)
    story.append(PageBreak())
    story.append(Paragraph("Charged group replay and retained panel boundary", style["figure"]))
    drawing = svg2rlg(str(SVG))
    scale = min((A4[0] - 24 * mm) / drawing.width, (A4[1] - 45 * mm) / drawing.height)
    drawing.width *= scale
    drawing.height *= scale
    drawing.scale(scale, scale)
    story.append(drawing)
    document = SimpleDocTemplate(
        str(PDF), pagesize=A4, rightMargin=36, leftMargin=36, topMargin=36, bottomMargin=34,
        title="Lane 2 charged exact-scan group replay", author="Anonymous",
        subject="Counted group replay controls and censored paired accounting panel",
        creator="charged-replay render_report.py",
    )
    document.build(story, onFirstPage=footer, onLaterPages=footer)
    reader = PdfReader(str(PDF))
    pages = len(reader.pages)
    extracted = "\n".join(page.extract_text() or "" for page in reader.pages)
    markers = ["2,328", "64", "128", "[pcc:unverified]", analysis["status"].upper()]
    missing = [marker for marker in markers if marker not in extracted]
    if missing:
        raise RuntimeError(f"combined PDF missing markers: {missing}")
    root = ET.parse(SVG).getroot()
    counts = Counter(el.tag.rsplit("}", 1)[-1] for el in root.iter())
    if counts["text"] < 30 or counts["circle"] < 1 or counts["image"]:
        raise RuntimeError(f"SVG editability/raster check failed: {counts}")
    validation = {
        "schema": "prime-field-lane2-charged-replay-validation/v1",
        "generated_utc": datetime.now(timezone.utc).isoformat(),
        "pcc": "unverified",
        "commands": [
            "cargo test --release --lib prime_field_relation_lane2",
            "cargo test --release --lib f4_fp",
            "cargo clippy --release --lib --bin ca-icx --test icx -- -D warnings",
            "python3 tools/benchrec.py run benchmarks/records/20261212T0417Z-prime-field-lane2-charged-replay.json -- env RAYON_NUM_THREADS=1 taskset -c 0 suite/target/release/prime_field_relation_lane2 --out research/prime_field_relation_execution_20261210/lanes/lane2/charged-replay/run-full --replicates 3",
            "python3 research/prime_field_relation_execution_20261210/lanes/lane2/charged-replay/analyze_outputs.py",
            "python3 research/prime_field_relation_execution_20261210/lanes/lane2/charged-replay/render_report.py",
        ],
        "controls": json.loads((ROOT / "input-manifest.json").read_text())["control_outcomes"],
        "analysis_validation": analysis["validation"],
        "coverage": analysis["coverage"],
        "totals": analysis["totals"],
        "rank_mismatches": analysis["rank_mismatches"],
        "direct_controls": len(analysis["direct_controls"]),
        "svg": {"sha256": sha256(SVG), "editable_element_counts": dict(sorted(counts.items())), "embedded_raster_images": counts["image"]},
        "pdf": {"sha256": sha256(PDF), "pages": pages, "required_text_markers": markers, "missing_text_markers": missing, "includes_report_and_svg": True},
        "artifact_sha256": {path.name: sha256(path) for path in (REPORT, ANALYSIS, ROOT / "comparison.csv", ROOT / "analyze_outputs.py", Path(__file__))},
        "historical_rows_rewritten": False,
        "wall_tier": "L0-exploratory; no wall-time, sub-rho, or end-to-end claim",
    }
    VALIDATION.write_text(json.dumps(validation, indent=2, sort_keys=True) + "\n")
    print(f"svg_sha256={sha256(SVG)}")
    print(f"pdf_sha256={sha256(PDF)}")
    print(f"pages={pages}")


if __name__ == "__main__":
    main()
