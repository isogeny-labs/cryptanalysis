#!/usr/bin/env python3
"""Render the Markdown report and pipeline image into one PDF (no arithmetic)."""

from html import escape
from pathlib import Path
import re

from reportlab.lib.pagesizes import letter
from reportlab.lib.styles import getSampleStyleSheet
from reportlab.lib.units import inch
from reportlab.lib.utils import ImageReader
from reportlab.platypus import Image, PageBreak, Paragraph, Preformatted, SimpleDocTemplate, Spacer

ROOT = Path(__file__).resolve().parent


def inline(text: str) -> str:
    text = re.sub(r"\[([^]]+)\]\([^)]*\)", r"\1", text)
    text = text.replace("**", "").replace("`", "")
    text = text.replace("≥", ">=").replace("−", "-").replace("′", "'")
    return escape(text)


def markdown_story(path: Path, styles):
    story = []
    paragraph = []
    code = []
    in_code = False

    def flush():
        if paragraph:
            story.append(Paragraph(inline(" ".join(paragraph)), styles["BodyText"]))
            story.append(Spacer(1, 6))
            paragraph.clear()

    for raw in path.read_text().splitlines():
        line = raw.strip()
        if line.startswith("```"):
            flush()
            if in_code:
                story.append(Preformatted("\n".join(code), styles["Code"]))
                story.append(Spacer(1, 6))
                code.clear()
            in_code = not in_code
            continue
        if in_code:
            code.append(raw)
            continue
        if not line:
            flush()
            continue
        heading = re.match(r"^(#{1,3})\s+(.*)$", line)
        if heading:
            flush()
            level = len(heading.group(1))
            style = styles["Title"] if level == 1 else styles[f"Heading{level - 1}"]
            story.append(Paragraph(inline(heading.group(2)), style))
            story.append(Spacer(1, 8))
            continue
        if line.startswith("- "):
            flush()
            story.append(Paragraph(inline(line[2:]), styles["BodyText"], bulletText="•"))
            continue
        if line.startswith("|"):
            flush()
            story.append(Paragraph(inline(line), styles["Code"]))
            continue
        paragraph.append(line)
    flush()
    return story


def main():
    styles = getSampleStyleSheet()
    output = ROOT / "xedni_auxiliary_curve_20261210.pdf"
    doc = SimpleDocTemplate(
        str(output), pagesize=letter,
        rightMargin=0.65 * inch, leftMargin=0.65 * inch,
        topMargin=0.65 * inch, bottomMargin=0.65 * inch,
        title="Auxiliary-curve relation transport", author="Anonymous",
    )
    story = markdown_story(ROOT / "README.md", styles)
    story.extend([PageBreak(), Paragraph("Explicit auxiliary-curve transport", styles["Heading1"])])
    image_path = ROOT / "pipeline.png"
    pixel_width, pixel_height = ImageReader(str(image_path)).getSize()
    image_width = 7.0 * inch
    image_height = image_width * pixel_height / pixel_width
    if image_height > 7.5 * inch:
        image_height = 7.5 * inch
        image_width = image_height * pixel_width / pixel_height
    story.append(Image(str(image_path), width=image_width, height=image_height))
    doc.build(story)
    print(output)


if __name__ == "__main__":
    main()
