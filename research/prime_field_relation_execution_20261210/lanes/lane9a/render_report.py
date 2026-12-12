#!/usr/bin/env python3
"""Render the lane Markdown report and editable SVG into one combined PDF."""
from pathlib import Path
import re
from xml.sax.saxutils import escape

from pypdf import PdfReader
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

ROOT = Path(__file__).resolve().parent
OUT = ROOT / "lane9a.pdf"

REPLACEMENTS = {
    "–": "-",
    "—": "-",
    "′": "'",
    "≥": ">=",
    "≤": "<=",
    "×": "x",
    "∈": " in ",
    "≠": "!=",
    "⟨": "<",
    "⟩": ">",
    "Σ": "sum",
    "γ": "gamma",
    "ρ": "rho",
    "α": "alpha",
    "𝒪": "O",
    "²": "^2",
    "³": "^3",
    "⁴": "^4",
    "₀": "_0",
    "₁": "_1",
    "₂": "_2",
    "₃": "_3",
    "→": "->",
    "…": "...",
}


def plain(text: str) -> str:
    text = re.sub(r"\[([^]]+)\]\(([^)]+)\)", r"\1 (\2)", text)
    text = text.replace("**", "").replace("`", "")
    for old, new in REPLACEMENTS.items():
        text = text.replace(old, new)
    return escape(text)


def footer(canvas, doc):
    canvas.saveState()
    canvas.setFont("Helvetica", 8)
    canvas.setFillColor(colors.HexColor("#4c596f"))
    canvas.drawString(0.65 * inch, 0.42 * inch, "Lane 9a [pcc:unverified]")
    canvas.drawRightString(7.85 * inch, 0.42 * inch, f"Page {doc.page}")
    canvas.restoreState()


def table(rows, width):
    parsed = []
    for row in rows:
        cells = [cell.strip() for cell in row.strip().strip("|").split("|")]
        if all(re.fullmatch(r":?-{3,}:?", cell.replace(" ", "")) for cell in cells):
            continue
        parsed.append([Paragraph(plain(cell), styles["TableCell"]) for cell in cells])
    if not parsed:
        return None
    cols = len(parsed[0])
    result = Table(parsed, colWidths=[width / cols] * cols, repeatRows=1)
    result.setStyle(
        TableStyle(
            [
                ("BACKGROUND", (0, 0), (-1, 0), colors.HexColor("#e8eef7")),
                ("TEXTCOLOR", (0, 0), (-1, 0), colors.HexColor("#172033")),
                ("GRID", (0, 0), (-1, -1), 0.35, colors.HexColor("#9aa9bd")),
                ("VALIGN", (0, 0), (-1, -1), "TOP"),
                ("LEFTPADDING", (0, 0), (-1, -1), 3),
                ("RIGHTPADDING", (0, 0), (-1, -1), 3),
                ("TOPPADDING", (0, 0), (-1, -1), 3),
                ("BOTTOMPADDING", (0, 0), (-1, -1), 3),
            ]
        )
    )
    return result


styles = getSampleStyleSheet()
styles.add(
    ParagraphStyle(
        name="ReportTitle",
        parent=styles["Title"],
        fontName="Helvetica-Bold",
        fontSize=20,
        leading=24,
        textColor=colors.HexColor("#172033"),
        spaceAfter=14,
    )
)
styles.add(
    ParagraphStyle(
        name="Section",
        parent=styles["Heading2"],
        fontName="Helvetica-Bold",
        fontSize=13,
        leading=16,
        textColor=colors.HexColor("#244d78"),
        spaceBefore=10,
        spaceAfter=6,
    )
)
styles.add(
    ParagraphStyle(
        name="Subsection",
        parent=styles["Heading3"],
        fontName="Helvetica-Bold",
        fontSize=11,
        leading=14,
        textColor=colors.HexColor("#365f88"),
        spaceBefore=8,
        spaceAfter=4,
    )
)
styles.add(
    ParagraphStyle(
        name="LaneBody",
        parent=styles["BodyText"],
        fontName="Helvetica",
        fontSize=9,
        leading=12,
        splitLongWords=True,
        spaceAfter=5,
    )
)
styles.add(
    ParagraphStyle(
        name="TableCell",
        parent=styles["BodyText"],
        fontName="Helvetica",
        fontSize=7.2,
        leading=8.6,
        splitLongWords=True,
    )
)
styles.add(
    ParagraphStyle(
        name="Caption",
        parent=styles["BodyText"],
        fontName="Helvetica-Oblique",
        fontSize=8,
        leading=10,
        alignment=TA_CENTER,
        textColor=colors.HexColor("#4c596f"),
    )
)

