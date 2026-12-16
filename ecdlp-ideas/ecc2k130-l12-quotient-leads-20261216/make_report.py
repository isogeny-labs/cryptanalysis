#!/usr/bin/env python3
"""Render the proposal report and its SVG diagram; presentation glue only."""

from pathlib import Path
import html
import re

from reportlab.lib import colors
from reportlab.lib.enums import TA_CENTER
from reportlab.lib.fonts import addMapping
from reportlab.lib.pagesizes import A4
from reportlab.lib.styles import ParagraphStyle, getSampleStyleSheet
from reportlab.lib.units import mm
from reportlab.pdfbase import pdfmetrics
from reportlab.pdfbase.ttfonts import TTFont
from reportlab.platypus import (
    LongTable,
    PageBreak,
    Paragraph,
    SimpleDocTemplate,
    Spacer,
    TableStyle,
)
from svglib.svglib import svg2rlg

ROOT = Path(__file__).resolve().parent
SOURCE = ROOT / "REPORT.md"
DIAGRAM = ROOT / "pipeline.svg"
OUTPUT = ROOT / "REPORT.pdf"


def inline(text: str) -> str:
    """Translate the small inline-Markdown subset used by this report."""
    value = html.escape(text, quote=False)
    value = re.sub(
        r"\[([^]]+)\]\(([^)]+)\)",
        r'<link href="\2" color="#1d4ed8">\1</link>',
        value,
    )
    value = re.sub(r"\*\*([^*]+)\*\*", r"<b>\1</b>", value)
    value = re.sub(r"`([^`]+)`", r'<font name="DejaVuSansMono">\1</font>', value)
    return value


def footer(canvas, document):
    canvas.saveState()
    canvas.setFont("DejaVuSans", 7.5)
    canvas.setFillColor(colors.HexColor("#64748b"))
    canvas.drawString(18 * mm, 10 * mm, "Proposal-only review • PR #2963 baseline • no experiments")
    canvas.drawRightString(192 * mm, 10 * mm, f"Page {document.page}")
    canvas.restoreState()


