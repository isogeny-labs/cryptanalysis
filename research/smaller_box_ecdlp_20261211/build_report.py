#!/usr/bin/env python3
"""Layout-only report generator; mathematical rows come from balance_rows.rs."""

import csv
import re
from pathlib import Path

from reportlab import rl_config
from reportlab.lib import colors
from reportlab.lib.enums import TA_CENTER
from reportlab.lib.pagesizes import A4
from reportlab.lib.styles import ParagraphStyle, getSampleStyleSheet
from reportlab.lib.units import cm
from reportlab.graphics import renderSVG
from reportlab.graphics.shapes import Circle, Drawing, Line, PolyLine, String
from reportlab.platypus import (
    PageBreak,
    Paragraph,
    SimpleDocTemplate,
    Spacer,
    Table,
    TableStyle,
)

ROOT = Path(__file__).resolve().parent
with (ROOT / "balance_rows.csv").open(newline="", encoding="ascii") as handle:
    ROWS = list(csv.DictReader(handle))


def make_drawing():
    width, height = 480, 300
    left, bottom, plot_width, plot_height = 55, 45, 385, 205
    drawing = Drawing(width, height)
    drawing.add(String(240, 282, "Conditional time exponents by arity", textAnchor="middle",
                       fontName="Helvetica-Bold", fontSize=14, fillColor=colors.HexColor("#222222")))
    drawing.add(Line(left, bottom, left, bottom + plot_height, strokeColor=colors.black))
    drawing.add(Line(left, bottom, left + plot_width, bottom, strokeColor=colors.black))

    def xmap(m):
        return left + (m - 2) * plot_width / 8

    def ymap(value):
        return bottom + value * plot_height

    for value, label in [(0, "0"), (1 / 3, "1/3"), (2 / 3, "2/3"), (1, "1")]:
        y = ymap(value)
        drawing.add(Line(left - 4, y, left + plot_width, y,
                         strokeColor=colors.HexColor("#dddddd"), strokeWidth=0.5))
        drawing.add(String(left - 9, y - 3, label, textAnchor="end", fontSize=9))
    for m in range(2, 11):
        x = xmap(m)
        drawing.add(Line(x, bottom - 3, x, bottom, strokeColor=colors.black))
        drawing.add(String(x, bottom - 16, str(m), textAnchor="middle", fontSize=9))
    drawing.add(String(left + plot_width / 2, 15, "summand arity m", textAnchor="middle", fontSize=10))
    drawing.add(String(14, bottom + plot_height / 2, "time exponent", fontSize=10,
                       angle=90, textAnchor="middle"))

    candidate = []
    original = []
    for row in ROWS:
        m = int(row["arity"])
        c = int(row["candidate_num"]) / int(row["candidate_den"])
        o = int(row["original_num"]) / int(row["original_den"])
        candidate.extend([xmap(m), ymap(c)])
        original.extend([xmap(m), ymap(o)])
    drawing.add(PolyLine(original, strokeColor=colors.HexColor("#888888"), strokeWidth=2))
    drawing.add(PolyLine(candidate, strokeColor=colors.HexColor("#1f4e79"), strokeWidth=2))
    for row in ROWS:
        m = int(row["arity"])
        c = int(row["candidate_num"]) / int(row["candidate_den"])
        o = int(row["original_num"]) / int(row["original_den"])
        drawing.add(Circle(xmap(m), ymap(c), 2.4, fillColor=colors.HexColor("#1f4e79"),
                           strokeColor=colors.HexColor("#1f4e79")))
        drawing.add(Circle(xmap(m), ymap(o), 2.2, fillColor=colors.HexColor("#888888"),
                           strokeColor=colors.HexColor("#888888")))

    y_third = ymap(1 / 3)
    drawing.add(Circle(xmap(5), y_third, 5, fillColor=colors.white,
                       strokeColor=colors.HexColor("#1f4e79"), strokeWidth=1.5))
    drawing.add(Circle(xmap(6), y_third, 5, fillColor=colors.white,
                       strokeColor=colors.HexColor("#555555"), strokeWidth=1.5))
    drawing.add(String(xmap(5) - 5, y_third + 13, "candidate m=5", textAnchor="end", fontSize=9))
    drawing.add(String(xmap(6) + 5, y_third + 13, "original r=6", fontSize=9))

    drawing.add(Line(300, 270, 322, 270, strokeColor=colors.HexColor("#1f4e79"), strokeWidth=2))
    drawing.add(String(327, 267, "candidate: 2/(m+1)", fontSize=9))
    drawing.add(Line(300, 257, 322, 257, strokeColor=colors.HexColor("#888888"), strokeWidth=2))
    drawing.add(String(327, 254, "original: 2/m", fontSize=9))
    return drawing


