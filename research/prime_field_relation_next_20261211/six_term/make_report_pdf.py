#!/usr/bin/env python3
"""Render the editable successor figure and combined report PDF."""
from __future__ import annotations

import html
import json
import math
import re
import sys
import xml.etree.ElementTree as ET
from pathlib import Path

from reportlab.lib import colors
from reportlab.lib.enums import TA_CENTER
from reportlab.lib.pagesizes import letter, landscape
from reportlab.lib.styles import ParagraphStyle, getSampleStyleSheet
from reportlab.lib.units import inch
from reportlab.pdfbase import pdfmetrics
from reportlab.pdfbase.ttfonts import TTFont
from reportlab.platypus import PageBreak, Paragraph, Preformatted, SimpleDocTemplate, Spacer
from svglib.svglib import svg2rlg

HERE = Path(__file__).resolve().parent
REPORT = HERE / "REPORT.md"
SVG = HERE / "REPORT.svg"
PDF = HERE / "REPORT.pdf"
SUMMARY = HERE / "SUMMARY.json"


def esc(value: object) -> str:
    return html.escape(str(value), quote=True)


def make_svg() -> None:
    summary = json.loads(SUMMARY.read_text())
    rows = summary["natural_aggregate"]
    parts = [
        '<svg xmlns="http://www.w3.org/2000/svg" width="1200" height="790" viewBox="0 0 1200 790">',
        '<title>Lane 4 circuit-aware blocked six-term target intersection</title>',
        '<desc>Source-linked explanatory figure for research/prime_field_relation_next_20261211/six_term/raw.jsonl. All results are pcc:unverified.</desc>',
        '<defs><marker id="arrow" markerWidth="10" markerHeight="10" refX="9" refY="3" orient="auto"><path d="M0,0 L0,6 L9,3 z" fill="#425466"/></marker></defs>',
        '<rect width="1200" height="790" fill="#fbfcfe"/>',
        '<style>text{font-family:DejaVu Sans,Arial,sans-serif;fill:#172b4d}.h1{font-size:25px;font-weight:bold}.h2{font-size:16px;font-weight:bold}.t{font-size:13px}.s{font-size:11px}.box{stroke:#425466;stroke-width:1.5;rx:12}.arrow{stroke:#425466;stroke-width:2;marker-end:url(#arrow)}</style>',
        '<text x="600" y="38" text-anchor="middle" class="h1">Circuit-aware blocked target intersection</text>',
        '<text x="600" y="62" text-anchor="middle" class="t">Exact toy controls; all results [pcc:unverified]</text>',
    ]
    boxes = [
        (35, 92, 190, 90, "D2 pair roots", "O(B²) signed pairs", "#e3f2fd"),
        (260, 92, 190, 90, "Lazy G circuit", "each triple once", "#e8f5e9"),
        (485, 92, 205, 90, "ceil(sqrt(B)) blocks", "O(B^(5/2)) resident", "#fff3e0"),
        (725, 92, 205, 90, "Target R, w=x(R)", "complete stream / block", "#f3e5f5"),
        (965, 92, 195, 90, "Witnesses + rank", "output charged; dual replay", "#e0f7fa"),
    ]
    for x, y, w, h, title, subtitle, fill in boxes:
        parts.append(f'<rect x="{x}" y="{y}" width="{w}" height="{h}" class="box" fill="{fill}"/>')
        parts.append(f'<text x="{x+w/2}" y="{y+35}" text-anchor="middle" class="h2">{esc(title)}</text>')
        parts.append(f'<text x="{x+w/2}" y="{y+61}" text-anchor="middle" class="s">{esc(subtitle)}</text>')
    for x in (225, 450, 690, 930):
        parts.append(f'<line x1="{x}" y1="137" x2="{x+35}" y2="137" class="arrow"/>')

    parts += [
        '<text x="45" y="225" class="h2">Paired natural-panel work (log scale; lower is less work)</text>',
        '<text x="45" y="247" class="s">Generic uses a cubic control table. Circuit avoids it but regenerates the complete stream per block.</text>',
        '<rect x="45" y="270" width="520" height="315" class="box" fill="#ffffff"/>',
        '<text x="305" y="296" text-anchor="middle" class="h2">Target probes</text>',
        '<rect x="625" y="270" width="530" height="315" class="box" fill="#ffffff"/>',
        '<text x="890" y="296" text-anchor="middle" class="h2">Curve group operations</text>',
    ]
    colors_by_arm = {"generic": "#5470c6", "circuit": "#ee6666"}
    for panel_x, metric in ((45, "probes"), (625, "group_ops")):
        max_value = max(max(r[f"generic_{metric}"], r[f"circuit_{metric}"]) for r in rows)
        max_log = math.log10(max_value)
        for index, row in enumerate(rows):
            y = 330 + index * 78
            b = row["base_size"]
            parts.append(f'<text x="{panel_x+18}" y="{y+17}" class="t">B={b}</text>')
            for arm_index, arm in enumerate(("generic", "circuit")):
                value = row[f"{arm}_{metric}"]
                width = 325 * math.log10(value) / max_log
                yy = y + arm_index * 25
                parts.append(f'<rect x="{panel_x+75}" y="{yy}" width="{width:.2f}" height="17" fill="{colors_by_arm[arm]}"/>')
                parts.append(f'<text x="{panel_x+82+width:.2f}" y="{yy+13}" class="s">{value:,}</text>')
        parts.append(f'<rect x="{panel_x+75}" y="555" width="14" height="14" fill="{colors_by_arm["generic"]}"/><text x="{panel_x+95}" y="567" class="s">generic</text>')
        parts.append(f'<rect x="{panel_x+175}" y="555" width="14" height="14" fill="{colors_by_arm["circuit"]}"/><text x="{panel_x+195}" y="567" class="s">circuit blocked</text>')

    parts += [
        '<rect x="45" y="620" width="535" height="115" class="box" fill="#fff1f0"/>',
        '<text x="65" y="648" class="h2">Negative: fresh signed B8 exact misses</text>',
        '<text x="65" y="675" class="t">1,432 misses; 1,344 probes/miss versus bound 448 (3×).</text>',
        '<text x="65" y="699" class="t">Complete witness equality still passes; charged-work gate fails.</text>',
        '<rect x="620" y="620" width="535" height="115" class="box" fill="#f0f9eb"/>',
        '<text x="640" y="648" class="h2">Scoped pass: all-positive natural gates</text>',
        '<text x="640" y="675" class="t">B12: 18 exact misses pass probe + charged-work gates.</text>',
        '<text x="640" y="699" class="t">B20/B28: no misses; rank/scalar accept 3/3 cells each.</text>',
        '<text x="600" y="770" text-anchor="middle" class="s">Uniform admission fails. No O~(B²), generic improvement, wall-time, rho or PCC claim.</text>',
        '</svg>',
    ]
    SVG.write_text("\n".join(parts) + "\n")
    ET.parse(SVG)