story = []
lines = (ROOT / "REPORT.md").read_text(encoding="utf-8").splitlines()
i = 0
paragraph = []


def flush_paragraph():
    global paragraph
    if paragraph:
        story.append(Paragraph(plain(" ".join(paragraph)), styles["LaneBody"]))
        paragraph = []


while i < len(lines):
    line = lines[i]
    if line.startswith("|"):
        flush_paragraph()
        block = []
        while i < len(lines) and lines[i].startswith("|"):
            block.append(lines[i])
            i += 1
        rendered = table(block, 7.15 * inch)
        if rendered is not None:
            story.extend([rendered, Spacer(1, 7)])
        continue
    if not line.strip():
        flush_paragraph()
        i += 1
        continue
    heading = re.match(r"^(#{1,3})\s+(.*)$", line)
    if heading:
        flush_paragraph()
        level = len(heading.group(1))
        style = styles["ReportTitle"] if level == 1 else styles["Section"] if level == 2 else styles["Subsection"]
        story.append(Paragraph(plain(heading.group(2)), style))
        i += 1
        continue
    bullet = re.match(r"^\s*-\s+(.*)$", line)
    numbered = re.match(r"^\s*(\d+)\.\s+(.*)$", line)
    if bullet or numbered:
        flush_paragraph()
        if bullet:
            story.append(Paragraph(plain(bullet.group(1)), styles["LaneBody"], bulletText="-"))
        else:
            story.append(Paragraph(plain(numbered.group(2)), styles["LaneBody"], bulletText=f"{numbered.group(1)}."))
        i += 1
        continue
    paragraph.append(line.strip())
    i += 1
flush_paragraph()

story.append(PageBreak())
story.append(Paragraph("Evidence diagram", styles["ReportTitle"]))
drawing = svg2rlg(str(ROOT / "diagram.svg"))
scale = min(7.15 * inch / drawing.width, 4.85 * inch / drawing.height)
drawing.width *= scale
drawing.height *= scale
drawing.scale(scale, scale)
story.append(drawing)
story.append(Spacer(1, 10))
story.append(
    Paragraph(
        "Editable source: diagram.svg. All 432 certified relations are direct line aliases; "
        "lower charged API cost does not meet the independent non-alias promotion gate.",
        styles["Caption"],
    )
)

doc = SimpleDocTemplate(
    str(OUT),
    pagesize=letter,
    rightMargin=0.65 * inch,
    leftMargin=0.65 * inch,
    topMargin=0.62 * inch,
    bottomMargin=0.62 * inch,
    title="Lane 9a: Xedni lifting as a relation source",
    author="Anonymous",
    subject="Rank-three Xedni relation harvest with exact alias and cost controls",
)
doc.build(story, onFirstPage=footer, onLaterPages=footer)
reader = PdfReader(str(OUT))
text = "\n".join(page.extract_text() or "" for page in reader.pages)
required = ["432 / 432", "held_out_promotion = false", "Next action", "Evidence diagram"]
missing = [item for item in required if item not in text]
if missing:
    raise RuntimeError(f"PDF text validation missing {missing}")
print(f"wrote {OUT} with {len(reader.pages)} pages and {OUT.stat().st_size} bytes")