def normalize_pdf_ascii(data):
    """Canonicalize whitespace and rebuild stream lengths and xref offsets."""
    if (
        len(data) >= 14
        and data[9:10] == b"%"
        and any(byte >= 128 for byte in data[10:14])
    ):
        data = data[:9] + b"%%%%%" + data[14:]
    data = data.replace(b"\r\n", b"\n")
    data = re.sub(rb"[ \t]+\n", b"\n", data)

    def fix_stream_length(match):
        content = match.group(2) + b"~>"
        return (
            match.group(1)
            + str(len(content)).encode("ascii")
            + b"\n>>\nstream\n"
            + content
            + b"endstream"
        )

    data = re.sub(
        rb"(/Length )\d+\n>>\nstream\n(.*?)~>endstream",
        fix_stream_length,
        data,
        flags=re.DOTALL,
    )
    xref_at = data.index(b"xref\n")
    prefix = data[:xref_at]
    objects = {
        int(match.group(1)): match.start()
        for match in re.finditer(rb"(?m)^(\d+) 0 obj\n", prefix)
    }
    if sorted(objects) != list(range(1, 13)):
        raise ValueError("unexpected ReportLab object table")
    trailer_at = data.index(b"trailer\n", xref_at)
    startxref_at = data.index(b"startxref\n", trailer_at)
    trailer = data[trailer_at:startxref_at]
    xref_lines = [b"xref\n", b"0 13\n", b"0000000000 65535 f \n"]
    xref_lines.extend(
        f"{objects[number]:010d} 00000 n \n".encode("ascii")
        for number in range(1, 13)
    )
    xref = b"".join(xref_lines)
    xref_offset = len(prefix) + len(xref)
    return (
        prefix
        + xref
        + trailer
        + f"startxref\n{xref_offset}\n%%EOF\n".encode("ascii")
    )


def header_footer(canvas, doc):
    canvas.saveState()
    canvas.setFont("Helvetica", 8)
    canvas.setFillColor(colors.HexColor("#666666"))
    canvas.drawString(doc.leftMargin, A4[1] - 1.2 * cm, "Smaller-box ECDLP research record")
    canvas.drawRightString(A4[0] - doc.rightMargin, 1.1 * cm, f"Page {doc.page}")
    canvas.restoreState()


