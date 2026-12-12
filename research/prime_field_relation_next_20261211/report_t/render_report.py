#!/usr/bin/env python3
"""Render RPT Markdown and editable SVG into one combined PDF (glue only)."""
from __future__ import annotations

import hashlib
import html
import re
import subprocess
from pathlib import Path

from pypdf import PdfReader
from reportlab.lib import colors
from reportlab.lib.enums import TA_CENTER
from reportlab.lib.pagesizes import letter
from reportlab.lib.styles import ParagraphStyle, getSampleStyleSheet
from reportlab.lib.units import inch
from reportlab.pdfbase import pdfmetrics
from reportlab.pdfbase.ttfonts import TTFont
from reportlab.platypus import Image, PageBreak, Paragraph, Preformatted, SimpleDocTemplate, Spacer

ROOT = Path(__file__).resolve().parent
MARKDOWN = ROOT / "REPORT.md"
SVG = ROOT / "REPORT.svg"
PDF = ROOT / "REPORT.pdf"
PNG = Path("/tmp/opencode/lane3-rpt-visual.png")
JPG = Path("/tmp/opencode/lane3-rpt-visual.jpg")
FONT_DIR = Path("/usr/share/fonts/truetype/dejavu")
pdfmetrics.registerFont(TTFont("LaneSans", FONT_DIR / "DejaVuSans.ttf"))
pdfmetrics.registerFont(TTFont("LaneSansBold", FONT_DIR / "DejaVuSans-Bold.ttf"))
pdfmetrics.registerFont(TTFont("LaneMono", FONT_DIR / "DejaVuSansMono.ttf"))
LINK = re.compile(r"\[([^]]+)]\(([^)]+)\)")
CODE = re.compile(r"`([^`]+)`")


def inline(text: str) -> str:
    escaped = html.escape(text, quote=True)
    escaped = LINK.sub(
        lambda m: f'<link href="{m.group(2)}" color="#1d4ed8">{m.group(1)}</link>',
        escaped,
    )
    return CODE.sub(lambda m: f'<font name="LaneMono">{m.group(1)}</font>', escaped)


def footer(canvas, document) -> None:
    canvas.saveState()
    canvas.setFont("LaneSans", 8)
    canvas.setFillColor(colors.HexColor("#64748b"))
    canvas.drawString(42, 24, "Lane 3 RPT · [pcc:unverified]")
    canvas.drawRightString(letter[0] - 42, 24, f"Page {document.page}")
    canvas.restoreState()


def styles():
    base = getSampleStyleSheet()
    return {
        "title": ParagraphStyle("LaneTitle", parent=base["Title"], fontName="LaneSansBold", fontSize=18, leading=23, textColor=colors.HexColor("#0f172a"), spaceAfter=12),
        "h2": ParagraphStyle("LaneH2", parent=base["Heading2"], fontName="LaneSansBold", fontSize=13, leading=17, textColor=colors.HexColor("#1e3a8a"), spaceBefore=10, spaceAfter=6),
        "h3": ParagraphStyle("LaneH3", parent=base["Heading3"], fontName="LaneSansBold", fontSize=11, leading=14, textColor=colors.HexColor("#334155"), spaceBefore=8, spaceAfter=4),
        "body": ParagraphStyle("LaneBody", parent=base["BodyText"], fontName="LaneSans", fontSize=8.8, leading=12.4, spaceAfter=5),
        "bullet": ParagraphStyle("LaneBullet", parent=base["BodyText"], fontName="LaneSans", fontSize=8.8, leading=12.4, leftIndent=14, firstLineIndent=-8, spaceAfter=3),
        "code": ParagraphStyle("LaneCode", parent=base["Code"], fontName="LaneMono", fontSize=7.0, leading=9.0, leftIndent=8, rightIndent=8, backColor=colors.HexColor("#f1f5f9"), borderPadding=6, spaceBefore=4, spaceAfter=7),
        "figure": ParagraphStyle("LaneFigure", parent=base["Title"], fontName="LaneSansBold", fontSize=16, leading=20, alignment=TA_CENTER, spaceAfter=12),
    }


def markdown_story(text: str, style) -> list:
    story = []
    paragraph: list[str] = []
    code_lines: list[str] = []
    table_lines: list[str] = []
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
            continue
        if line.startswith("### "):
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
            story.append(Paragraph(inline("Combined visual: REPORT.svg"), style["body"]))
        else:
            paragraph.append(line.strip())
    flush_paragraph()
    flush_table()
    if code_lines:
        story.append(Preformatted("\n".join(code_lines), style["code"]))
    return story


def main() -> None:
    subprocess.run(["rsvg-convert", "--format=png", "--output", str(PNG), "--width", "350", "--height", "245", str(SVG)], check=True)
    from PIL import Image as PILImage
    with PILImage.open(PNG) as source:
        source.convert("RGB").save(JPG, format="JPEG", quality=22, optimize=True, progressive=False)
    style = styles()
    story = markdown_story(MARKDOWN.read_text(), style)
    story.append(PageBreak())
    story.append(Paragraph("RPT exactness and charged-cost boundary", style["figure"]))
    story.append(Image(str(JPG), width=7.5 * inch, height=5.25 * inch))
    story.append(Spacer(1, 8))
    story.append(Paragraph(inline("Editable source: REPORT.svg. Exact selectors and replay pass; row-wise RPT remains Õ(n²), not o(n²). [pcc:unverified]"), style["body"]))
    document = SimpleDocTemplate(
        str(PDF), pagesize=letter, rightMargin=42, leftMargin=42, topMargin=40, bottomMargin=38,
        title="Lane 3 cross-cell resultant/product-tree Report_T",
        author="Anonymous",
        subject="Exact selectors and translated replay with negative subquadratic cost",
    )
    document.build(story, onFirstPage=footer, onLaterPages=footer)
    reader = PdfReader(str(PDF))
    extracted = "\n".join(page.extract_text() or "" for page in reader.pages)
    if len(reader.pages) < 5 or "NEGATIVE_COST_RPT_EXACT_OUTPUTS" not in extracted:
        raise RuntimeError("combined PDF verification failed")
    print(f"pages={len(reader.pages)}")
    print(f"pdf_sha256={hashlib.sha256(PDF.read_bytes()).hexdigest()}")


if __name__ == "__main__":
    main()
