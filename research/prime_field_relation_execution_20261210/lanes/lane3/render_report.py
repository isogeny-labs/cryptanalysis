#!/usr/bin/env python3
"""Render lane 3 Markdown and editable SVG into one combined PDF (glue only)."""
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
from reportlab.platypus import (
    Image,
    PageBreak,
    Paragraph,
    Preformatted,
    SimpleDocTemplate,
    Spacer,
)

ROOT = Path(__file__).resolve().parent
MARKDOWN = ROOT / "REPORT.md"
SVG = ROOT / "lane3.svg"
PDF = ROOT / "REPORT.pdf"
PNG = Path("/tmp/opencode/lane3-visual.png")

FONT_DIR = Path("/usr/share/fonts/truetype/dejavu")
pdfmetrics.registerFont(TTFont("LaneSans", FONT_DIR / "DejaVuSans.ttf"))
pdfmetrics.registerFont(TTFont("LaneSansBold", FONT_DIR / "DejaVuSans-Bold.ttf"))
pdfmetrics.registerFont(TTFont("LaneMono", FONT_DIR / "DejaVuSansMono.ttf"))

LINK = re.compile(r"\[([^]]+)]\(([^)]+)\)")
CODE = re.compile(r"`([^`]+)`")


def inline(text: str) -> str:
    escaped = html.escape(text, quote=True)
    escaped = LINK.sub(
        lambda match: (
            f'<link href="{match.group(2)}" color="#1d4ed8">'
            f"{match.group(1)}</link>"
        ),
        escaped,
    )
    return CODE.sub(
        lambda match: f'<font name="LaneMono">{match.group(1)}</font>', escaped
    )


def footer(canvas, document) -> None:
    canvas.saveState()
    canvas.setFont("LaneSans", 8)
    canvas.setFillColor(colors.HexColor("#64748b"))
    canvas.drawString(42, 24, "Lane 3 Report_T · [pcc:unverified]")
    canvas.drawRightString(letter[0] - 42, 24, f"Page {document.page}")
    canvas.restoreState()


def styles():
    base = getSampleStyleSheet()
    return {
        "title": ParagraphStyle(
            "LaneTitle",
            parent=base["Title"],
            fontName="LaneSansBold",
            fontSize=18,
            leading=23,
            textColor=colors.HexColor("#0f172a"),
            spaceAfter=12,
        ),
        "h2": ParagraphStyle(
            "LaneH2",
            parent=base["Heading2"],
            fontName="LaneSansBold",
            fontSize=13,
            leading=17,
            textColor=colors.HexColor("#1e3a8a"),
            spaceBefore=10,
            spaceAfter=6,
        ),
        "h3": ParagraphStyle(
            "LaneH3",
            parent=base["Heading3"],
            fontName="LaneSansBold",
            fontSize=11,
            leading=14,
            textColor=colors.HexColor("#334155"),
            spaceBefore=8,
            spaceAfter=4,
        ),
        "body": ParagraphStyle(
            "LaneBody",
            parent=base["BodyText"],
            fontName="LaneSans",
            fontSize=8.8,
            leading=12.4,
            spaceAfter=5,
        ),
        "bullet": ParagraphStyle(
            "LaneBullet",
            parent=base["BodyText"],
            fontName="LaneSans",
            fontSize=8.8,
            leading=12.4,
            leftIndent=14,
            firstLineIndent=-8,
            spaceAfter=3,
        ),
        "code": ParagraphStyle(
            "LaneCode",
            parent=base["Code"],
            fontName="LaneMono",
            fontSize=7.2,
            leading=9.4,
            leftIndent=8,
            rightIndent=8,
            backColor=colors.HexColor("#f1f5f9"),
            borderPadding=6,
            spaceBefore=4,
            spaceAfter=7,
        ),
        "figure": ParagraphStyle(
            "LaneFigure",
            parent=base["Title"],
            fontName="LaneSansBold",
            fontSize=16,
            leading=20,
            alignment=TA_CENTER,
            spaceAfter=12,
        ),
    }


def markdown_story(text: str, style) -> list:
    story = []
    lines = text.splitlines()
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

    for line in lines:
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
            story.append(Paragraph(inline("Combined visual: lane3.svg"), style["body"]))
        else:
            paragraph.append(line.strip())
    flush_paragraph()
    flush_table()
    if code_lines:
        story.append(Preformatted("\n".join(code_lines), style["code"]))
    return story


def main() -> None:
    subprocess.run(
        [
            "rsvg-convert",
            "--format=png",
            "--output",
            str(PNG),
            "--width",
            "1200",
            "--height",
            "840",
            str(SVG),
        ],
        check=True,
    )
    style = styles()
    story = markdown_story(MARKDOWN.read_text(), style)
    story.append(PageBreak())
    story.append(Paragraph("Lane 3 evidence and model boundary", style["figure"]))
    story.append(Image(str(PNG), width=7.5 * inch, height=5.25 * inch))
    story.append(Spacer(1, 8))
    story.append(
        Paragraph(
            inline(
                "Editable source: lane3.svg. The general Õ(n+h) reporter remains open; "
                "APB(w) bounds only single-cell predicate batches. [pcc:unverified]"
            ),
            style["body"],
        )
    )
    document = SimpleDocTemplate(
        str(PDF),
        pagesize=letter,
        rightMargin=42,
        leftMargin=42,
        topMargin=40,
        bottomMargin=38,
        title="Lane 3 Report_T and APB(w) lower bound",
        author="Anonymous",
        subject="Exact translated Dickson reporter controls and scoped algebraic-batch lower bound",
    )
    document.build(story, onFirstPage=footer, onLaterPages=footer)
    reader = PdfReader(str(PDF))
    extracted = "\n".join(page.extract_text() or "" for page in reader.pages)
    if len(reader.pages) < 5 or "SCOPED_APB_LOWER_BOUND" not in extracted:
        raise RuntimeError("combined PDF verification failed")
    digest = hashlib.sha256(PDF.read_bytes()).hexdigest()
    print(f"pages={len(reader.pages)}")
    print(f"pdf_sha256={digest}")


if __name__ == "__main__":
    main()
