#!/usr/bin/env python3
"""Render REPORT.md and REPORT.svg into REPORT.pdf (< 64 KiB).

Document-generation glue only: performs zero curve arithmetic, research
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
MARGIN = 13 * mm
CONTENT_W = PAGE_W - 2 * MARGIN

pdfmetrics.registerFont(TTFont("DejaVu", "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf"))
pdfmetrics.registerFontFamily(
    "DejaVu", normal="DejaVu", bold="DejaVu", italic="DejaVu", boldItalic="DejaVu"
)

styles = getSampleStyleSheet()
BASE = ParagraphStyle(
    "Base",
    parent=styles["BodyText"],
    fontName="DejaVu",
    fontSize=8.2,
    leading=11.2,
    spaceAfter=4.2,
    textColor=colors.HexColor("#172033"),
)
H1 = ParagraphStyle(
    "H1",
    parent=BASE,
    fontName="DejaVu",
    fontSize=15.8,
    leading=19.8,
    spaceBefore=4,
    spaceAfter=7,
    keepWithNext=True,
    textColor=colors.HexColor("#0f172a"),
)
H2 = ParagraphStyle(
    "H2",
    parent=BASE,
    fontName="DejaVu",
    fontSize=11.8,
    leading=14.8,
    spaceBefore=8,
    spaceAfter=4.5,
    keepWithNext=True,
    textColor=colors.HexColor("#123d68"),
)
H3 = ParagraphStyle(
    "H3",
    parent=BASE,
    fontName="DejaVu",
    fontSize=9.8,
    leading=12.6,
    spaceBefore=6,
    spaceAfter=3.5,
    keepWithNext=True,
    textColor=colors.HexColor("#155e75"),
)
SMALL = ParagraphStyle("Small", parent=BASE, fontSize=6.7, leading=8.5, spaceAfter=2)
CAPTION = ParagraphStyle(
    "Caption",
    parent=SMALL,
    alignment=TA_CENTER,
    textColor=colors.HexColor("#475569"),
    spaceBefore=5,
    spaceAfter=5,
)
CODE = ParagraphStyle(
    "Code",
    parent=BASE,
    fontName="DejaVu",
    fontSize=6.9,
    leading=8.6,
    backColor=colors.HexColor("#f1f5f9"),
    leftIndent=4,
    rightIndent=4,
    borderPadding=4,
)
QUOTE = ParagraphStyle(
    "Quote",
    parent=BASE,
    leftIndent=10,
    borderColor=colors.HexColor("#94a3b8"),
    borderWidth=0.8,
    borderPadding=5,
    backColor=colors.HexColor("#f8fafc"),
)


def inline(text: str) -> str:
    text = text.strip()
    replacements = {
        r"\widetilde\Omega": "Ω̃",
        r"\widetilde O": "Õ",
        r"\widetilde{O}": "Õ",
        r"\tilde{O}": "Õ",
        r"\approx": "≈",
        r"\equiv": "≡",
        r"\iff": "⇔",
        r"\implies": "⇒",
        r"\to": "→",
        r"\mapsto": "↦",
        r"\geq": "≥",
        r"\leq": "≤",
        r"\ge": "≥",
        r"\le": "≤",
        r"\ne": "≠",
        r"\neq": "≠",
        r"\in": "∈",
        r"\notin": "∉",
        r"\subset": "⊂",
        r"\cup": "∪",
        r"\cap": "∩",
        r"\times": "×",
        r"\oplus": "⊕",
        r"\cdot": "·",
        r"\pm": "±",
        r"\mp": "∓",
        r"\Omega": "Ω",
        r"\Theta": "Θ",
        r"\Delta": "Δ",
        r"\Gamma": "Γ",
        r"\varepsilon": "ε",
        r"\epsilon": "ε",
        r"\sigma": "σ",
        r"\eta": "η",
        r"\rho": "ρ",
        r"\pi": "π",
        r"\alpha": "α",
        r"\beta": "β",
        r"\gamma": "γ",
        r"\delta": "δ",
        r"\sum": "∑",
        r"\prod": "∏",
        r"\sqrt": "√",
        r"\infty": "∞",
        r"\mathcal{L}": "L",
        r"\mathcal{O}": "O",
        r"\mathcal{B}": "B",
        r"\mathcal{T}": "T",
        r"\mathbb{F}": "F",
        r"\mathbb F": "F",
        r"\mathbb{Q}": "Q",
        r"\mathbb{Z}": "Z",
        r"\operatorname{Res}": "Res",
        r"\operatorname{lc}": "lc",
        r"\operatorname{deg}": "deg",
        r"$$": "",
        r"$": "",
        r"\{": "{",
        r"\}": "}",
        r"\,": " ",
    }
    for src, tgt in replacements.items():
        text = text.replace(src, tgt)
    escaped = html.escape(text, quote=False)
    escaped = re.sub(r"`([^`]+)`", r'<font name="DejaVu" color="#7c2d12">\1</font>', escaped)
    escaped = re.sub(r"\*\*([^*]+)\*\*", r"<b>\1</b>", escaped)
    escaped = re.sub(r"(?<!\*)\*([^*]+)\*(?!\*)", r"<i>\1</i>", escaped)
    escaped = re.sub(
        r"\[([^\]]+)\]\(([^)]+)\)", r'<link href="\2" color="#1d4ed8">\1</link>', escaped
    )
    return escaped


def table_flow(rows: list[list[str]]) -> Table:
    ncols = len(rows[0])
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
    tbl = Table(data, colWidths=widths, repeatRows=1, hAlign="LEFT", splitByRow=1)
    tbl.setStyle(
        TableStyle(
            [
                ("BACKGROUND", (0, 0), (-1, 0), colors.HexColor("#1e496f")),
                ("GRID", (0, 0), (-1, -1), 0.35, colors.HexColor("#94a3b8")),
                ("VALIGN", (0, 0), (-1, -1), "TOP"),
                ("LEFTPADDING", (0, 0), (-1, -1), 2.3),
                ("RIGHTPADDING", (0, 0), (-1, -1), 2.3),
                ("TOPPADDING", (0, 0), (-1, -1), 2.3),
                ("BOTTOMPADDING", (0, 0), (-1, -1), 2.3),
                (
                    "ROWBACKGROUNDS",
                    (0, 1),
                    (-1, -1),
                    [colors.white, colors.HexColor("#f1f5f9")],
                ),
            ]
        )
    )
    return tbl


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
                cells = [c.strip() for c in item.strip().strip("|").split("|")]
                if ridx == 1 and all(
                    re.fullmatch(r":?-{3,}:?", c or "---") for c in cells
                ):
                    continue
                rows.append(cells)
            if rows and all(len(r) == len(rows[0]) for r in rows):
                flow.append(table_flow(rows))
                flow.append(Spacer(1, 5))
            else:
                flow.append(Preformatted("\n".join(raw), CODE))
            continue
        heading = re.match(r"^(#{1,3})\s+(.*)", line)
        if heading:
            lvl = len(heading.group(1))
            flow.append(Paragraph(inline(heading.group(2)), {1: H1, 2: H2, 3: H3}[lvl]))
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
            bullet = (
                "•"
                if not re.match(r"^\s*\d+\.", line)
                else line.strip().split()[0]
            )
            flow.append(Paragraph(inline(item.group(1)), BASE, bulletText=bullet))
            i += 1
            continue
        para = [line.strip()]
        i += 1
        while i < len(lines):
            nxt = lines[i]
            if (
                not nxt.strip()
                or nxt.startswith(("#", "|", "```", ">"))
                or re.match(r"^\s*(?:[-*]|\d+\.)\s+", nxt)
            ):
                break
            para.append(nxt.strip())
            i += 1
        flow.append(Paragraph(inline(" ".join(para)), BASE))
    return flow


def footer(canvas, doc):
    canvas.saveState()
    canvas.setFont("DejaVu", 6.8)
    canvas.setFillColor(colors.HexColor("#64748b"))
    canvas.drawString(
        MARGIN,
        7 * mm,
        "Stage-3 Prime-field ECDLP m=4 all-16-sign, batch-shifted m=3 & DLP ratchet · PR #2822 · 2026-12-14 [pcc:unverified]",
    )
    canvas.drawRightString(PAGE_W - MARGIN, 7 * mm, f"page {doc.page}")
    canvas.restoreState()


def _unify_drawing_fonts(node) -> None:
    if hasattr(node, "fontName"):
        node.fontName = "DejaVu"
    for child in getattr(node, "contents", []) or []:
        _unify_drawing_fonts(child)


def build() -> None:
    doc = BaseDocTemplate(
        str(OUT),
        pagesize=A4,
        pageCompression=1,
        leftMargin=MARGIN,
        rightMargin=MARGIN,
        topMargin=11 * mm,
        bottomMargin=12 * mm,
        title="Stage-3 Prime-field ECDLP m=4 all-16-sign, batch-shifted m=3 & DLP ratchet",
        author="Isogeny Labs cryptanalysis research",
        subject="L(5O) m=4 Quartic-Quotient Horner, all-16-sign decomposition, batch-shifted m=3, W=32 reseeded setup, and DLP ratchet",
    )
    frame = Frame(doc.leftMargin, doc.bottomMargin, doc.width, doc.height, id="main")
    doc.addPageTemplates([PageTemplate(id="report", frames=[frame], onPage=footer)])
    story = markdown_flow(ROOT / "REPORT.md")
    story.append(PageBreak())
    story.append(Paragraph("Visual architecture & Stage-3 empirical ratchet summary", H1))
    drawing = svg2rlg(str(ROOT / "REPORT.svg"))
    _unify_drawing_fonts(drawing)
    scale = min(doc.width / drawing.width, 235 * mm / drawing.height)
    drawing.width *= scale
    drawing.height *= scale
    drawing.scale(scale, scale)
    story.append(drawing)
    story.append(
        Paragraph(
            "Measured exact field-operation ratios, arity-4 (all-16-sign) relation yields, and coordinate-only DLP S ratchet up to p=16381 [pcc:unverified].",
            CAPTION,
        )
    )
    doc.build(story)


if __name__ == "__main__":
    build()
    print(f"{OUT} ({OUT.stat().st_size} bytes)")