def main():
    pdfmetrics.registerFont(TTFont("DejaVuSans", "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf"))
    pdfmetrics.registerFont(TTFont("DejaVuSans-Bold", "/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf"))
    pdfmetrics.registerFont(TTFont("DejaVuSans-Oblique", "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf"))
    pdfmetrics.registerFont(TTFont("DejaVuSansMono", "/usr/share/fonts/truetype/dejavu/DejaVuSansMono.ttf"))
    addMapping("DejaVuSans", 0, 0, "DejaVuSans")
    addMapping("DejaVuSans", 1, 0, "DejaVuSans-Bold")
    addMapping("DejaVuSans", 0, 1, "DejaVuSans-Oblique")

    styles = getSampleStyleSheet()
    body = ParagraphStyle(
        "ReportBody",
        parent=styles["BodyText"],
        fontName="DejaVuSans",
        fontSize=8.4,
        leading=12.2,
        spaceAfter=6,
        textColor=colors.HexColor("#172033"),
    )
    title = ParagraphStyle(
        "ReportTitle",
        parent=body,
        fontName="DejaVuSans-Bold",
        fontSize=21,
        leading=25,
        alignment=TA_CENTER,
        textColor=colors.HexColor("#0f172a"),
        spaceAfter=13,
    )
    h2 = ParagraphStyle(
        "ReportH2",
        parent=body,
        fontName="DejaVuSans-Bold",
        fontSize=13,
        leading=16,
        spaceBefore=10,
        spaceAfter=7,
        textColor=colors.HexColor("#17365d"),
        keepWithNext=True,
    )
    h3 = ParagraphStyle(
        "ReportH3",
        parent=body,
        fontName="DejaVuSans-Bold",
        fontSize=10.3,
        leading=13,
        spaceBefore=8,
        spaceAfter=5,
        textColor=colors.HexColor("#334155"),
        keepWithNext=True,
    )
    cell = ParagraphStyle("ReportCell", parent=body, fontSize=6.8, leading=9.2, spaceAfter=0)
    head_cell = ParagraphStyle(
        "ReportHeadCell",
        parent=cell,
        fontName="DejaVuSans-Bold",
        textColor=colors.white,
    )
    caption = ParagraphStyle(
        "ReportCaption",
        parent=body,
        fontSize=8,
        leading=10,
        alignment=TA_CENTER,
        textColor=colors.HexColor("#475569"),
        spaceBefore=4,
        spaceAfter=8,
    )

    story = []
    lines = SOURCE.read_text(encoding="utf-8").splitlines()
    paragraph_lines = []
    inserted_diagram = False
    index = 0

    def flush_paragraph():
        nonlocal inserted_diagram
        if not paragraph_lines:
            return
        text = " ".join(item.strip() for item in paragraph_lines).strip()
        paragraph_lines.clear()
        if text:
            story.append(Paragraph(inline(text), body))
            if not inserted_diagram:
                drawing = svg2rlg(str(DIAGRAM))
                available = 174 * mm
                scale = available / drawing.width
                drawing.width = available
                drawing.height = drawing.height * scale
                drawing.scale(scale, scale)
                story.append(Spacer(1, 4 * mm))
                story.append(drawing)
                story.append(Paragraph("Figure 1. Proposed dependency and lead ordering; no canonical graph data changed.", caption))
                story.append(PageBreak())
                inserted_diagram = True

    while index < len(lines):
        line = lines[index]
        if not line.strip():
            flush_paragraph()
            index += 1
            continue
        if line.startswith("| "):
            flush_paragraph()
            table_lines = []
            while index < len(lines) and lines[index].startswith("|"):
                table_lines.append(lines[index])
                index += 1
            rows = []
            for row_index, table_line in enumerate(table_lines):
                values = [part.strip() for part in table_line.strip().strip("|").split("|")]
                if row_index == 1 and all(re.fullmatch(r":?-{3,}:?", value) for value in values):
                    continue
                row_style = head_cell if not rows else cell
                rows.append([Paragraph(inline(value), row_style) for value in values])
            if rows:
                widths = {3: [37 * mm, 32 * mm, 105 * mm], 4: [12 * mm, 49 * mm, 60 * mm, 53 * mm]}
                table = LongTable(
                    rows,
                    colWidths=widths.get(len(rows[0]), [174 * mm / len(rows[0])] * len(rows[0])),
                    repeatRows=1,
                    hAlign="LEFT",
                )
                table.setStyle(TableStyle([
                    ("BACKGROUND", (0, 0), (-1, 0), colors.HexColor("#294c6d")),
                    ("VALIGN", (0, 0), (-1, -1), "TOP"),
                    ("GRID", (0, 0), (-1, -1), 0.35, colors.HexColor("#94a3b8")),
                    ("ROWBACKGROUNDS", (0, 1), (-1, -1), [colors.white, colors.HexColor("#f1f5f9")]),
                    ("LEFTPADDING", (0, 0), (-1, -1), 4),
                    ("RIGHTPADDING", (0, 0), (-1, -1), 4),
                    ("TOPPADDING", (0, 0), (-1, -1), 4),
                    ("BOTTOMPADDING", (0, 0), (-1, -1), 4),
                ]))
                story.append(table)
                story.append(Spacer(1, 4 * mm))
            continue
        if line.startswith("# "):
            flush_paragraph()
            story.append(Paragraph(inline(line[2:]), title))
        elif line.startswith("## "):
            flush_paragraph()
            story.append(Paragraph(inline(line[3:]), h2))
        elif line.startswith("### "):
            flush_paragraph()
            story.append(Paragraph(inline(line[4:]), h3))
        else:
            paragraph_lines.append(line)
        index += 1
    flush_paragraph()

    document = SimpleDocTemplate(
        str(OUTPUT),
        pagesize=A4,
        rightMargin=18 * mm,
        leftMargin=18 * mm,
        topMargin=16 * mm,
        bottomMargin=17 * mm,
        title="Build Quotient Controls Before Analytic Acceleration",
        author="Proposal-only research synthesis",
        subject="ECC2K-130 Zhang elliptic-net sphere-sum implementation leads",
    )
    document.build(story, onFirstPage=footer, onLaterPages=footer)
    print(f"Wrote {OUTPUT}")


if __name__ == "__main__":
    main()
