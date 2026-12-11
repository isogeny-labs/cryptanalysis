#!/usr/bin/env python3
"""Build the combined lane-7 Markdown report and editable-SVG visual as one PDF.

This is presentation glue only: it performs no curve arithmetic or experiment logic.
"""
from __future__ import annotations

import re
from pathlib import Path
from xml.sax.saxutils import escape

from reportlab.lib import colors
from reportlab.lib.enums import TA_CENTER
from reportlab.lib.pagesizes import letter
from reportlab.lib.styles import ParagraphStyle, getSampleStyleSheet
from reportlab.lib.units import inch
from reportlab.platypus import (
    PageBreak,
    Paragraph,
    SimpleDocTemplate,
    Spacer,
    Table,
    TableStyle,
)
from svglib.svglib import svg2rlg

HERE = Path(__file__).resolve().parent
MARKDOWN = HERE / "REPORT.md"
SVG = HERE / "lane7.svg"
OUTPUT = HERE / "REPORT.pdf"

PAGE_WIDTH, PAGE_HEIGHT = letter
LEFT = RIGHT = 0.48 * inch
TOP = 0.48 * inch
BOTTOM = 0.50 * inch
AVAILABLE_WIDTH = PAGE_WIDTH - LEFT - RIGHT
AVAILABLE_HEIGHT = PAGE_HEIGHT - TOP - BOTTOM

styles = getSampleStyleSheet()
styles.add(ParagraphStyle(
    name="LaneTitle", parent=styles["Title"], fontName="Helvetica-Bold",
    fontSize=17, leading=21, spaceAfter=10, textColor=colors.HexColor("#0f172a"),
))
styles.add(ParagraphStyle(
    name="LaneH2", parent=styles["Heading2"], fontName="Helvetica-Bold",
    fontSize=12.5, leading=15, spaceBefore=9, spaceAfter=5,
    textColor=colors.HexColor("#1e3a8a"), keepWithNext=True,
))
styles.add(ParagraphStyle(
    name="LaneH3", parent=styles["Heading3"], fontName="Helvetica-Bold",
    fontSize=10.5, leading=13, spaceBefore=7, spaceAfter=4,
    textColor=colors.HexColor("#334155"), keepWithNext=True,
))
styles.add(ParagraphStyle(
    name="LaneH4", parent=styles["Heading4"], fontName="Helvetica-Bold",
    fontSize=9.2, leading=11.5, spaceBefore=6, spaceAfter=3,
    textColor=colors.HexColor("#475569"), keepWithNext=True,
))
styles.add(ParagraphStyle(
    name="LaneBody", parent=styles["BodyText"], fontName="Helvetica",
    fontSize=8.4, leading=11.2, spaceAfter=4, splitLongWords=True,
    textColor=colors.HexColor("#1e293b"),
))
styles.add(ParagraphStyle(
    name="LaneBullet", parent=styles["LaneBody"], leftIndent=13,
    firstLineIndent=0, bulletIndent=2, spaceAfter=2.5,
))
styles.add(ParagraphStyle(
    name="LaneCell", parent=styles["LaneBody"], fontSize=6.7,
    leading=8.3, spaceAfter=0, splitLongWords=True,
))
styles.add(ParagraphStyle(
    name="LaneCellHead", parent=styles["LaneCell"], fontName="Helvetica-Bold",
    textColor=colors.white,
))
styles.add(ParagraphStyle(
    name="LaneVisualTitle", parent=styles["LaneH2"], alignment=TA_CENTER,
))


def inline_markup(text: str) -> str:
    """Convert the small Markdown subset used by REPORT.md to ReportLab markup."""
    value = escape(text.strip())
    value = re.sub(
        r"\[([^\]]+)\]\(([^)]+)\)",
        lambda m: f'<link href="{m.group(2)}" color="#1d4ed8">{m.group(1)}</link>',
        value,
    )
    value = re.sub(r"`([^`]+)`", r'<font name="Courier" size="7.2">\1</font>', value)
    value = re.sub(r"\*\*([^*]+)\*\*", r"<b>\1</b>", value)
    value = re.sub(r"(?<!\w)\*([^*]+)\*(?!\w)", r"<i>\1</i>", value)
    return value


def paragraph(text: str, style: str = "LaneBody", bullet: str | None = None) -> Paragraph:
    return Paragraph(inline_markup(text), styles[style], bulletText=bullet)


