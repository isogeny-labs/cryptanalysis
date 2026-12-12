#!/usr/bin/env python3
"""Render the integrated lane map and a combined report/visual PDF."""
from __future__ import annotations

import hashlib
import html
import json
from pathlib import Path

HERE = Path(__file__).resolve().parent
MD = HERE / "INTEGRATED_REPORT.md"
SVG = HERE / "INTEGRATED_REPORT.svg"
PDF = HERE / "INTEGRATED_REPORT.pdf"


def sha(path: Path) -> str:
    return hashlib.sha256(path.read_bytes()).hexdigest()


def box(x: int, y: int, w: int, h: int, title: str, lines: list[str], color: str) -> list[str]:
    out = [
        f'<rect x="{x}" y="{y}" width="{w}" height="{h}" rx="12" fill="{color}" stroke="#26364a" stroke-width="2"/>',
        f'<text x="{x + 14}" y="{y + 25}" class="boxtitle">{html.escape(title)}</text>',
    ]
    for i, line in enumerate(lines):
        out.append(f'<text x="{x + 14}" y="{y + 49 + 19 * i}" class="boxtext">{html.escape(line)}</text>')
    return out


def make_svg() -> None:
    parts = [
        '<svg xmlns="http://www.w3.org/2000/svg" width="1400" height="930" viewBox="0 0 1400 930">',
        '<style>text{font-family:Arial,Helvetica,sans-serif;fill:#172334}.title{font-size:27px;font-weight:700}.subtitle{font-size:15px;fill:#475569}.boxtitle{font-size:17px;font-weight:700}.boxtext{font-size:13px}.small{font-size:12px;fill:#475569}.arrow{stroke:#52667d;stroke-width:2;fill:none;marker-end:url(#a)}</style>',
        '<defs><marker id="a" markerWidth="8" markerHeight="8" refX="7" refY="3" orient="auto"><path d="M0,0 L0,6 L7,3 z" fill="#52667d"/></marker></defs>',
        '<rect width="1400" height="930" fill="#f8fafc"/>',
        '<text x="35" y="42" class="title">Prime-field relation search: mechanisms, evidence and remaining gates</text>',
        '<text x="35" y="68" class="subtitle">All outcomes [pcc:unverified]. Green = scoped counted component gain; red = frozen gate failed; amber = blocked/in flight; blue = replay/control.</text>',
    ]
    first = [
        ("1 Split graph", ["972 runs + 26 caps exact", "Product sharing: F127 only"], "#fee2e2"),
        ("2 Solver cluster", ["Counted replay controls pass", "Fresh panel censored; no gain claim"], "#fef3c7"),
        ("3 Report_T", ["Exact controls + APB(w)", "General reporter open"], "#fee2e2"),
        ("4 Six-term locator", ["No exact sub-cubic locator", "Rank controls + collision"], "#fee2e2"),
        ("5 PQND", ["Finite counted-cost gain", "No jet-specific separation"], "#dcfce7"),
        ("6 Selected sections", ["No holdout rank/yield gain", "Higher charged outer cost"], "#fee2e2"),
        ("7 Isogeny transport", ["Source-native gate closed", "No transport panel"], "#fee2e2"),
        ("8 Fixed-m / tensor", ["Conditional Lean bridges replay", "Forced native + rho censored"], "#fef3c7"),
        ("9 Lifting", ["432/432 line aliases", "Global sections; no scalar"], "#fee2e2"),
    ]
    for i, (title, lines, color) in enumerate(first):
        col, row = i % 3, i // 3
        parts.extend(box(35 + col * 455, 100 + row * 135, 420, 108, title, lines, color))
    parts += [
        '<text x="35" y="525" class="title" font-size="22">Successor discriminators</text>',
        '<path d="M245 424 L245 560" class="arrow"/><path d="M700 424 L700 560" class="arrow"/><path d="M1155 424 L1155 560" class="arrow"/>',
    ]
    parts.extend(box(35, 570, 420, 130, "Degree-preserving sharing", ["Historical replay byte-identical", "Fresh p131/p137/p149: 0.871/0.725/0.944", "1326 fresh runs; zero natural cache hits"], "#dcfce7"))
    parts.extend(box(490, 570, 420, 130, "High-upside locators", ["Report_T product tree: exact, quadratic", "Six-term circuit: exact, over budget", "PQND successors: 4.034x / 4.584x"], "#fee2e2"))
    parts.extend(box(945, 570, 420, 130, "Global / MW / Cheon lifting", ["Rank-3 submodule; dependent target", "18 exact Cheon dependencies; all aliases", "Lift/direct 15.88x--150.51x; no promotion"], "#fee2e2"))
    parts.extend(box(35, 745, 620, 125, "Track 26 independent two-LP replay", ["88/88 historical rows; 130 fresh public targets", "Fresh cold slopes about 0.75; cold IC/rho about 49.37x", "L0 wall observations only; no sub-rho result"], "#dbeafe"))
    parts.extend(box(690, 745, 675, 125, "Promotion boundary", ["Charge misses, witnesses, rank, LA, descent and recovery", "No higher arity without fresh same-arity replay + new primitive", "No component or toy result is a practical ECDLP claim"], "#e2e8f0"))
    parts.append('<text x="35" y="905" class="small">Source: INTEGRATED_REPORT.md and linked lane reports. Canonical curve/isogeny/leaderboard graphs unchanged.</text>')
    parts.append('</svg>')
    SVG.write_text("\n".join(parts) + "\n")


