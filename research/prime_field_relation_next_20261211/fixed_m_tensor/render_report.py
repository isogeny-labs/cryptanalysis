#!/usr/bin/env python3
"""Render the fixed-m tensor successor's Markdown report and SVG into one PDF.

Non-mathematical presentation glue only. Requires reportlab and rsvg-convert.
"""
from __future__ import annotations

import html
import re
import subprocess
from pathlib import Path

from reportlab.lib import colors
from reportlab.lib.enums import TA_CENTER
from reportlab.lib.pagesizes import A4
from reportlab.lib.styles import ParagraphStyle, getSampleStyleSheet
from reportlab.lib.units import inch, mm
from reportlab.platypus import (
    Image,
    PageBreak,
    Paragraph,
    Preformatted,
    SimpleDocTemplate,
    Spacer,
    Table,
    TableStyle,
)

ROOT = Path(__file__).resolve().parent
REPORT = ROOT / "REPORT.md"
SVG = ROOT / "REPORT.svg"
PDF = ROOT / "REPORT.pdf"
PNG = Path("/tmp/opencode/fixed-m-tensor-report-diagram.png")
JPG = Path("/tmp/opencode/fixed-m-tensor-report-diagram.jpg")

styles = getSampleStyleSheet()
BODY = ParagraphStyle(
    "LaneBody", parent=styles["BodyText"], fontName="Helvetica", fontSize=9.2,
    leading=12.2, spaceAfter=5, textColor=colors.HexColor("#1e293b"),
)
SMALL = ParagraphStyle(
    "LaneSmall", parent=BODY, fontSize=7.4, leading=9.4, spaceAfter=2,
)
CAPTION = ParagraphStyle(
    "LaneCaption", parent=BODY, fontSize=8, leading=10, alignment=TA_CENTER,
    textColor=colors.HexColor("#475569"), spaceBefore=4, spaceAfter=8,
)
H1 = ParagraphStyle(
    "LaneH1", parent=styles["Heading1"], fontName="Helvetica-Bold", fontSize=18,
    leading=22, textColor=colors.HexColor("#0f172a"), spaceAfter=10,
)
H2 = ParagraphStyle(
    "LaneH2", parent=styles["Heading2"], fontName="Helvetica-Bold", fontSize=13,
    leading=16, textColor=colors.HexColor("#1d4ed8"), spaceBefore=10, spaceAfter=6,
)
H3 = ParagraphStyle(
    "LaneH3", parent=styles["Heading3"], fontName="Helvetica-Bold", fontSize=10.5,
    leading=13, textColor=colors.HexColor("#0f766e"), spaceBefore=7, spaceAfter=4,
)
CODE = ParagraphStyle(
    "LaneCode", parent=BODY, fontName="Courier", fontSize=7.2, leading=9,
    leftIndent=8, rightIndent=8, backColor=colors.HexColor("#f1f5f9"),
)


def inline(text: str) -> str:
    """Small, safe Markdown-inline renderer for this report's known syntax."""
    escaped = html.escape(text, quote=False)
    escaped = re.sub(
        r"\[([^]]+)\]\((https?://[^)]+)\)",
        r'<link href="\2" color="#1d4ed8">\1</link>',
        escaped,
    )
    escaped = re.sub(r"\*\*([^*]+)\*\*", r"<b>\1</b>", escaped)
    escaped = re.sub(r"`([^`]+)`", r'<font name="Courier">\1</font>', escaped)
    return escaped


def table_flow(rows: list[str]) -> Table:
    parsed = []
    for row in rows:
        cells = [c.strip() for c in row.strip().strip("|").split("|")]
        if all(re.fullmatch(r":?-{3,}:?", c.replace(" ", "")) for c in cells):
            continue
        parsed.append([Paragraph(inline(c), SMALL) for c in cells])
    ncols = max(len(r) for r in parsed)
    for row in parsed:
        row.extend([Paragraph("", SMALL)] * (ncols - len(row)))
    widths = {
        2: [0.28, 0.72],
        3: [0.22, 0.39, 0.39],
        4: [0.18, 0.25, 0.28, 0.29],
        5: [0.15, 0.21, 0.23, 0.25, 0.16],
    }.get(ncols, [1 / ncols] * ncols)
    available = A4[0] - 36 * mm
    table = Table(parsed, colWidths=[available * w for w in widths], repeatRows=1)
    table.setStyle(TableStyle([
        ("BACKGROUND", (0, 0), (-1, 0), colors.HexColor("#dbeafe")),
        ("TEXTCOLOR", (0, 0), (-1, 0), colors.HexColor("#0f172a")),
        ("GRID", (0, 0), (-1, -1), 0.35, colors.HexColor("#94a3b8")),
        ("VALIGN", (0, 0), (-1, -1), "TOP"),
        ("LEFTPADDING", (0, 0), (-1, -1), 3),
        ("RIGHTPADDING", (0, 0), (-1, -1), 3),
        ("TOPPADDING", (0, 0), (-1, -1), 3),
        ("BOTTOMPADDING", (0, 0), (-1, -1), 3),
        ("ROWBACKGROUNDS", (0, 1), (-1, -1), [colors.white, colors.HexColor("#f8fafc")]),
    ]))
    return table