def styles():
    regular = "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf"
    bold = "/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf"
    mono = "/usr/share/fonts/truetype/dejavu/DejaVuSansMono.ttf"
    if Path(regular).exists():
        pdfmetrics.registerFont(TTFont("SixSans", regular))
        pdfmetrics.registerFont(TTFont("SixSans-Bold", bold))
        pdfmetrics.registerFont(TTFont("SixMono", mono))
        pdfmetrics.registerFontFamily(
            "SixSans", normal="SixSans", bold="SixSans-Bold", italic="SixSans", boldItalic="SixSans-Bold"
        )
        base, heading, monospace = "SixSans", "SixSans-Bold", "SixMono"
    else:
        base, heading, monospace = "Helvetica", "Helvetica-Bold", "Courier"
    ss = getSampleStyleSheet()
    for name in ["Normal", "Title", "Heading1", "Heading2", "Heading3"]:
        ss[name].fontName = heading if name != "Normal" else base
    ss["Normal"].fontSize = 8.5
    ss["Normal"].leading = 11.8
    ss["Normal"].spaceAfter = 4
    ss["Title"].fontSize = 18
    ss["Title"].leading = 22
    ss["Title"].alignment = TA_CENTER
    ss["Heading1"].fontSize = 13
    ss["Heading1"].leading = 16
    ss["Heading1"].spaceBefore = 9
    ss["Heading1"].spaceAfter = 5
    ss["Heading2"].fontSize = 10.5
    ss["Heading2"].leading = 14
    ss["Heading2"].spaceBefore = 7
    ss["Heading2"].spaceAfter = 4
    ss.add(ParagraphStyle(
        name="SixCode", fontName=monospace, fontSize=5.4, leading=6.8,
        leftIndent=5, rightIndent=5, backColor=colors.HexColor("#f3f5f7"),
        borderPadding=3, spaceAfter=5,
    ))
    ss.add(ParagraphStyle(
        name="SixCaption", fontName=base, fontSize=7.5, leading=10,
        alignment=TA_CENTER, textColor=colors.HexColor("#425466"), spaceAfter=7,
    ))
    return ss


def inline(text: str) -> str:
    text = html.escape(text.strip()).replace("&lt;br/&gt;", "<br/>")
    text = re.sub(r"\*\*([^*]+)\*\*", r"<b>\1</b>", text)
    text = re.sub(r"`([^`]+)`", r'<font name="SixMono">\1</font>', text)
    return text


def markdown_story(text: str, ss):
    story = []
    paragraph: list[str] = []
    code: list[str] = []
    in_code = False

    def flush_paragraph():
        if paragraph:
            story.append(Paragraph(inline(" ".join(paragraph)), ss["Normal"]))
            paragraph.clear()

    for line in text.splitlines():
        if line.strip().startswith("```"):
            flush_paragraph()
            if in_code:
                story.append(Preformatted("\n".join(code), ss["SixCode"]))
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
            story.append(Preformatted("\n".join(code), ss["SixCode"]))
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
        story.append(Preformatted("\n".join(code), ss["SixCode"]))
    return story


def build() -> None:
    make_svg()
    ss = styles()
    doc = SimpleDocTemplate(
        str(PDF), pagesize=landscape(letter),
        leftMargin=0.45 * inch, rightMargin=0.45 * inch,
        topMargin=0.45 * inch, bottomMargin=0.45 * inch,
        title="Lane 4 circuit-aware blocked six-term target intersection",
        author="Anonymous research lane",
        subject="Public/toy exact circuit intersection, cost and rank controls",
    )
    story = [Paragraph("Lane 4 successor: circuit-aware blocked target intersection", ss["Title"])]
    drawing = svg2rlg(str(SVG))
    if drawing is None:
        raise RuntimeError(f"could not parse {SVG}")
    max_w, max_h = 9.8 * inch, 6.4 * inch
    scale = min(max_w / drawing.width, max_h / drawing.height)
    drawing.width *= scale
    drawing.height *= scale
    drawing.scale(scale, scale)
    story.extend([
        Spacer(1, 6), drawing, Spacer(1, 5),
        Paragraph("Editable source: REPORT.svg. Raw source: raw.jsonl. Uniform admission fails; all results are [pcc:unverified].", ss["SixCaption"]),
        PageBreak(),
    ])
    story.extend(markdown_story(REPORT.read_text(), ss))
    doc.build(story)
    print(PDF)


if __name__ == "__main__":
    if not REPORT.exists() or not SUMMARY.exists():
        sys.exit("REPORT.md and SUMMARY.json are required")
    build()
