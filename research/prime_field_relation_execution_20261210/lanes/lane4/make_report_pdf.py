#!/usr/bin/env python3
"""Build the lane-4 combined report + editable-SVG PDF (presentation glue only)."""
from pathlib import Path
import html
import re
import sys

from reportlab.lib import colors
from reportlab.lib.enums import TA_CENTER
from reportlab.lib.pagesizes import letter
from reportlab.lib.styles import ParagraphStyle, getSampleStyleSheet
from reportlab.lib.units import inch
from reportlab.pdfbase import pdfmetrics
from reportlab.pdfbase.ttfonts import TTFont
from reportlab.platypus import (
    PageBreak,
    Paragraph,
    Preformatted,
    SimpleDocTemplate,
    Spacer,
)
from svglib.svglib import svg2rlg

HERE = Path(__file__).resolve().parent
REPORT = HERE / "REPORT.md"
SVG = HERE / "LOCATOR.svg"
PDF = HERE / "REPORT.pdf"


def styles():
    regular = "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf"
    bold = "/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf"
    mono = "/usr/share/fonts/truetype/dejavu/DejaVuSansMono.ttf"
    if Path(regular).exists():
        pdfmetrics.registerFont(TTFont("LaneSans", regular))
        pdfmetrics.registerFont(TTFont("LaneSans-Bold", bold))
        pdfmetrics.registerFont(TTFont("LaneMono", mono))
        pdfmetrics.registerFontFamily(
            "LaneSans", normal="LaneSans", bold="LaneSans-Bold",
            italic="LaneSans", boldItalic="LaneSans-Bold",
        )
        base, heading, monospace = "LaneSans", "LaneSans-Bold", "LaneMono"
    else:
        base, heading, monospace = "Helvetica", "Helvetica-Bold", "Courier"
    ss = getSampleStyleSheet()
    for name in ["Normal", "Title", "Heading1", "Heading2", "Heading3"]:
        ss[name].fontName = heading if name != "Normal" else base
    ss["Normal"].fontSize = 8.7
    ss["Normal"].leading = 12.2
    ss["Normal"].spaceAfter = 5
    ss["Title"].fontSize = 18
    ss["Title"].leading = 22
    ss["Title"].alignment = TA_CENTER
    ss["Heading1"].fontSize = 13
    ss["Heading1"].leading = 16
    ss["Heading1"].spaceBefore = 10
    ss["Heading1"].spaceAfter = 6
    ss["Heading2"].fontSize = 10.5
    ss["Heading2"].leading = 14
    ss["Heading2"].spaceBefore = 8
    ss["Heading2"].spaceAfter = 4
    ss.add(ParagraphStyle(
        name="LaneCode", fontName=monospace, fontSize=6.6, leading=8.4,
        leftIndent=8, rightIndent=8, backColor=colors.HexColor("#f3f5f7"),
        borderPadding=4, spaceAfter=6,
    ))
    ss.add(ParagraphStyle(
        name="LaneCaption", fontName=base, fontSize=7.5, leading=10,
        alignment=TA_CENTER, textColor=colors.HexColor("#425466"), spaceAfter=8,
    ))
    return ss


def inline(text):
    text = html.escape(text.strip())
    text = re.sub(r"\*\*([^*]+)\*\*", r"<b>\1</b>", text)
    text = re.sub(r"`([^`]+)`", r'<font name="LaneMono">\1</font>', text)
    return text


def markdown_story(text, ss):
    story = []
    lines = text.splitlines()
    paragraph = []
    code = []
    in_code = False

    def flush_paragraph():
        if paragraph:
            story.append(Paragraph(inline(" ".join(paragraph)), ss["Normal"]))
            paragraph.clear()

    for line in lines:
        if line.strip().startswith("```"):
            flush_paragraph()
            if in_code:
                story.append(Preformatted("\n".join(code), ss["LaneCode"]))
                code.clear()
                in_code = False
            else:
                in_code = True
            continue
        if in_code:
            code.append(line)
            continue
        if not line.strip():
            flush_paragraph()
            continue
        if line.startswith("|"):
            flush_paragraph()
            code.append(line)
            continue
        if code and not in_code:
            story.append(Preformatted("\n".join(code), ss["LaneCode"]))
            code.clear()
        heading = re.match(r"^(#{1,3})\s+(.*)$", line)
        if heading:
            flush_paragraph()
            level = len(heading.group(1))
            style = ss["Title"] if level == 1 else ss[f"Heading{level-1}"]
            story.append(Paragraph(inline(heading.group(2)), style))
            continue
        bullet = re.match(r"^\s*[-*]\s+(.*)$", line)
        if bullet:
            flush_paragraph()
            story.append(Paragraph(inline(bullet.group(1)), ss["Normal"], bulletText="•"))
            continue
        numbered = re.match(r"^\s*(\d+)\.\s+(.*)$", line)
        if numbered:
            flush_paragraph()
            story.append(Paragraph(inline(numbered.group(2)), ss["Normal"], bulletText=numbered.group(1) + "."))
            continue
        paragraph.append(line)
    flush_paragraph()
    if code:
        story.append(Preformatted("\n".join(code), ss["LaneCode"]))
    return story


def build():
    ss = styles()
    doc = SimpleDocTemplate(
        str(PDF), pagesize=letter,
        leftMargin=0.62 * inch, rightMargin=0.62 * inch,
        topMargin=0.58 * inch, bottomMargin=0.58 * inch,
        title="Lane 4 coordinate-specific six-term locator",
        author="Anonymous research lane",
        subject="Public/toy coordinate locator and affine-rank controls",
    )
    story = [Paragraph("Lane 4: coordinate six-term locator and affine-rank gate", ss["Title"])]
    drawing = svg2rlg(str(SVG))
    if drawing is None:
        raise RuntimeError(f"could not parse {SVG}")
    max_w, max_h = 7.0 * inch, 6.7 * inch
    scale = min(max_w / drawing.width, max_h / drawing.height)
    drawing.width *= scale
    drawing.height *= scale
    drawing.scale(scale, scale)
    story.extend([
        Spacer(1, 8), drawing, Spacer(1, 6),
        Paragraph("Editable source: LOCATOR.svg. Outcomes and limits are stated in the report; no PCC claim.", ss["LaneCaption"]),
        PageBreak(),
    ])
    story.extend(markdown_story(REPORT.read_text(), ss))
    doc.build(story)
    print(PDF)


if __name__ == "__main__":
    if not REPORT.exists() or not SVG.exists():
        sys.exit("REPORT.md and LOCATOR.svg are required")
    build()