def table_from_lines(lines: list[str]) -> Table:
    rows: list[list[str]] = []
    for line in lines:
        cells = [cell.strip() for cell in line.strip().strip("|").split("|")]
        if all(re.fullmatch(r":?-{3,}:?", cell.replace(" ", "")) for cell in cells):
            continue
        rows.append(cells)
    width = max(len(row) for row in rows)
    rows = [row + [""] * (width - len(row)) for row in rows]
    cooked = []
    for row_index, row in enumerate(rows):
        style = "LaneCellHead" if row_index == 0 else "LaneCell"
        cooked.append([paragraph(cell, style) for cell in row])
    if width == 2:
        col_widths = [AVAILABLE_WIDTH * 0.28, AVAILABLE_WIDTH * 0.72]
    elif width == 3:
        col_widths = [AVAILABLE_WIDTH * 0.28, AVAILABLE_WIDTH * 0.36, AVAILABLE_WIDTH * 0.36]
    elif width == 4:
        col_widths = [AVAILABLE_WIDTH * 0.34, AVAILABLE_WIDTH * 0.25,
                      AVAILABLE_WIDTH * 0.25, AVAILABLE_WIDTH * 0.16]
    elif width == 5:
        col_widths = [AVAILABLE_WIDTH * 0.34] + [AVAILABLE_WIDTH * 0.165] * 4
    else:
        col_widths = [AVAILABLE_WIDTH / width] * width
    table = Table(cooked, colWidths=col_widths, repeatRows=1, hAlign="LEFT")
    table.setStyle(TableStyle([
        ("BACKGROUND", (0, 0), (-1, 0), colors.HexColor("#334155")),
        ("TEXTCOLOR", (0, 0), (-1, 0), colors.white),
        ("BACKGROUND", (0, 1), (-1, -1), colors.HexColor("#f8fafc")),
        ("ROWBACKGROUNDS", (0, 1), (-1, -1), [colors.HexColor("#f8fafc"), colors.HexColor("#eef2ff")]),
        ("GRID", (0, 0), (-1, -1), 0.35, colors.HexColor("#cbd5e1")),
        ("VALIGN", (0, 0), (-1, -1), "TOP"),
        ("LEFTPADDING", (0, 0), (-1, -1), 3),
        ("RIGHTPADDING", (0, 0), (-1, -1), 3),
        ("TOPPADDING", (0, 0), (-1, -1), 3),
        ("BOTTOMPADDING", (0, 0), (-1, -1), 3),
    ]))
    return table


def markdown_story(text: str) -> list:
    lines = text.splitlines()
    story: list = []
    paragraph_lines: list[str] = []
    index = 0

    def flush_paragraph() -> None:
        nonlocal paragraph_lines
        if paragraph_lines:
            story.append(paragraph(" ".join(part.strip() for part in paragraph_lines)))
            paragraph_lines = []

    while index < len(lines):
        line = lines[index]
        stripped = line.strip()
        if stripped.startswith("|"):
            flush_paragraph()
            table_lines = []
            while index < len(lines) and lines[index].strip().startswith("|"):
                table_lines.append(lines[index])
                index += 1
            story.append(table_from_lines(table_lines))
            story.append(Spacer(1, 5))
            continue
        if not stripped:
            flush_paragraph()
            index += 1
            continue
        heading = re.match(r"^(#{1,4})\s+(.*)$", stripped)
        if heading:
            flush_paragraph()
            level = len(heading.group(1))
            style = {1: "LaneTitle", 2: "LaneH2", 3: "LaneH3", 4: "LaneH4"}[level]
            story.append(paragraph(heading.group(2), style))
            index += 1
            continue
        bullet = re.match(r"^[-*]\s+(.*)$", stripped)
        if bullet:
            flush_paragraph()
            story.append(paragraph(bullet.group(1), "LaneBullet", bullet="•"))
            index += 1
            continue
        numbered = re.match(r"^(\d+)[.)]\s+(.*)$", stripped)
        if numbered:
            flush_paragraph()
            story.append(paragraph(numbered.group(2), "LaneBullet", bullet=f"{numbered.group(1)}."))
            index += 1
            continue
        paragraph_lines.append(stripped)
        index += 1
    flush_paragraph()
    return story


def footer(canvas, doc) -> None:
    canvas.saveState()
    canvas.setStrokeColor(colors.HexColor("#cbd5e1"))
    canvas.setLineWidth(0.4)
    canvas.line(LEFT, 0.36 * inch, PAGE_WIDTH - RIGHT, 0.36 * inch)
    canvas.setFont("Helvetica", 7)
    canvas.setFillColor(colors.HexColor("#64748b"))
    canvas.drawString(LEFT, 0.22 * inch, "Lane 7 · bounded archival finding · no PCC claim")
    canvas.drawRightString(PAGE_WIDTH - RIGHT, 0.22 * inch, f"Page {doc.page}")
    canvas.restoreState()


def build() -> None:
    doc = SimpleDocTemplate(
        str(OUTPUT), pagesize=letter,
        leftMargin=LEFT, rightMargin=RIGHT, topMargin=TOP, bottomMargin=BOTTOM,
        title="Lane 7 — Isogeny-transported relation production",
        author="Anonymous",
        subject="Bounded archival source-native gate review and closed transport decision",
        creator="lane7/build_report.py",
    )
    story = markdown_story(MARKDOWN.read_text(encoding="utf-8"))
    story.append(PageBreak())
    story.append(paragraph("Visual summary — why the transport panel stops", "LaneVisualTitle"))
    story.append(Spacer(1, 8))
    drawing = svg2rlg(str(SVG))
    if drawing is None:
        raise RuntimeError(f"Could not parse {SVG}")
    scale = min(AVAILABLE_WIDTH / drawing.width, (AVAILABLE_HEIGHT - 45) / drawing.height)
    drawing.width *= scale
    drawing.height *= scale
    drawing.scale(scale, scale)
    drawing.hAlign = "CENTER"
    story.append(drawing)
    story.append(Spacer(1, 8))
    story.append(paragraph(
        "The editable source is lane7.svg. The diagram distinguishes measured source-native wins, "
        "composite-order alternatives, the closed gate, and prior transport conservation. It does "
        "not depict a new experiment or a universal nonexistence result.",
        "LaneBody",
    ))
    doc.build(story, onFirstPage=footer, onLaterPages=footer)


if __name__ == "__main__":
    build()
