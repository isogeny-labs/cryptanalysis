#!/usr/bin/env python3
"""Render the lane-2 editable SVG and combined PDF; reporting glue only."""
from __future__ import annotations

import csv
import hashlib
import lzma
import html
import json
import math
import re
import subprocess
import sys
import xml.etree.ElementTree as ET
from collections import Counter
from datetime import datetime, timezone
from pathlib import Path

from pypdf import PdfReader
from reportlab.lib import colors
from reportlab.lib.enums import TA_CENTER
from reportlab.lib.pagesizes import A4
from reportlab.lib.styles import ParagraphStyle, getSampleStyleSheet
from reportlab.lib.units import inch, mm
from reportlab.pdfbase import pdfmetrics
from reportlab.pdfbase.ttfonts import TTFont
from reportlab.platypus import PageBreak, Paragraph, Preformatted, SimpleDocTemplate, Spacer
from svglib.svglib import svg2rlg

ROOT = Path(__file__).resolve().parent
REPORT = ROOT / "REPORT.md"
SVG = ROOT / "lane2.svg"
PDF = ROOT / "REPORT.pdf"
ANALYSIS = ROOT / "analysis.json.xz"
COMPARISON = ROOT / "comparison.csv"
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
    rows = [row for row in csv.DictReader(COMPARISON.open()) if row["replicate"] == "0"]
    if len(rows) != 15:
        raise RuntimeError("SVG expects 15 retained replicate-0 cells")
    out = [
        '<svg xmlns="http://www.w3.org/2000/svg" width="1200" height="980" viewBox="0 0 1200 980">',
        '<title>Lane 2 retained GAG, balanced and cone evidence</title>',
        '<desc>Editable vector report. Full panel censored; work accounting incomplete; all results pcc unverified.</desc>',
        '<style>text{font-family:DejaVu Sans,Arial,sans-serif;fill:#172033}.title{font-size:25px;font-weight:700}.subtitle{font-size:14px;fill:#475569}.h{font-size:16px;font-weight:700}.label{font-size:11px}.small{font-size:10px;fill:#475569}.num{font-size:12px;font-weight:700}.axis{stroke:#94a3b8;stroke-width:1}.grid{stroke:#dbe3ec;stroke-width:1}.parity{stroke:#334155;stroke-width:2;stroke-dasharray:6 4}.box{fill:#f8fafc;stroke:#cbd5e1}.warn{fill:#fff1f2;stroke:#e11d48}</style>',
        '<rect width="1200" height="980" fill="white"/>',
        '<text class="title" x="36" y="40">Lane 2: retained presentation comparison</text>',
        '<text class="subtitle" x="36" y="66">CENSORED PARTIAL • witness parity on retained rows • no complete native-work claim • [pcc:unverified]</text>',
        '<rect class="box" x="36" y="88" width="1128" height="142" rx="8"/>',
        '<text class="h" x="54" y="116">Frozen coverage and censoring</text>',
        '<text class="label" x="54" y="142">63 scheduled cell-replicates</text>',
    ]
    bar_x, bar_y, bar_w = 220, 128, 560
    segments = [(32, "#16a34a", "32 complete"), (1, "#d97706", "1 partial"), (30, "#94a3b8", "30 untouched")]
    cursor = bar_x
    for value, color, label in segments:
        width = bar_w * value / 63
        out.append(f'<rect x="{cursor:.3f}" y="{bar_y}" width="{width:.3f}" height="25" fill="{color}"><title>{esc(label)}</title></rect>')
        cursor += width
    out.extend([
        '<text class="label" x="220" y="174">32 complete</text>',
        '<text class="label" x="350" y="174" fill="#b45309">1 partial: F83 d5 m4 r0 (I/B/G/C)</text>',
        '<text class="label" x="690" y="174">30 untouched: all F101/F127</text>',
        '<text class="num" x="54" y="207">196 / 378 main raw arms</text>',
        '<text class="label" x="270" y="207">2,536 full rows • 288 two-second F4 timeouts • 0 caps</text>',
        '<text class="label" x="805" y="207">0 missing • 0 unexpected • 0 false negatives</text>',
        '<text class="h" x="36" y="266">Replicate-0 incomplete TargetRow work ratios: incumbent / arm</text>',
        '<text class="small" x="36" y="286">Log scale; parity = 1.0. These are not complete native-work ratios.</text>',
        '<circle cx="825" cy="260" r="6" fill="#2563eb"/><text class="label" x="838" y="265">Balanced</text>',
        '<circle cx="925" cy="260" r="6" fill="#ea580c"/><text class="label" x="938" y="265">GAG</text>',
        '<circle cx="1000" cy="260" r="6" fill="#9333ea"/><text class="label" x="1013" y="265">Cone</text>',
    ])
    x0, x1 = 250, 1140
    lo, hi = 0.1, 2.0

    def xpos(value: float) -> float:
        return x0 + (math.log(value) - math.log(lo)) / (math.log(hi) - math.log(lo)) * (x1 - x0)

    plot_top, row_step = 320, 34
    plot_bottom = plot_top + row_step * (len(rows) - 1)
    for tick in (0.1, 0.25, 0.5, 1.0, 2.0):
        x = xpos(tick)
        css = "parity" if tick == 1.0 else "grid"
        out.append(f'<line class="{css}" x1="{x:.2f}" y1="302" x2="{x:.2f}" y2="{plot_bottom + 18}"/>')
        out.append(f'<text class="label" x="{x:.2f}" y="{plot_bottom + 38}" text-anchor="middle">{tick:g}</text>')
    colors_by_arm = {"balanced": "#2563eb", "gag": "#ea580c", "cone": "#9333ea"}
    for index, row in enumerate(rows):
        y = plot_top + index * row_step
        out.append(f'<text class="label" x="36" y="{y + 4}">{esc(short_cell(row["cell"]))}</text>')
        out.append(f'<line class="grid" x1="180" y1="{y}" x2="1140" y2="{y}"/>')
        for arm, color in colors_by_arm.items():
            value = float(row[f"incumbent_over_{arm}_work"])
            x = xpos(value)
            out.append(
                f'<circle cx="{x:.2f}" cy="{y}" r="5" fill="{color}">'
                f'<title>{esc(short_cell(row["cell"]))} {esc(arm)} I/arm={value:.6f}</title></circle>'
            )
    out.extend([
        f'<text class="small" x="36" y="{plot_bottom + 66}">Balanced is below incumbent row-sum work in 7/15 r0 cells (11/33 including replicates); GAG and cone: 0/33.</text>',
        '<rect class="warn" x="36" y="866" width="1128" height="82" rx="8"/>',
        '<text class="h" x="54" y="892" fill="#be123c">UNCHARGED_GROUP_REPLAY</text>',
        '<text class="label" x="54" y="914">ToyCurve::sum is uncounted in every arm. Direct target rows record zero charged work despite group additions.</text>',
        '<text class="label" x="54" y="934">Complete native work is unknown, not zero. Direct work ratios suppressed; wall times remain L0 exploratory.</text>',
        '<text class="small" x="36" y="970">Sources: REPORT.md, analysis.json, comparison.csv, retained smoke/ and run-full/ JSONL. No missing run was reconstructed.</text>',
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
    canvas.drawString(36, 22, "Lane 2 retained comparison • [pcc:unverified]")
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
            story.append(Paragraph("The editable lane2.svg is appended as the combined visual.", style["body"]))
        else:
            paragraph.append(line.strip())
    flush_paragraph()
    flush_table()
    if code_lines:
        story.append(Preformatted("\n".join(code_lines), style["code"]))
    return story


def make_pdf() -> int:
    style = styles()
    story = markdown_story(REPORT.read_text(), style)
    story.append(PageBreak())
    story.append(Paragraph("Lane 2 retained evidence and accounting boundary", style["figure"]))
    drawing = svg2rlg(str(SVG))
    max_width = A4[0] - 24 * mm
    max_height = A4[1] - 45 * mm
    scale = min(max_width / drawing.width, max_height / drawing.height)
    drawing.width *= scale
    drawing.height *= scale
    drawing.scale(scale, scale)
    story.append(drawing)
    story.append(Spacer(1, 5))
    story.append(Paragraph(inline("Editable source: `lane2.svg`. All results remain **[pcc:unverified]**."), style["body"]))
    document = SimpleDocTemplate(
        str(PDF), pagesize=A4, rightMargin=36, leftMargin=36, topMargin=36, bottomMargin=34,
        title="Lane 2 GAG balanced cone retained comparison", author="Anonymous",
        subject="Censored prime-field presentation comparison and accounting audit",
        creator="lane2 render_report.py",
    )
    document.build(story, onFirstPage=footer, onLaterPages=footer)
    return len(PdfReader(str(PDF)).pages)


def main() -> None:
    analysis_run = subprocess.run(
        [sys.executable, str(ROOT / "analyze_outputs.py")], check=True, capture_output=True, text=True
    )
    analysis = json.loads(lzma.decompress(ANALYSIS.read_bytes()))
    make_svg(analysis)
    pages = make_pdf()
    reader = PdfReader(str(PDF))
    extracted = "\n".join(page.extract_text() or "" for page in reader.pages)
    markers = [
        "CENSORED_PARTIAL", "UNCHARGED_GROUP_REPLAY", "0.636277",
        "288", "459,762", "no-generic-refutation-trace", "[pcc:unverified]",
    ]
    missing = [marker for marker in markers if marker not in extracted]
    if missing:
        raise RuntimeError(f"combined PDF is missing text markers: {missing}")
    root = ET.parse(SVG).getroot()
    counts = Counter(el.tag.rsplit("}", 1)[-1] for el in root.iter())
    if counts["text"] < 40 or counts["circle"] < 45 or counts["image"]:
        raise RuntimeError(f"SVG editability/raster check failed: {counts}")
    if pages < 6:
        raise RuntimeError(f"combined PDF unexpectedly short: {pages}")
    validation = {
        "schema": "prime-field-relation-lane2-validation/v1",
        "generated_utc": datetime.now(timezone.utc).isoformat(),
        "pcc": "unverified",
        "experiment_rerun_during_recovery": False,
        "commands": [
            "python3 research/prime_field_relation_execution_20261210/lanes/lane2/analyze_outputs.py",
            "python3 research/prime_field_relation_execution_20261210/lanes/lane2/render_report.py",
        ],
        "analysis_stdout_sha256": hashlib.sha256(analysis_run.stdout.encode()).hexdigest(),
        "analysis_validation": analysis["validation"],
        "source_accounting_audit": analysis["source_accounting_audit"],
        "smoke_totals": analysis["smoke"]["totals"],
        "full_totals": analysis["full"]["totals"],
        "coverage": {key: analysis["full"][key] for key in (
            "raw_files", "expected_main_raw_files", "cell_replicates_expected",
            "cell_replicates_touched", "cell_replicates_complete_six_arms",
            "cell_replicates_partial", "cell_replicates_untouched", "result_json_present",
            "summary_files_present", "cone_diagnostic_raw_present",
        )},
        "svg": {"sha256": sha256(SVG), "editable_element_counts": dict(sorted(counts.items())), "embedded_raster_images": counts["image"]},
        "pdf": {"sha256": sha256(PDF), "pages": pages, "required_text_markers": markers, "missing_text_markers": missing, "includes_report_and_svg": True},
        "artifact_sha256": {path.name: sha256(path) for path in (REPORT, ANALYSIS, COMPARISON, ROOT / "analyze_outputs.py", Path(__file__))},
        "historical_producer_test_record": {
            "source": ".resume/RESUME.md",
            "lane_tests": "8/8 reported before recovery; not rerun",
            "f4_fp_tests": "23/23 reported before recovery; not rerun",
            "strict_clippy": "33 pre-existing unrelated library lints reported; no clean-clippy claim",
        },
    }
    VALIDATION.write_text(json.dumps(validation, indent=2, sort_keys=True) + "\n")
    print(f"svg_sha256={sha256(SVG)}")
    print(f"pdf_sha256={sha256(PDF)}")
    print(f"pages={pages}")
    print(f"validation={VALIDATION}")


if __name__ == "__main__":
    main()
