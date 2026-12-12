#!/usr/bin/env python3
"""Render the source-linked Markdown review and SVG map to REPORT.pdf.

Document-generation glue only: this performs no curve arithmetic, research
measurement, or claim validation. Requires reportlab and svglib.
"""
from __future__ import annotations

import html
import re
from pathlib import Path

from reportlab.lib import colors
from reportlab.lib.enums import TA_CENTER
from reportlab.lib.pagesizes import A4
from reportlab.lib.styles import ParagraphStyle, getSampleStyleSheet
from reportlab.lib.units import mm
from reportlab.pdfbase import pdfmetrics
from reportlab.pdfbase.ttfonts import TTFont
from reportlab.platypus import (
    BaseDocTemplate,
    Frame,
    PageBreak,
    PageTemplate,
    Paragraph,
    Preformatted,
    Spacer,
    Table,
    TableStyle,
)
from svglib.svglib import svg2rlg

ROOT = Path(__file__).resolve().parent
OUT = ROOT / "REPORT.pdf"
PAGE_W, PAGE_H = A4
MARGIN = 14 * mm
CONTENT_W = PAGE_W - 2 * MARGIN

pdfmetrics.registerFont(TTFont("DejaVu", "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf"))
# Keep the rendered report under the 64 KiB small-report artifact threshold.
# Heading size/color and code backgrounds preserve structure without embedding
# two additional font subsets; the report body and map are unchanged.
pdfmetrics.registerFontFamily("DejaVu", normal="DejaVu", bold="DejaVu", italic="DejaVu", boldItalic="DejaVu")

styles = getSampleStyleSheet()
BASE = ParagraphStyle(
    "Base",
    parent=styles["BodyText"],
    fontName="DejaVu",
    fontSize=8.6,
    leading=12,
    spaceAfter=5,
    textColor=colors.HexColor("#172033"),
)
H1 = ParagraphStyle("H1", parent=BASE, fontName="DejaVu", fontSize=18, leading=22, spaceBefore=5, spaceAfter=10, keepWithNext=True)
H2 = ParagraphStyle("H2", parent=BASE, fontName="DejaVu", fontSize=13, leading=16, spaceBefore=10, spaceAfter=6, keepWithNext=True, textColor=colors.HexColor("#123d68"))
H3 = ParagraphStyle("H3", parent=BASE, fontName="DejaVu", fontSize=10.5, leading=14, spaceBefore=8, spaceAfter=5, keepWithNext=True, textColor=colors.HexColor("#155e75"))
SMALL = ParagraphStyle("Small", parent=BASE, fontSize=7.2, leading=9.2, spaceAfter=2)
CAPTION = ParagraphStyle("Caption", parent=SMALL, alignment=TA_CENTER, textColor=colors.HexColor("#475569"), spaceBefore=5, spaceAfter=5)
CODE = ParagraphStyle("Code", parent=BASE, fontName="DejaVu", fontSize=7.2, leading=9, backColor=colors.HexColor("#f1f5f9"), leftIndent=5, rightIndent=5, borderPadding=5)
QUOTE = ParagraphStyle("Quote", parent=BASE, leftIndent=12, borderColor=colors.HexColor("#94a3b8"), borderWidth=1, borderPadding=6, backColor=colors.HexColor("#f8fafc"))


def inline(text: str) -> str:
    """Small, deterministic Markdown-to-ReportLab inline converter."""
    text = text.strip()
    # The PDF uses Unicode mathematics rather than pretending to be a TeX
    # engine. Keep ^ and _ forms explicit and readable.
    replacements = {
        r"\widetilde\Omega": "Ω̃",
        r"\widetilde O": "Õ",
        r"\widetilde{O}": "Õ",
        r"\approx": "≈",
        r"\ll": "≪",
        r"\geq": "≥",
        r"\leq": "≤",
        r"\ge": "≥",
        r"\le": "≤",
        r"\ne": "≠",
        r"\in": "∈",
        r"\times": "×",
        r"\Omega": "Ω",
        r"\Theta": "Θ",
        r"\theta": "θ",
        r"\epsilon": "ε",
        r"\sum": "∑",
        r"\sqrt": "√",
        r"\langle": "⟨",
        r"\rangle": "⟩",
        r"\parallel": "∥",
        r"\sim": "∼",
        r"\mathbb F": "F",
        r"\mathbb{Q}": "Q",
        r"\mathbb{Z}": "Z",
        r"\log": "log",
        r"\qquad": "; ",
        r"\quad": " ",
        r"\(": "",
        r"\)": "",
        r"\[": "",
        r"\]": "",
        r"\{": "{",
        r"\}": "}",
        r"\,": " ",
    }
    for source, target in replacements.items():
        text = text.replace(source, target)
    escaped = html.escape(text, quote=False)
    escaped = re.sub(r"`([^`]+)`", r'<font name="DejaVu" color="#7c2d12">\1</font>', escaped)
    escaped = re.sub(r"\*\*([^*]+)\*\*", r"<b>\1</b>", escaped)
    escaped = re.sub(r"(?<!\*)\*([^*]+)\*(?!\*)", r"<i>\1</i>", escaped)
    escaped = re.sub(r"\[([^\]]+)\]\(([^)]+)\)", r'<link href="\2" color="#1d4ed8">\1</link>', escaped)
    return escaped