def footer(canvas, doc):
    canvas.saveState()
    canvas.setStrokeColor(colors.HexColor("#cbd5e1"))
    canvas.line(18 * mm, 14 * mm, A4[0] - 18 * mm, 14 * mm)
    canvas.setFont("Helvetica", 7)
    canvas.setFillColor(colors.HexColor("#64748b"))
    canvas.drawString(18 * mm, 9 * mm, "Fixed-m tensor successor · [pcc:unverified]")
    canvas.drawRightString(A4[0] - 18 * mm, 9 * mm, f"page {doc.page}")
    canvas.restoreState()


def build_story(lines: list[str]) -> list:
    story = []
    i = 0
    inserted_diagram = False
    while i < len(lines):
        line = lines[i].rstrip()
        if line.startswith("## 1.") and not inserted_diagram:
            story.append(PageBreak())
            story.append(Paragraph("Proof and execution boundary", H2))
            story.append(Image(str(JPG), width=6.80 * inch, height=4.37 * inch))
            story.append(Paragraph(
                "Figure 1. Checked conditional bridges and the forced native cell remain distinct from the open analytic, source-admission and sparse-cost obligations.",
                CAPTION,
            ))
            story.append(PageBreak())
            inserted_diagram = True
        if not line.strip():
            story.append(Spacer(1, 2))
            i += 1
            continue
        if line.startswith("|"):
            rows = []
            while i < len(lines) and lines[i].startswith("|"):
                rows.append(lines[i].rstrip())
                i += 1
            story.append(table_flow(rows))
            story.append(Spacer(1, 6))
            continue
        if line.startswith("```"):
            code = []
            i += 1
            while i < len(lines) and not lines[i].startswith("```"):
                code.append(lines[i].rstrip("\n"))
                i += 1
            i += 1
            story.append(Preformatted("\n".join(code), CODE))
            story.append(Spacer(1, 5))
            continue
        if line.startswith("### "):
            story.append(Paragraph(inline(line[4:]), H3))
        elif line.startswith("## "):
            story.append(Paragraph(inline(line[3:]), H2))
        elif line.startswith("# "):
            story.append(Paragraph(inline(line[2:]), H1))
        elif re.match(r"^\d+\. ", line):
            story.append(Paragraph(inline(line), ParagraphStyle("Number", parent=BODY, leftIndent=12, firstLineIndent=-12)))
        elif line.startswith("- "):
            story.append(Paragraph(inline("• " + line[2:]), ParagraphStyle("Bullet", parent=BODY, leftIndent=12, firstLineIndent=-9)))
        else:
            paragraph = [line]
            while i + 1 < len(lines):
                nxt = lines[i + 1].rstrip()
                if not nxt.strip() or nxt.startswith(("#", "|", "```", "- ")) or re.match(r"^\d+\. ", nxt):
                    break
                paragraph.append(nxt)
                i += 1
            story.append(Paragraph(inline(" ".join(paragraph)), BODY))
        i += 1
    return story


def main() -> None:
    if "PENDING_" in REPORT.read_text():
        raise SystemExit("REPORT.md still contains PENDING markers; resolve rebuild/artifact outcomes first")
    subprocess.run(["rsvg-convert", "-w", "650", "-h", "418", str(SVG), "-o", str(PNG)], check=True)
    from PIL import Image as PILImage
    with PILImage.open(PNG) as source:
        source.convert("RGB").save(JPG, format="JPEG", quality=30, optimize=True, progressive=False)
    doc = SimpleDocTemplate(
        str(PDF), pagesize=A4,
        leftMargin=18 * mm, rightMargin=18 * mm,
        topMargin=16 * mm, bottomMargin=18 * mm,
        title="Fixed-m tensor successor — formal bridges and forced native-source cell",
        author="Prime-field relation successor",
        subject="Proof map, conditional bridges, forced native-source accounting and obstructions",
    )
    doc.build(build_story(REPORT.read_text().splitlines()), onFirstPage=footer, onLaterPages=footer)
    print(PDF)


if __name__ == "__main__":
    main()
