#!/usr/bin/env python3
"""Combine REPORT.md and the editable SVG into one vector PDF."""
import argparse
from pathlib import Path

from reportlab.lib import colors
from reportlab.lib.enums import TA_LEFT
from reportlab.lib.pagesizes import A4
from reportlab.lib.styles import ParagraphStyle, getSampleStyleSheet
from reportlab.lib.units import mm
from reportlab.platypus import PageBreak, Paragraph, Preformatted, SimpleDocTemplate, Spacer
from svglib.svglib import svg2rlg


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--report", required=True)
    parser.add_argument("--svg", required=True)
    parser.add_argument("--output", required=True)
    args = parser.parse_args()
    styles = getSampleStyleSheet()
    body = ParagraphStyle("body", parent=styles["BodyText"], fontName="Helvetica", fontSize=8.5, leading=11, alignment=TA_LEFT)
    pre = ParagraphStyle("pre", parent=body, fontName="Courier", fontSize=6.3, leading=7.6, leftIndent=4)
    story = []
    for raw in Path(args.report).read_text().splitlines():
        line = raw.rstrip()
        if not line:
            story.append(Spacer(1, 2.5 * mm))
        elif line.startswith("### "):
            story.append(Paragraph(line[4:], styles["Heading3"]))
        elif line.startswith("## "):
            story.append(Paragraph(line[3:], styles["Heading2"]))
        elif line.startswith("# "):
            story.append(Paragraph(line[2:], styles["Title"]))
        elif line.startswith("|") or line.startswith("```") or line.startswith("    "):
            story.append(Preformatted(line, pre))
        else:
            escaped = line.replace("&", "&amp;").replace("<", "&lt;").replace(">", "&gt;")
            escaped = escaped.replace("**", "").replace("`", "")
            story.append(Paragraph(escaped, body))
    story.append(PageBreak())
    story.append(Paragraph("Lane 6 quantitative visual", styles["Heading1"]))
    drawing = svg2rlg(args.svg)
    max_width = A4[0] - 24 * mm
    max_height = A4[1] - 45 * mm
    scale = min(max_width / drawing.width, max_height / drawing.height)
    drawing.width *= scale
    drawing.height *= scale
    drawing.scale(scale, scale)
    story.append(drawing)
    story.append(Spacer(1, 4 * mm))
    story.append(Paragraph("The same editable vector source is retained as lane6.svg. All results are unverified producer-side evidence; no PCC claim is made.", body))
    doc = SimpleDocTemplate(
        args.output,
        pagesize=A4,
        rightMargin=12 * mm,
        leftMargin=12 * mm,
        topMargin=12 * mm,
        bottomMargin=12 * mm,
        title="Lane 6 selected generalized-Jacobian section falsifier",
        author="Anonymous",
        subject="Bounded public/toy selected-section split and rank census",
        creator="lane6 render_pdf.py",
        keywords="generalized Jacobian, torsion section, split divisor, relation rank, S59",
        pageCompression=1,
        displayDocTitle=True,
        initialFontName="Helvetica",
        initialFontSize=8.5,
        initialLeading=11,
        initialTextColor=colors.black,
    )
    doc.build(story)
    print(f"wrote {args.output}")


if __name__ == "__main__":
    main()
