#!/usr/bin/env python3
"""Presentation glue for the frozen PQND successor report.

All decoder arithmetic, witnesses, ranks, and counters come from Rust-produced
JSON. This script only renders the human-written report and those summaries.
"""
from __future__ import annotations

import hashlib
import html
import json
import subprocess
from pathlib import Path

ROOT = Path(__file__).resolve().parent
MAIN = ROOT / "evidence/main/results.json"
HOLDOUT = ROOT / "evidence/holdout/results.json"
REPORT = ROOT / "REPORT.md"
SVG = ROOT / "pqnd.svg"
PDF = ROOT / "pqnd.pdf"
RECEIPT = ROOT / "VISUAL_RECEIPT.json"


def sha256(path: Path) -> str:
    return hashlib.sha256(path.read_bytes()).hexdigest()


def esc(value: object) -> str:
    return html.escape(str(value), quote=True)


def load(path: Path) -> dict | None:
    return json.loads(path.read_text()) if path.exists() else None


def build_svg(main: dict, holdout: dict | None) -> None:
    largest = {"k2B24", "k3B24", "k4B18"}
    selected = [
        s for s in main["summaries"]
        if s["cell_id"] in largest and s["decoder"] in {"pqnd_pivot_reuse", "projective_stern"}
    ]
    selected.sort(key=lambda s: (s["k"], s["arm"], s["decoder"]))
    height = 650 + 62 * len(selected)
    correct = all([
        main["all_decoder_outputs_match"], main["all_private_witnesses_match"],
        main["all_witnesses_valid"], main["all_group_witnesses_valid"],
        main["all_ranks_preserved"], main["all_replays_pass"],
        main.get("all_parent_pqnd_field_counts_match") is not False,
    ])
    parts = [
        f'<svg xmlns="http://www.w3.org/2000/svg" width="1500" height="{height}" viewBox="0 0 1500 {height}">',
        f'<rect width="1500" height="{height}" fill="#f8fafc"/>',
        '<style>text{font-family:Inter,DejaVu Sans,Arial,sans-serif;fill:#0f172a}.small{font-size:14px}.label{font-size:16px}.head{font-size:21px;font-weight:700}.title{font-size:29px;font-weight:700}.box{stroke:#94a3b8;stroke-width:1.4;rx:13}.num{font-size:14px;font-variant-numeric:tabular-nums}</style>',
        '<text x="45" y="46" class="title">Lane 5 successor — projective Stern and pivot-reuse PQND</text>',
        '<text x="45" y="74" class="label">Same frozen fixtures; lower weights, RREF, lists, PRNG, candidates, and logical memory exposed</text>',
        '<rect class="box" x="45" y="105" width="320" height="150" fill="#eff6ff"/>',
        '<text x="65" y="137" class="head">Prescribed input</text>',
        '<text x="65" y="166" class="label">public jets vᵢ and target w</text>',
        '<text x="65" y="192" class="small">No points, group law, scalar,</text>',
        '<text x="65" y="214" class="small">or planted support in decoder API</text>',
        '<rect class="box" x="405" y="105" width="320" height="150" fill="#fff7ed"/>',
        '<text x="425" y="137" class="head">Projective Stern</text>',
        '<text x="425" y="166" class="label">H=[V|−w], p=1, ℓ=2</text>',
        '<text x="425" y="192" class="small">normalized two-row collisions;</text>',
        '<text x="425" y="214" class="small">exact zero keys and fallback</text>',
        '<rect class="box" x="765" y="105" width="320" height="150" fill="#f0fdf4"/>',
        '<text x="785" y="137" class="head">Pivot-reuse PQND</text>',
        '<text x="785" y="166" class="label">seeded revolving-door sets</text>',
        '<text x="785" y="192" class="small">one-column swaps; retained U;</text>',
        '<text x="785" y="214" class="small">same-schedule fresh control</text>',
        '<rect class="box" x="1125" y="105" width="330" height="150" fill="#faf5ff"/>',
        '<text x="1145" y="137" class="head">Certificate</text>',
        '<text x="1145" y="166" class="label">exact weights 1…k−1 excluded</text>',
        '<text x="1145" y="192" class="small">original equation + group witness</text>',
        '<text x="1145" y="214" class="small">relation rank + exact replay</text>',
        f'<rect x="45" y="278" width="1410" height="48" fill="{"#dcfce7" if correct else "#fee2e2"}" rx="10"/>',
        f'<text x="65" y="309" class="label">Correctness / parent counts / rank / replay: {"producer checks pass" if correct else "FAILURE OR INCOMPLETE — see REPORT.md"}; [pcc:unverified]</text>',
        '<text x="45" y="360" class="head">Main largest-B fully exposed unit work W ÷ original PQND W</text>',
        '<text x="45" y="386" class="small">Below 1 is a finite counted-work improvement, not wall time, poly(B), or an asymptotic decoder.</text>',
    ]
    y = 420
    scale = max(1.1, max((s["pooled_w_to_pqnd"] for s in selected), default=1.0) * 1.08)
    for s in selected:
        ratio = s["pooled_w_to_pqnd"]
        color = "#2563eb" if s["arm"] == "jet" else "#9333ea"
        if ratio >= 1.0:
            color = "#dc2626"
        width = 850 * ratio / scale
        label = f'k={s["k"]} B={s["b"]} {s["arm"]} {"Stern" if s["decoder"] == "projective_stern" else "reuse"}'
        parts.append(f'<text x="45" y="{y+18}" class="small">{esc(label)}</text>')
        parts.append(f'<rect x="350" y="{y}" width="{width:.2f}" height="22" fill="{color}" rx="3"/>')
        parts.append(f'<text x="{360+width:.2f}" y="{y+17}" class="num">{ratio:.6f}×</text>')
        y += 62
    line_x = 350 + 850 / scale
    parts.extend([
        f'<path d="M{line_x:.2f} 405 V{y-20}" stroke="#dc2626" stroke-width="2" stroke-dasharray="6 5"/>',
        f'<text x="45" y="{y+20}" class="small">Holdout generated: {"yes" if holdout else "no (gate not met)"}. Main gates: {esc(main.get("holdout_gate", {}))}</text>',
        f'<text x="45" y="{y+46}" class="small">Sources: frozen PROTOCOL.md / AMENDMENT / SEED_MANIFEST; Rust results; arXiv:2312.02607; KN-LIT-7565.</text>',
        '</svg>',
    ])
    SVG.write_text("\n".join(parts) + "\n", encoding="utf-8")