def make_pdf() -> None:
    from reportlab.lib import colors
    from reportlab.lib.enums import TA_CENTER
    from reportlab.lib.pagesizes import A4, landscape
    from reportlab.lib.styles import ParagraphStyle, getSampleStyleSheet
    from reportlab.lib.units import mm
    from reportlab.platypus import PageBreak, Paragraph, Preformatted, SimpleDocTemplate, Spacer
    from svglib.svglib import svg2rlg

    styles = getSampleStyleSheet()
    styles["BodyText"].fontSize = 9.2
    styles["BodyText"].leading = 11.0
    styles["BodyText"].spaceAfter = 2
    styles.add(ParagraphStyle(name="SmallCode", fontName="Courier", fontSize=6.3, leading=7.8))
    styles.add(ParagraphStyle(name="Centered", parent=styles["Normal"], alignment=TA_CENTER))
    doc = SimpleDocTemplate(
        str(PDF), pagesize=landscape(A4), rightMargin=14 * mm, leftMargin=14 * mm,
        topMargin=12 * mm, bottomMargin=12 * mm,
        title="Prime-field relation search integrated report [pcc:unverified]",
    )
    story = []
    in_code = False
    code: list[str] = []
    for raw in MD.read_text().splitlines():
        if raw.startswith("```"):
            if in_code:
                story.append(Preformatted("\n".join(code), styles["SmallCode"]))
                code = []
            in_code = not in_code
            continue
        if in_code:
            code.append(raw)
            continue
        line = raw.strip()
        if not line:
            story.append(Spacer(1, 2))
            continue
        if line.startswith("|"):
            story.append(Preformatted(raw, styles["SmallCode"]))
            continue
        if line.startswith("#"):
            level = len(line) - len(line.lstrip("#"))
            style = styles["Title"] if level == 1 else styles["Heading2"] if level == 2 else styles["Heading3"]
            story.append(Paragraph(html.escape(line[level:].strip()), style))
            continue
        if line.startswith("- ") or (len(line) > 3 and line[0].isdigit() and ". " in line[:4]):
            story.append(Paragraph(html.escape(line), styles["BodyText"], bulletText="•"))
            continue
        # Markdown links remain readable as text; the adjacent .md retains clickable targets.
        story.append(Paragraph(html.escape(line).replace("**", ""), styles["BodyText"]))
    story.append(PageBreak())
    story.append(Paragraph("Integrated mechanism and evidence map — [pcc:unverified]", styles["Title"]))
    drawing = svg2rlg(str(SVG))
    max_w, max_h = 260 * mm, 165 * mm
    scale = min(max_w / drawing.width, max_h / drawing.height)
    drawing.width *= scale
    drawing.height *= scale
    drawing.scale(scale, scale)
    story.append(drawing)
    doc.build(story)


def main() -> None:
    make_svg()
    make_pdf()
    import fitz
    doc = fitz.open(PDF)
    assert len(doc) >= 2
    assert all(len(page.get_text()) > 100 for page in doc)
    receipt = {
        "schema": "prime-field-relation-integrated-visual/v1",
        "standing": "[pcc:unverified]",
        "report": MD.name,
        "report_sha256": sha(MD),
        "svg": SVG.name,
        "svg_sha256": sha(SVG),
        "pdf": PDF.name,
        "pdf_sha256": sha(PDF),
        "pdf_pages": len(doc),
        "pdf_text_lengths": [len(page.get_text()) for page in doc],
        "canonical_graphs": "Checked through lane reports; no verified graphable correction or promoted end-to-end result.",
    }
    (HERE / "INTEGRATED_VALIDATION.json").write_text(json.dumps(receipt, indent=2, sort_keys=True) + "\n")
    print(json.dumps(receipt, indent=2))


if __name__ == "__main__":
    main()
