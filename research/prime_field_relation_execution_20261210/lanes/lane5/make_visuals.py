#!/usr/bin/env python3
"""Render lane 5's editable SVG and combined report+visual PDF.

This is presentation glue only: all arithmetic, costs, witnesses and ranks are
read from the Rust-produced results.json and the human-written REPORT.md.
"""
from __future__ import annotations

import hashlib
import html
import json
import subprocess
from pathlib import Path

ROOT = Path(__file__).resolve().parent
RESULTS = ROOT / "results.json"
REPORT = ROOT / "REPORT.md"
SVG = ROOT / "lane5.svg"
PDF = ROOT / "lane5-combined.pdf"
RECEIPT = ROOT / "VISUAL_RECEIPT.json"
CELLS = ["k2B12", "k2B18", "k2B24", "k3B12", "k3B18", "k3B24", "k4B10", "k4B14", "k4B18"]


def sha256(path: Path) -> str:
    return hashlib.sha256(path.read_bytes()).hexdigest()


def esc(value: object) -> str:
    return html.escape(str(value), quote=True)


def build_svg(data: dict) -> None:
    summaries = {(s["cell_id"], s["arm"]): s for s in data["summaries"]}
    ratios = [s["pooled_ratio"] for s in data["summaries"]]
    scale = max(1.1, max(ratios) * 1.08)
    correct = all([
        data["all_decoder_outputs_match"], data["all_private_witnesses_match"],
        data["all_witnesses_valid"], data["all_group_witnesses_valid"],
        data["all_ranks_preserved"], data["all_replays_pass"],
    ])
    parts = [
        '<svg xmlns="http://www.w3.org/2000/svg" width="1400" height="1240" viewBox="0 0 1400 1240">',
        '<rect width="1400" height="1240" fill="#f8fafc"/>',
        '<style>text{font-family:Inter,DejaVu Sans,Arial,sans-serif;fill:#0f172a}.small{font-size:14px}.label{font-size:16px}.head{font-size:22px;font-weight:700}.title{font-size:30px;font-weight:700}.box{stroke:#94a3b8;stroke-width:1.5;rx:14}.barlabel{font-size:14px;font-variant-numeric:tabular-nums}</style>',
        '<text x="50" y="48" class="title">Lane 5 — pinned quotient nullspace decoding</text>',
        '<text x="50" y="76" class="label">Exact field work A = additions + multiplications + inversions; lower-weight exclusion included</text>',
        # Mechanism flow.
        '<rect class="box" x="50" y="105" width="285" height="150" fill="#eff6ff"/>',
        '<text x="70" y="137" class="head">1. Prescribed input</text>',
        '<text x="70" y="166" class="label">jets vᵢ and target w</text>',
        '<text x="70" y="191" class="small">No points, group law, scalar,</text>',
        '<text x="70" y="212" class="small">or planted support in solver API</text>',
        '<path d="M345 180 H385" stroke="#475569" stroke-width="3" marker-end="url(#arrow)"/>',
        '<rect class="box" x="395" y="105" width="285" height="150" fill="#f0fdf4"/>',
        '<text x="415" y="137" class="head">2. Contract w</text>',
        '<text x="415" y="166" class="label">Fᵏ⁺¹ / span{w} ≅ Fᵏ</text>',
        '<text x="415" y="191" class="small">Exact weights 1…k−1 excluded</text>',
        '<text x="415" y="212" class="small">before the information-set stage</text>',
        '<path d="M690 180 H730" stroke="#475569" stroke-width="3" marker-end="url(#arrow)"/>',
        '<rect class="box" x="740" y="105" width="285" height="150" fill="#fff7ed"/>',
        '<text x="760" y="137" class="head">3. Quotient nullspace</text>',
        '<text x="760" y="166" class="label">(k+1)-set affine permutation</text>',
        '<text x="760" y="191" class="small">Lift nonzero target coefficient;</text>',
        '<text x="760" y="212" class="small">resolve nullity &gt; 1 exactly</text>',
        '<path d="M1035 180 H1075" stroke="#475569" stroke-width="3" marker-end="url(#arrow)"/>',
        '<rect class="box" x="1085" y="105" width="265" height="150" fill="#faf5ff"/>',
        '<text x="1105" y="137" class="head">4. Certificate</text>',
        '<text x="1105" y="166" class="label">support + coefficients</text>',
        '<text x="1105" y="191" class="small">original-equation check</text>',
        '<text x="1105" y="212" class="small">group witness + relation rank</text>',
        '<defs><marker id="arrow" markerWidth="8" markerHeight="8" refX="7" refY="3" orient="auto"><path d="M0,0 L0,6 L7,3 z" fill="#475569"/></marker></defs>',
        f'<rect x="50" y="278" width="1300" height="48" fill="{"#dcfce7" if correct else "#fee2e2"}" rx="10"/>',
        f'<text x="70" y="309" class="label">Correctness / rank / replay: {"all producer checks pass" if correct else "FAILURE OR INCOMPLETE ROW — see REPORT.md"}; status [pcc:unverified]</text>',
        '<text x="50" y="360" class="head">PQND ÷ exhaustive charged work (pooled over 8 replicates × 4 targets)</text>',
        '<rect x="245" y="380" width="60" height="16" fill="#2563eb"/><text x="315" y="394" class="small">jet</text>',
        '<rect x="375" y="380" width="60" height="16" fill="#9333ea"/><text x="445" y="394" class="small">random-base control</text>',
        f'<text x="1240" y="394" class="small">scale 0–{scale:.3f}×</text>',
    ]
    y = 430
    for cell in CELLS:
        k = summaries[(cell, "jet")]["k"]
        b = summaries[(cell, "jet")]["b"]
        parts.append(f'<text x="50" y="{y+17}" class="label">k={k}, B={b}</text>')
        for row, arm in enumerate(("jet", "random")):
            s = summaries[(cell, arm)]
            ratio = s["pooled_ratio"]
            yy = y + row * 31
            color = "#2563eb" if arm == "jet" else "#9333ea"
            if ratio >= 1.0:
                color = "#dc2626"
            width = 760 * ratio / scale
            parts.append(f'<text x="160" y="{yy+16}" class="small">{arm}</text>')
            parts.append(f'<rect x="245" y="{yy}" width="{width:.2f}" height="21" fill="{color}" rx="3"/>')
            parts.append(f'<text x="{255+width:.2f}" y="{yy+16}" class="barlabel">{ratio:.4f}×</text>')
        y += 78
    line_x = 245 + 760 / scale
    parts.extend([
        f'<path d="M{line_x:.2f} 415 V{y-25}" stroke="#dc2626" stroke-width="2" stroke-dasharray="6 5"/>',
        f'<text x="{line_x+8:.2f}" y="425" class="small" fill="#dc2626">1.0 = exhaustive</text>',
        f'<text x="50" y="{y+22}" class="small">Bars below 1 are counted-cost improvements, not wall-time speedups or asymptotic decoder claims. Red bars are negative results.</text>',
        f'<text x="50" y="{y+48}" class="small">Sources: Rust results.json; frozen PROTOCOL.md / SEED_MANIFEST.json; crypto prime_field_ic_lab_20261205; arXiv:2304.02091; arXiv:2209.06656; arXiv:2312.02607.</text>',
        '</svg>',
    ])
    SVG.write_text("\n".join(parts) + "\n", encoding="utf-8")