def build_pdf(main: dict, holdout: dict | None) -> None:
    from reportlab.lib import colors
    from reportlab.lib.enums import TA_CENTER
    from reportlab.lib.pagesizes import letter
    from reportlab.lib.styles import ParagraphStyle, getSampleStyleSheet
    from reportlab.lib.units import inch
    from reportlab.platypus import Image, PageBreak, Paragraph, Preformatted, SimpleDocTemplate, Spacer

    styles = getSampleStyleSheet()
    styles.add(ParagraphStyle(name="NextTitle", parent=styles["Title"], fontSize=19, leading=23, alignment=TA_CENTER, spaceAfter=14))
    styles.add(ParagraphStyle(name="NextH2", parent=styles["Heading2"], textColor=colors.HexColor("#1e3a8a"), spaceBefore=9, spaceAfter=5))
    styles.add(ParagraphStyle(name="NextBody", parent=styles["BodyText"], fontSize=8.7, leading=11.4, spaceAfter=4))
    styles.add(ParagraphStyle(name="NextCode", parent=styles["Code"], fontSize=6.6, leading=8.2, leftIndent=5, rightIndent=5))
    story = []
    in_code = False
    code_lines = []
    for raw in REPORT.read_text(encoding="utf-8").splitlines():
        line = raw.rstrip()
        if line.startswith("```"):
            if in_code:
                story.append(Preformatted("\n".join(code_lines), styles["NextCode"]))
                code_lines = []
                in_code = False
            else:
                in_code = True
            continue
        if in_code:
            code_lines.append(line)
        elif not line:
            story.append(Spacer(1, 3))
        elif line.startswith("# "):
            story.append(Paragraph(esc(line[2:]), styles["NextTitle"]))
        elif line.startswith("## "):
            story.append(Paragraph(esc(line[3:]), styles["NextH2"]))
        elif line.startswith("### "):
            story.append(Paragraph(esc(line[4:]), styles["Heading3"]))
        elif line.startswith("|"):
            story.append(Preformatted(line, styles["NextCode"]))
        else:
            story.append(Paragraph(esc(line), styles["NextBody"]))
    if code_lines:
        story.append(Preformatted("\n".join(code_lines), styles["NextCode"]))

    png = Path("/tmp/opencode/pqnd-next-visual.png")
    jpg = Path("/tmp/opencode/pqnd-next-visual.jpg")
    subprocess.run(["rsvg-convert", "-w", "700", "-o", str(png), str(SVG)], check=True)
    from PIL import Image as PILImage
    with PILImage.open(png) as source:
        source.convert("RGB").save(jpg, format="JPEG", quality=35, optimize=True, progressive=False)
    with PILImage.open(jpg) as image:
        aspect = image.height / image.width
    story.extend([PageBreak(), Paragraph("Successor mechanisms and fully exposed counted work", styles["NextTitle"])])
    image_height = min(7.4 * aspect, 7.6)
    story.append(Image(str(jpg), width=(image_height / aspect) * inch, height=image_height * inch))
    story.append(Spacer(1, 8))
    story.append(Paragraph(
        f"Main cases: {len(main['cases'])}; main summaries: {len(main['summaries'])}; "
        f"holdout cases: {len(holdout['cases']) if holdout else 0}. Producer-run [pcc:unverified].",
        styles["NextBody"],
    ))

    def footer(canvas, doc):
        canvas.saveState()
        canvas.setFont("Helvetica", 8)
        canvas.drawRightString(letter[0] - 0.55 * inch, 0.35 * inch, f"PQND successor — page {doc.page}")
        canvas.restoreState()

    doc = SimpleDocTemplate(
        str(PDF), pagesize=letter, rightMargin=0.5 * inch, leftMargin=0.5 * inch,
        topMargin=0.45 * inch, bottomMargin=0.5 * inch,
        title="Projective Stern and pivot-reuse PQND",
    )
    doc.build(story, onFirstPage=footer, onLaterPages=footer)