def table_flow(rows: list[list[str]]) -> Table:
    ncols = len(rows[0])
    if ncols == 4:
        widths = [0.23 * CONTENT_W, 0.16 * CONTENT_W, 0.40 * CONTENT_W, 0.21 * CONTENT_W]
    elif ncols == 5:
        widths = [0.07 * CONTENT_W, 0.18 * CONTENT_W, 0.27 * CONTENT_W, 0.31 * CONTENT_W, 0.17 * CONTENT_W]
    else:
        widths = [CONTENT_W / ncols] * ncols
    data = []
    for ridx, row in enumerate(rows):
        style = ParagraphStyle(
            f"Cell{ridx}",
            parent=SMALL,
            fontName="DejaVu",
            textColor=colors.white if ridx == 0 else colors.HexColor("#172033"),
        )
        data.append([Paragraph(inline(cell), style) for cell in row])
    result = Table(data, colWidths=widths, repeatRows=1, hAlign="LEFT", splitByRow=1)
    result.setStyle(TableStyle([
        ("BACKGROUND", (0, 0), (-1, 0), colors.HexColor("#1e496f")),
        ("GRID", (0, 0), (-1, -1), 0.35, colors.HexColor("#94a3b8")),
        ("VALIGN", (0, 0), (-1, -1), "TOP"),
        ("LEFTPADDING", (0, 0), (-1, -1), 3),
        ("RIGHTPADDING", (0, 0), (-1, -1), 3),
        ("TOPPADDING", (0, 0), (-1, -1), 3),
        ("BOTTOMPADDING", (0, 0), (-1, -1), 3),
        ("ROWBACKGROUNDS", (0, 1), (-1, -1), [colors.white, colors.HexColor("#f1f5f9")]),
    ]))
    return result


def markdown_flow(path: Path) -> list:
    lines = path.read_text(encoding="utf-8").splitlines()
    flow: list = []
    i = 0
    while i < len(lines):
        line = lines[i]
        if not line.strip():
            i += 1
            continue
        if line.startswith("```"):
            i += 1
            code = []
            while i < len(lines) and not lines[i].startswith("```"):
                code.append(lines[i])
                i += 1
            i += 1
            flow.append(Preformatted("\n".join(code), CODE))
            flow.append(Spacer(1, 4))
            continue
        if line.startswith("|"):
            raw = []
            while i < len(lines) and lines[i].startswith("|"):
                raw.append(lines[i])
                i += 1
            rows = []
            for ridx, item in enumerate(raw):
                cells = [cell.strip() for cell in item.strip().strip("|").split("|")]
                if ridx == 1 and all(re.fullmatch(r":?-{3,}:?", cell or "---") for cell in cells):
                    continue
                rows.append(cells)
            if rows and all(len(row) == len(rows[0]) for row in rows):
                flow.append(table_flow(rows))
                flow.append(Spacer(1, 6))
            else:
                flow.append(Preformatted("\n".join(raw), CODE))
            continue
        heading = re.match(r"^(#{1,3})\s+(.*)", line)
        if heading:
            level = len(heading.group(1))
            flow.append(Paragraph(inline(heading.group(2)), {1: H1, 2: H2, 3: H3}[level]))
            i += 1
            continue
        if line.startswith(">"):
            quote = []
            while i < len(lines) and lines[i].startswith(">"):
                quote.append(lines[i].lstrip("> "))
                i += 1
            flow.append(Paragraph(inline(" ".join(quote)), QUOTE))
            continue
        item = re.match(r"^\s*(?:[-*]|\d+\.)\s+(.*)", line)
        if item:
            bullet = "•" if not re.match(r"^\s*\d+\.", line) else line.strip().split()[0]
            flow.append(Paragraph(inline(item.group(1)), BASE, bulletText=bullet))
            i += 1
            continue
        para = [line.strip()]
        i += 1
        while i < len(lines):
            nxt = lines[i]
            if not nxt.strip() or nxt.startswith(("#", "|", "```", ">")) or re.match(r"^\s*(?:[-*]|\d+\.)\s+", nxt):
                break
            para.append(nxt.strip())
            i += 1
        joined = " ".join(para).replace("\\[", "").replace("\\]", "")
        flow.append(Paragraph(inline(joined), BASE))
    return flow


def footer(canvas, doc):
    canvas.saveState()
    canvas.setFont("DejaVu", 7)
    canvas.setFillColor(colors.HexColor("#64748b"))
    canvas.drawString(MARGIN, 7 * mm, "Prime-field PDP relation-finding leads · source review · 2026-12-10")
    canvas.drawRightString(PAGE_W - MARGIN, 7 * mm, f"page {doc.page}")
    canvas.restoreState()


def build() -> None:
    doc = BaseDocTemplate(
        str(OUT),
        pagesize=A4,
        leftMargin=MARGIN,
        rightMargin=MARGIN,
        topMargin=12 * mm,
        bottomMargin=13 * mm,
        title="Prime-field PDP relation-finding lead assessment",
        author="Isogeny Labs source review",
        subject="Point-decomposition relation-finding lead dispositions, discriminating experiments and kill criteria",
    )
    frame = Frame(doc.leftMargin, doc.bottomMargin, doc.width, doc.height, id="main")
    doc.addPageTemplates([PageTemplate(id="report", frames=[frame], onPage=footer)])
    story = markdown_flow(ROOT / "REPORT.md")
    story.append(PageBreak())
    story.append(Paragraph("Lead-route map", H1))
    drawing = svg2rlg(str(ROOT / "LEAD_MAP.svg"))
    scale = min(doc.width / drawing.width, 150 * mm / drawing.height)
    drawing.width *= scale
    drawing.height *= scale
    drawing.scale(scale, scale)
    story.append(drawing)
    story.append(Paragraph("Conceptual route map. Labels identify claim boundaries and missing bridges; this is not a measured performance comparison.", CAPTION))
    doc.build(story)


if __name__ == "__main__":
    build()
    print(OUT)