def build_pdf(data: dict) -> None:
    from reportlab.lib import colors
    from reportlab.lib.enums import TA_CENTER
    from reportlab.lib.pagesizes import letter
    from reportlab.lib.styles import ParagraphStyle, getSampleStyleSheet
    from reportlab.lib.units import inch
    from reportlab.platypus import Image, PageBreak, Paragraph, Preformatted, SimpleDocTemplate, Spacer

    styles = getSampleStyleSheet()
    styles.add(ParagraphStyle(name="LaneTitle", parent=styles["Title"], fontSize=20, leading=24, alignment=TA_CENTER, spaceAfter=16))
    styles.add(ParagraphStyle(name="LaneH2", parent=styles["Heading2"], textColor=colors.HexColor("#1e3a8a"), spaceBefore=10, spaceAfter=6))
    styles.add(ParagraphStyle(name="LaneBody", parent=styles["BodyText"], fontSize=9, leading=12, spaceAfter=5))
    styles.add(ParagraphStyle(name="LaneCode", parent=styles["Code"], fontSize=7, leading=9, leftIndent=8, rightIndent=8))
    story = []
    in_code = False
    code_lines = []
    for raw in REPORT.read_text(encoding="utf-8").splitlines():
        line = raw.rstrip()
        if line.startswith("```"):
            if in_code:
                story.append(Preformatted("\n".join(code_lines), styles["LaneCode"]))
                code_lines = []
                in_code = False
            else:
                in_code = True
            continue
        if in_code:
            code_lines.append(line)
            continue
        if not line:
            story.append(Spacer(1, 4))
        elif line.startswith("# "):
            story.append(Paragraph(esc(line[2:]), styles["LaneTitle"]))
        elif line.startswith("## "):
            story.append(Paragraph(esc(line[3:]), styles["LaneH2"]))
        elif line.startswith("### "):
            story.append(Paragraph(esc(line[4:]), styles["Heading3"]))
        elif line.startswith("|"):
            story.append(Preformatted(line, styles["LaneCode"]))
        else:
            story.append(Paragraph(esc(line), styles["LaneBody"]))
    if code_lines:
        story.append(Preformatted("\n".join(code_lines), styles["LaneCode"]))

    png = Path("/tmp/opencode/lane5-visual.png")
    jpg = Path("/tmp/opencode/lane5-visual.jpg")
    png.parent.mkdir(parents=True, exist_ok=True)
    subprocess.run(["rsvg-convert", "-w", "800", "-h", "708", "-o", str(png), str(SVG)], check=True)
    from PIL import Image as PILImage
    with PILImage.open(png) as source:
        source.convert("RGB").save(jpg, format="JPEG", quality=35, optimize=True, progressive=False)
    story.extend([PageBreak(), Paragraph("Lane 5 mechanism and counted-cost visual", styles["LaneTitle"]), Image(str(jpg), width=7.5 * inch, height=6.64 * inch)])
    story.append(Spacer(1, 10))
    story.append(Paragraph(f"Jet/random summaries: {len(data['summaries'])}; cases: {len(data['cases'])}; exact-count replays: {len(data['replays'])}. Producer-run evidence [pcc:unverified].", styles["LaneBody"]))

    def footer(canvas, doc):
        canvas.saveState()
        canvas.setFont("Helvetica", 8)
        canvas.drawRightString(letter[0] - 0.55 * inch, 0.35 * inch, f"Lane 5 — page {doc.page}")
        canvas.restoreState()

    PDF.parent.mkdir(parents=True, exist_ok=True)
    doc = SimpleDocTemplate(str(PDF), pagesize=letter, rightMargin=0.55 * inch, leftMargin=0.55 * inch, topMargin=0.5 * inch, bottomMargin=0.55 * inch, title="Lane 5 pinned quotient nullspace decoding")
    doc.build(story, onFirstPage=footer, onLaterPages=footer)


def main() -> None:
    data = json.loads(RESULTS.read_text(encoding="utf-8"))
    build_svg(data)
    build_pdf(data)
    import fitz
    with fitz.open(PDF) as doc:
        pages = len(doc)
        text = "".join(page.get_text() for page in doc)
        images = sum(len(page.get_images()) for page in doc)
    if pages < 2 or "Lane 5" not in text or images < 1:
        raise RuntimeError("combined PDF validation failed")
    receipt = {
        "schema": "pfrs-lane5-visual-receipt/v1",
        "svg": SVG.name,
        "svg_sha256": sha256(SVG),
        "pdf": PDF.name,
        "pdf_sha256": sha256(PDF),
        "pdf_pages": pages,
        "pdf_images": images,
        "report_sha256": sha256(REPORT),
        "results_sha256": sha256(RESULTS),
        "validation": "rsvg-convert succeeded; PyMuPDF found report text and at least one rendered visual on at least two pages",
    }
    RECEIPT.write_text(json.dumps(receipt, indent=2) + "\n", encoding="utf-8")
    print(json.dumps(receipt, indent=2))


if __name__ == "__main__":
    main()