def main() -> None:
    main_data = load(MAIN)
    if main_data is None:
        raise RuntimeError("missing Rust main results.json")
    holdout = load(HOLDOUT)
    build_svg(main_data, holdout)
    build_pdf(main_data, holdout)
    import fitz
    with fitz.open(PDF) as doc:
        pages = len(doc)
        text = "".join(page.get_text() for page in doc)
        images = sum(len(page.get_images()) for page in doc)
    if pages < 2 or "PQND" not in text or images < 1:
        raise RuntimeError("combined PDF validation failed")
    receipt = {
        "schema": "pfrs-lane5-next-visual-receipt/v1",
        "svg": SVG.name,
        "svg_sha256": sha256(SVG),
        "pdf": PDF.name,
        "pdf_sha256": sha256(PDF),
        "pdf_pages": pages,
        "pdf_images": images,
        "report_sha256": sha256(REPORT),
        "main_results_sha256": sha256(MAIN),
        "holdout_results_sha256": sha256(HOLDOUT) if holdout else None,
        "validation": "rsvg-convert succeeded; PyMuPDF found report text and a rendered visual on at least two pages",
        "canonical_graphs": "No curve/isogeny graph changed; this is a lane-local decoder/cost diagram",
    }
    RECEIPT.write_text(json.dumps(receipt, indent=2) + "\n", encoding="utf-8")
    print(json.dumps(receipt, indent=2))


if __name__ == "__main__":
    main()
