#!/usr/bin/env python3
"""Render REPORT.md and editable split_graph_replay.svg into one combined PDF.

This is presentation glue only: it reads already-produced Markdown and SVG and
performs no mathematical analysis or experimental computation.
"""
from __future__ import annotations

import html
import re
import sys
from pathlib import Path

from reportlab.lib import colors
from reportlab.lib.enums import TA_LEFT
from reportlab.lib.pagesizes import A4, landscape
from reportlab.lib.styles import ParagraphStyle, getSampleStyleSheet
from reportlab.lib.units import mm
from reportlab.platypus import (
    PageBreak,
    Paragraph,
    SimpleDocTemplate,
    Spacer,
    Table,
    TableStyle,
)
from svglib.svglib import svg2rlg


def inline(text: str) -> str:
    escaped = html.escape(text, quote=False)
    escaped = re.sub(
        r"\[([^]]+)\]\(([^)]+)\)",
        lambda m: f'<a href="{html.escape(m.group(2), quote=True)}" color="#174a7c">{m.group(1)}</a>',
        escaped,
    )
    escaped = re.sub(r"`([^`]+)`", r'<font name="Courier">\1</font>', escaped)
    escaped = re.sub(r"\*\*([^*]+)\*\*", r"<b>\1</b>", escaped)
    return escaped


def table(rows: list[list[str]], styles: dict, width: float):
    parsed = [[Paragraph(inline(cell), styles["table"]) for cell in row] for row in rows]
    columns = max(len(row) for row in parsed)
    for row in parsed:
        row.extend([Paragraph("", styles["table"])] * (columns - len(row)))
    result = Table(parsed, colWidths=[width / columns] * columns, repeatRows=1)
    result.setStyle(
        TableStyle(
            [
                ("BACKGROUND", (0, 0), (-1, 0), colors.HexColor("#dce8f2")),
                ("GRID", (0, 0), (-1, -1), 0.35, colors.HexColor("#7890a0")),
                ("VALIGN", (0, 0), (-1, -1), "TOP"),
                ("LEFTPADDING", (0, 0), (-1, -1), 3),
                ("RIGHTPADDING", (0, 0), (-1, -1), 3),
                ("TOPPADDING", (0, 0), (-1, -1), 3),
                ("BOTTOMPADDING", (0, 0), (-1, -1), 3),
            ]
        )
    )
    return result


def markdown_story(path: Path, styles: dict, width: float):
    story = []
    lines = path.read_text().splitlines()
    i = 0
    while i < len(lines):
        line = lines[i]
        if not line.strip():
            story.append(Spacer(1, 2.5 * mm))
            i += 1
            continue
        if line.startswith("|") and i + 1 < len(lines) and re.match(r"^\|[ :|-]+\|$", lines[i + 1]):
            rows = [[cell.strip() for cell in line.strip("|").split("|")]]
            i += 2
            while i < len(lines) and lines[i].startswith("|"):
                rows.append([cell.strip() for cell in lines[i].strip("|").split("|")])
                i += 1
            story.extend([table(rows, styles, width), Spacer(1, 3 * mm)])
            continue
        heading = re.match(r"^(#{1,4})\s+(.*)$", line)
        if heading:
            level = len(heading.group(1))
            story.append(Paragraph(inline(heading.group(2)), styles[f"h{level}"]))
        elif line.startswith("- "):
            story.append(Paragraph("• " + inline(line[2:]), styles["bullet"]))
        elif re.match(r"^\d+\.\s", line):
            story.append(Paragraph(inline(line), styles["bullet"]))
        else:
            story.append(Paragraph(inline(line), styles["body"]))
        i += 1
    return story


def main() -> None:
    lane = Path(__file__).resolve().parent
    markdown = lane / "REPORT.md"
    svg = lane / "split_graph_replay.svg"
    output = lane / "REPORT.pdf"
    for path in (markdown, svg):
        if not path.is_file():
            raise SystemExit(f"missing required input: {path}")
    page = landscape(A4)
    width = page[0] - 24 * mm
    base = getSampleStyleSheet()
    styles = {
        "body": ParagraphStyle("body", parent=base["BodyText"], fontSize=8.5, leading=11, alignment=TA_LEFT),
        "bullet": ParagraphStyle("bullet", parent=base["BodyText"], fontSize=8.5, leading=11, leftIndent=10),
        "table": ParagraphStyle("table", parent=base["BodyText"], fontSize=6.5, leading=8),
        "h1": ParagraphStyle("h1", parent=base["Heading1"], fontSize=17, leading=21, spaceAfter=8),
        "h2": ParagraphStyle("h2", parent=base["Heading2"], fontSize=12, leading=15, spaceAfter=6),
        "h3": ParagraphStyle("h3", parent=base["Heading3"], fontSize=10, leading=13, spaceAfter=4),
        "h4": ParagraphStyle("h4", parent=base["Heading4"], fontSize=9, leading=12, spaceAfter=4),
    }
    story = markdown_story(markdown, styles, width)
    story.extend([PageBreak(), Paragraph("Editable comparison visual", styles["h1"])])
    drawing = svg2rlg(str(svg))
    scale = min(width / drawing.width, (page[1] - 65 * mm) / drawing.height)
    drawing.width *= scale
    drawing.height *= scale
    drawing.scale(scale, scale)
    story.append(drawing)
    story.append(Spacer(1, 4 * mm))
    story.append(Paragraph(f"Editable source: <a href=\"{svg.name}\">{svg.name}</a>", styles["body"]))
    doc = SimpleDocTemplate(
        str(output),
        pagesize=page,
        leftMargin=12 * mm,
        rightMargin=12 * mm,
        topMargin=12 * mm,
        bottomMargin=12 * mm,
        title="Independent split-graph replay and fresh same-arity ablation",
        author="Anonymous",
    )
    doc.build(story)
    print(output)


if __name__ == "__main__":
    sys.exit(main())