def build_pdf(drawing):
    # Compressed ASCII85 streams keep the PDF compact and text-upload safe.
    rl_config.wrapA85 = 1
    styles = getSampleStyleSheet()
    styles["Normal"].fontName = "Helvetica"
    styles["Normal"].fontSize = 9.5
    styles["Normal"].leading = 14
    styles["Normal"].spaceAfter = 7
    for name in ("Title", "Heading1", "Heading2"):
        styles[name].fontName = "Helvetica-Bold"
        styles[name].textColor = colors.HexColor("#222222")
    styles["Title"].fontSize = 21
    styles["Title"].leading = 25
    styles["Title"].alignment = TA_CENTER
    styles["Heading1"].fontSize = 14
    styles["Heading1"].spaceBefore = 10
    styles["Heading1"].spaceAfter = 7
    code = ParagraphStyle("Code", parent=styles["Normal"], fontName="Courier", fontSize=8.5,
                          leading=12, leftIndent=14, backColor=colors.HexColor("#f5f5f5"))
    caption = ParagraphStyle("Caption", parent=styles["Normal"], fontSize=8.5,
                             alignment=TA_CENTER, textColor=colors.HexColor("#555555"))

    story = [
        Paragraph("Smaller-box arbitrary-X balance for prime-field ECDLP", styles["Title"]),
        Spacer(1, 0.4 * cm),
        Paragraph("Research candidate and executable controls - draft PR #2582", caption),
        Paragraph("Status: [pcc:unverified]. This is not a verified theorem, an independent validation, or a practical attack on a deployed curve.", styles["Normal"]),
        Paragraph("1. Question and prior art", styles["Heading1"]),
        Paragraph("The candidate reduces the summand arity needed for a fixed asymptotic exponent by choosing a smaller short interval. Kaarelson's fixed-arity work already states expected time p^(2/r+o(1)); arity six therefore already gives cube-root time. The contribution under study is lower arity and arbitrary-X accounting, not a new exponent set.", styles["Normal"]),
        Paragraph("2. Conditional balance", styles["Heading1"]),
        Paragraph("For X = p^alpha, decomposition cost D = p^o(1), and usable decomposition probability q = p^o(1) X^m/p, collecting about X relations costs pD/X^(m-1). Sparse linear algebra is charged as X^(2+o(1)).", styles["Normal"]),
        Paragraph("1 - (m-1)alpha = 2alpha, hence alpha = 1/(m+1).<br/>X = p^(1/(m+1)); T = p^(2/(m+1)+o(1)); M = p^(1/(m+1)+o(1)).", code),
        Paragraph("At m=5 this gives X=p^(1/6), T=p^(1/3+o(1)), and M=p^(1/6+o(1)). All coverage, decomposition, rank, and recovery prerequisites remain explicit obligations.", styles["Normal"]),
        drawing,
        Paragraph("Figure 1. Exact rows emitted by the Rust module. Candidate arity five and original arity six coincide at exponent 1/3.", caption),
        Paragraph("3. Averaged-energy input", styles["Heading1"]),
        Paragraph("The proposed bound is average_u E_m(F(u)) &lt;= Theta_m X^m + 2*4^m*D'_(2m)*X^(2m)/(p-1), with Theta_m=(2m-1)!!*4^m. At the balance, X^(2m)/p = X^(m-1), so fixed-m averaged energy is O_m(X^m). Cauchy-Schwarz then supplies the desired Omega_m(X^m) sum support for good dilations. This analytic implication is not proved by toy enumeration.", styles["Normal"]),
        Paragraph("4. Executable controls", styles["Heading1"]),
    ]
    table_data = [
        ["Control", "Exact result"],
        ["Standalone tests", "10 passed; strict standalone Clippy clean"],
        ["Module SHA-256", "266190e2696013b9db74283157f089a47f20b672e483be5bf5616c33bf15786f"],
        ["Energy formula", "p=101, X=2, m=5, D'=1 gives 774668288/25"],
        ["Toy curve", "y^2=x^3+x+1 over F_5; group order 9"],
        ["Toy energy at X=4", "Six-point factor base; E_2=154 at all four dilations"],
        ["Toy coverage", "All 9 sums; Cauchy bound 648/77, ceiling 9"],
        ["Negative control", "X=1, dilation 1: empty base, energy/support zero"],
    ]
    table = Table(table_data, colWidths=[4.0 * cm, 12.0 * cm], repeatRows=1)
    table.setStyle(TableStyle([
        ("FONTNAME", (0, 0), (-1, 0), "Helvetica-Bold"),
        ("FONTNAME", (0, 1), (-1, -1), "Helvetica"),
        ("FONTSIZE", (0, 0), (-1, -1), 8),
        ("LEADING", (0, 0), (-1, -1), 10),
        ("LINEABOVE", (0, 0), (-1, 0), 1.2, colors.black),
        ("LINEBELOW", (0, 0), (-1, 0), 0.7, colors.black),
        ("LINEBELOW", (0, -1), (-1, -1), 1.2, colors.black),
        ("TOPPADDING", (0, 0), (-1, -1), 5),
        ("BOTTOMPADDING", (0, 0), (-1, -1), 5),
        ("VALIGN", (0, 0), (-1, -1), "TOP"),
    ]))
    story.extend([
        table,
        Paragraph("These are producer-run controls, not independent verification. The initial failed compile, the n=1 root bug, and the corrected toy hand calculation are retained in REPORT.md.", styles["Normal"]),
        Paragraph("5. Remaining obligations", styles["Heading1"]),
        Paragraph("The general arbitrary-X Lean wrappers must be propagated and compiled; the analytic coverage hypotheses must be discharged; five-summand p^o(1) decomposition at the smaller box must be established; tagged planted-diagonal rank, arbitrary-order recovery, target descent, and final verification must be proved; the full suite build/tests/Clippy must run; and independent mathematical and prior-art review remains absent.", styles["Normal"]),
        Paragraph("The locked ECDLP lead atlas could not be read substantively, so no literature-wide novelty or absence claim is made. The auxiliary-torus PR is separate and unchanged.", styles["Normal"]),
        Paragraph("6. Reproduction", styles["Heading1"]),
        Paragraph("rustc --edition=2024 --test suite/src/cryptanalysis/smaller_box.rs -o smaller_box_tests<br/>./smaller_box_tests<br/>rustc --edition=2024 research/smaller_box_ecdlp_20261211/src/balance_rows.rs -o balance_rows<br/>./balance_rows &gt; research/smaller_box_ecdlp_20261211/balance_rows.csv<br/>python3 research/smaller_box_ecdlp_20261211/build_report.py", code),
        Paragraph("Full-suite build, module-test, and Clippy gates remain unrun because this runtime has no usable complete checkout. No merge or automatic merge is implied.", styles["Normal"]),
    ])
    output = ROOT / "REPORT.pdf"
    doc = SimpleDocTemplate(str(output), pagesize=A4, leftMargin=2.2 * cm, rightMargin=2.2 * cm,
                            topMargin=2.0 * cm, bottomMargin=2.0 * cm, pageCompression=1,
                            invariant=1, title="Smaller-box ECDLP research record",
                            author="Isogeny Labs research draft")
    doc.build(story, onFirstPage=header_footer, onLaterPages=header_footer)
    data = normalize_pdf_ascii(output.read_bytes())
    data.decode("ascii")
    output.write_bytes(data)


def main():
    drawing = make_drawing()
    renderSVG.drawToFile(drawing, str(ROOT / "balance.svg"), title="Smaller-box exponent comparison")
    svg_path = ROOT / "balance.svg"
    svg = svg_path.read_text(encoding="ascii")
    svg = svg.replace("</svg>", "<!-- Source: suite/src/cryptanalysis/smaller_box.rs; rows: balance_rows.csv; generator: src/balance_rows.rs -->\n</svg>")
    svg_path.write_text(svg, encoding="ascii")
    build_pdf(drawing)


if __name__ == "__main__":
    main()
