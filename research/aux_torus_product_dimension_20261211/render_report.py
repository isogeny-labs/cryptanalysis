#!/usr/bin/env python3
"""Build the concise ASCII-safe report PDF from already-produced result rows.

This is presentation glue only: all mathematical controls are in the Rust
example.  The binary intermediate is removed after ASCIIHex encoding.
"""

import binascii
import re
from pathlib import Path

import pikepdf
from reportlab.lib import colors
from reportlab.lib.pagesizes import A4
from reportlab.lib.styles import ParagraphStyle, getSampleStyleSheet
from reportlab.lib.units import mm
from reportlab.platypus import (
    Flowable,
    PageBreak,
    Paragraph,
    SimpleDocTemplate,
    Spacer,
    Table,
    TableStyle,
)

ROOT = Path(__file__).resolve().parent
OUT = ROOT / "REPORT.pdf"
TEMP = ROOT / "REPORT.binary.pdf"


class BarrierDiagram(Flowable):
    def __init__(self, width=500, height=235):
        super().__init__()
        self.width = width
        self.height = height

    def box(self, canvas, x, y, w, h, title, lines):
        canvas.setStrokeColor(colors.HexColor("#666666"))
        canvas.setFillColor(colors.HexColor("#f7f7f7"))
        canvas.rect(x, y, w, h, fill=1, stroke=1)
        canvas.setFillColor(colors.HexColor("#222222"))
        canvas.setFont("Helvetica-Bold", 7.5)
        canvas.drawCentredString(x + w / 2, y + h - 13, title)
        canvas.setFont("Helvetica", 7)
        for i, line in enumerate(lines):
            canvas.drawCentredString(x + w / 2, y + h - 27 - 11 * i, line)

    def arrow(self, canvas, x1, y1, x2, y2):
        canvas.setStrokeColor(colors.HexColor("#555555"))
        canvas.line(x1, y1, x2, y2)
        canvas.line(x2, y2, x2 - 4, y2 + 2)
        canvas.line(x2, y2, x2 - 4, y2 - 2)

    def draw(self):
        c = self.canv
        c.setFont("Helvetica-Bold", 13)
        c.drawCentredString(self.width / 2, self.height - 12, "Auxiliary-torus relation-solving barrier")
        c.setFont("Helvetica", 7.5)
        c.drawCentredString(self.width / 2, self.height - 25, "P-256: factor-base availability does not imply a cheap coupled solver")
        top = self.height - 93
        self.box(c, 5, top, 135, 55, "Field structure", ["v2(p+1) = 96", "N = 2^s, s <= 96"])
        self.box(c, 180, top, 135, 55, "Factor base", ["X_N = {u : T_N(u)=1}", "B approximately N/4"])
        self.box(c, 355, top, 140, 55, "Semaev system", ["S_(m+1) = 0", "H_N(x_i) = 0"])
        self.arrow(c, 140, top + 28, 175, top + 28)
        self.arrow(c, 315, top + 28, 350, top + 28)
        mid = top - 88
        self.box(c, 45, mid, 185, 58, "Determinantal model", ["norm degree = h^m", "matrix dimension >= h^m", "proof, scoped"])
        self.box(c, 270, mid, 185, 58, "Exact enumeration", ["B^(m-1) leaves/target", "total O~(n+B^2)", "no Pollard crossover"])
        self.arrow(c, 385, top, 160, mid + 58)
        self.arrow(c, 420, top, 390, mid + 58)
        c.setFont("Helvetica-Bold", 7.5)
        c.drawString(45, mid - 18, "P-256 extrapolation, m=5, B=n^(1/6), log2 work")
        c.setFont("Helvetica", 7)
        c.drawString(45, mid - 37, "Pollard rho")
        c.setFillColor(colors.HexColor("#777777"))
        c.rect(145, mid - 44, 95, 10, fill=1, stroke=0)
        c.setFillColor(colors.HexColor("#222222"))
        c.drawString(250, mid - 37, "128.33 group operations")
        c.drawString(45, mid - 56, "Torus leaves")
        c.setFillColor(colors.HexColor("#bbbbbb"))
        c.rect(145, mid - 63, 190, 10, fill=1, stroke=1)
        c.setFillColor(colors.HexColor("#222222"))
        c.drawString(345, mid - 56, "256.00 leaves")
        c.setFont("Helvetica", 6.5)
        c.drawString(45, mid - 77, "Toy norms: 93/109, 472/501, 2865/2917 nonzero; all attain degree 4h^3.")


def styles():
    s = getSampleStyleSheet()
    s.add(ParagraphStyle(name="ReportTitle", parent=s["Title"], fontName="Times-Bold", fontSize=17, leading=21, alignment=0, spaceAfter=5))
    s.add(ParagraphStyle(name="Subtitle", parent=s["Normal"], fontName="Helvetica", fontSize=8, leading=11, textColor=colors.HexColor("#555555"), spaceAfter=8))
    s.add(ParagraphStyle(name="H", parent=s["Heading2"], fontName="Times-Bold", fontSize=12, leading=15, spaceBefore=8, spaceAfter=5, borderWidth=0, borderPadding=0))
    s.add(ParagraphStyle(name="BodySmall", parent=s["BodyText"], fontName="Times-Roman", fontSize=9.2, leading=12.4, spaceAfter=5))
    s.add(ParagraphStyle(name="BulletSmall", parent=s["BodyText"], fontName="Times-Roman", fontSize=8.8, leading=11.5, leftIndent=12, bulletIndent=3, spaceAfter=3))
    s.add(ParagraphStyle(name="CaptionSmall", parent=s["Normal"], fontName="Helvetica", fontSize=7, leading=9, textColor=colors.HexColor("#555555"), spaceAfter=6))
    s.add(ParagraphStyle(name="CodeSmall", parent=s["Normal"], fontName="Courier", fontSize=6.7, leading=8.5, backColor=colors.HexColor("#f5f5f5"), leftIndent=6, rightIndent=6, spaceAfter=4))
    s.add(ParagraphStyle(name="ReferenceSmall", parent=s["Normal"], fontName="Times-Roman", fontSize=8.2, leading=10.5, leftIndent=14, firstLineIndent=-14, spaceAfter=3))
    return s


def p(text, style):
    return Paragraph(text, style)


def table(rows, widths, font=7.5):
    t = Table(rows, colWidths=widths, repeatRows=1)
    t.setStyle(TableStyle([
        ("FONTNAME", (0, 0), (-1, 0), "Helvetica-Bold"),
        ("FONTNAME", (0, 1), (-1, -1), "Helvetica"),
        ("FONTSIZE", (0, 0), (-1, -1), font),
        ("LINEABOVE", (0, 0), (-1, 0), 1.0, colors.HexColor("#333333")),
        ("LINEBELOW", (0, 0), (-1, 0), 0.6, colors.HexColor("#333333")),
        ("LINEBELOW", (0, -1), (-1, -1), 1.0, colors.HexColor("#333333")),
        ("TOPPADDING", (0, 0), (-1, -1), 3),
        ("BOTTOMPADDING", (0, 0), (-1, -1), 3),
        ("VALIGN", (0, 0), (-1, -1), "TOP"),
    ]))
    return t


def build_binary():
    s = styles()
    doc = SimpleDocTemplate(str(TEMP), pagesize=A4, leftMargin=17 * mm, rightMargin=17 * mm, topMargin=15 * mm, bottomMargin=16 * mm, title="Auxiliary-Torus Product-Dimension Audit", author="Research artifact", invariant=True)
    story = [
        p("Auxiliary-Torus Summation-Polynomial Index Calculus for Prime-Field ECDLP", s["ReportTitle"]),
        p("A scoped negative result, P-256 cost audit, and deterministic toy-field controls | 2026-12-11 | full argument in REPORT.md", s["Subtitle"]),
        BarrierDiagram(),
        p("Figure 1. The factor base exists on P-256; the obstruction is relation solving. Measurements and extrapolation are separated.", s["CaptionSmall"]),
        p("Abstract", s["H"]),
        p("The auxiliary torus gives an explicit factor base when a large smooth divisor of p+1 exists. P-256 is attractive because 2^96 divides p+1. This audit asks whether the same Chebyshev tower also solves Semaev relations below Pollard-rho cost. The answer is negative in two precise models: coefficient-linear determinantal norm formulas have dimension at least h^m, and exact Chebyshev enumeration leads to total work O~(n+B^2), hence O~(n) after optimization. No deployed-curve attack or universal impossibility theorem is claimed.", s["BodySmall"]),
        p("At m=5 and B=n^(1/6), P-256 admits the required torus, but exact enumeration entails about 2^256 leaf searches, versus about 2^128.33 expected Pollard group operations. The failure is therefore not factor-base availability; it is the coupled multivariate solver.", s["BodySmall"]),
        p("1. Scope and closest prior work", s["H"]),
        p("The instance is the full prime-order subgroup with a uniformly sampled scalar and public curve parameters. Weak curves, auxiliary inputs, biased scalars, quantum algorithms, and galactic crossovers are excluded. Costs include failed targets, precomputation, memory, sparse linear algebra, and single-target accounting. The baseline is parallel distinguished-point Pollard rho in the same field-operation model.", s["BodySmall"]),
        p("Semaev introduced summation polynomials [1]. Petit-Kosters-Messeng introduced composed-map prime-field factor bases [2], so the torus factor base is not claimed as new. Amadori-Pintore-Sala and Kudo et al. studied one-system prime-field variants and their limits [3,4]. Sparse-resultant theory supplies the mixed-volume interpretation [5]. Kaarelson and Akshima et al. use different asymptotic machinery and publish crossovers far beyond deployed curves [6,7]; they are outside this practical comparison.", s["BodySmall"]),
        PageBreak(),
        p("2. Two rigorous obstructions", s["H"]),
        p("Theorem 1 (grid-norm determinantal barrier). Let H be monic and separable of degree h. For a relation polynomial F with indeterminate coefficients, the product of F over the m-fold root grid of H is homogeneous of degree h^m in those coefficients. Therefore a k-by-k determinant with affine-linear entries in the coefficients cannot represent this norm, or a nonzero polynomial multiple of it, unless k >= h^m. Proof: each grid evaluation is linear, the product has h^m factors, and a k-by-k determinant has degree at most k.", s["BodySmall"]),
        p("Scope: this rules out small coefficient-explicit Macaulay/toric determinantal formulas for the full norm. It does not lower-bound an arbitrary straight-line program, a numeric determinant evaluation, or a specialized zero-test.", s["BodySmall"]),
        p("Theorem 2 (exact enumeration cost). Prefix the first m-1 coordinates by the B valid curve x-coordinates. At each of B^(m-1) leaves, form the constant-degree Semaev polynomial in the last coordinate and compute gcd(f, T_N-1) by reducing the Chebyshev tower modulo f. This is complete for both successful and unsuccessful targets and costs O~(B^(m-1)) per target. Under the standard uniform-decomposition heuristic, collecting B relations and performing sparse linear algebra costs O~(n+B^2). The optimized total is O~(n), versus O~(sqrt(n)) for Pollard rho.", s["BodySmall"]),
        table([
            ["Relation solver", "Requirement for a positive result"],
            ["Any Pollard exponent improvement", "gamma < m-3"],
            ["Cube-root algorithm", "gamma <= m-5"],
            ["Exact Chebyshev enumeration", "gamma = m-1; total O~(n)"],
        ], [67 * mm, 100 * mm]),
        p("3. Exact toy measurements", s["H"]),
        table([
            ["p", "N", "h", "B", "degree 4h^3", "nonzero", "density", "leaves"],
            ["139", "4", "3", "1", "108", "93/109", "85.32%", "1"],
            ["503", "8", "5", "3", "500", "472/501", "94.21%", "9"],
            ["2927", "16", "9", "5", "2916", "2865/2917", "98.22%", "25"],
        ], [14 * mm, 11 * mm, 11 * mm, 11 * mm, 29 * mm, 27 * mm, 22 * mm, 19 * mm]),
        p("For m=3, the target-parametric norm is the product of S4 over the full torus grid. Every case attains the degree bound. Fresh targets outside the interpolation set match direct products. Every modular-gcd leaf root set matches direct membership evaluation. Constructed relations are recovered at targets 400 (N=8) and 2849 (N=16); N=4 has only one factor-base point and no three-point control. Density is measured evidence against a compact explicit norm, not a general lower bound for a numeric zero-test.", s["BodySmall"]),
        PageBreak(),
        p("4. P-256 benchmark and generalization", s["H"]),
        table([
            ["Quantity", "Torus exact enumeration", "Pollard rho"],
            ["Dominant work", "about 2^256 leaves", "about 2^128.33 group ops"],
            ["Factor-base size", "B=n^(1/6), log2 B=42.67", "not applicable"],
            ["Attempts", "log2 A about 85.33", "random walk"],
            ["Leaves per attempt", "log2(B^4) about 170.67", "not applicable"],
            ["Linear algebra", "O~(B^2)", "collision recovery"],
            ["Memory", ">=203.19 TiB per 32-byte coordinate", "tunable DP server storage"],
            ["Crossover", "none: O~(n)", "baseline O~(sqrt(n))"],
        ], [40 * mm, 75 * mm, 52 * mm], font=7.1),
        p("At this balance N is approximately 4B, so log2 N is 44.67, below P-256's 96-bit tower capacity. About 45 constant-degree modular squarings per leaf are additional. A coefficient-linear determinantal norm would have dimension at least h^5, about 2^218.3 rows in the stated model. Parallelizing leaves changes wall time, not total work.", s["BodySmall"]),
        p("The same obstruction applies to P-521 despite p+1=2^521, and to other smooth torus divisors. Shorter towers on P-384 and secp256k1 merely restrict factor-base availability. P-224 and Curve25519 have no nontrivial power-of-two torus. No P-256-specific weakness is identified.", s["BodySmall"]),
        p("5. Reproduction and limitations", s["H"]),
        p("The primary artifact is a dependency-free Rust example. Six tests pass; test and release builds are warning-free; strict Clippy and rustfmt pass; output is deterministic. No full-suite build, Lean declaration, PCC verdict, or timing benchmark is claimed. The central theorem has a complete paper proof; its Lean formalization remains open.", s["BodySmall"]),
        p("clippy-driver --edition=2021 --test -D warnings suite/examples/aux_torus_product_dimension.rs -o /tmp/t<br/>/tmp/t<br/>clippy-driver --edition=2021 -D warnings suite/examples/aux_torus_product_dimension.rs -O -o /tmp/r<br/>/tmp/r", s["CodeSmall"]),
        p("The SVG is the canonical explanatory diagram. This PDF is a concise presentation of REPORT.md; the Markdown report carries the complete derivation and all 14 references. VALIDATION.md records corrected failed checks and the final visual inspection.", s["BodySmall"]),
        p("6. References", s["H"]),
    ]
    refs = [
        "[1] I. Semaev. Summation polynomials and the discrete logarithm problem on elliptic curves. IACR ePrint 2004/031, 2004.",
        "[2] C. Petit, M. Kosters, and A. Messeng. Algebraic approaches for the elliptic curve discrete logarithm problem over prime fields. PKC 2016.",
        "[3] A. Amadori, F. Pintore, and M. Sala. On the discrete logarithm problem for prime-field elliptic curves. Finite Fields and Their Applications 51, 2018.",
        "[4] M. Kudo, Y. Yokota, Y. Takahashi, and M. Yasuda. Acceleration of index calculus for solving ECDLP over prime fields and its limitation. 2018.",
        "[5] J. Canny and I. Z. Emiris. A subdivision-based algorithm for the sparse resultant. Journal of the ACM 47, 2000; see also Checa-Emiris-Konaxis, arXiv:2602.13039, 2026.",
        "[6] K. Kaarelson. A Fast Algorithm for Elliptic-Curve Discrete Logarithms. Research repository, 2026.",
        "[7] Akshima et al. A Subexponential Time Algorithm for Elliptic Curve Discrete Logarithm. IACR ePrint 2026/3187, 2026.",
        "[8] P. C. van Oorschot and M. J. Wiener. Parallel collision search with cryptanalytic applications. Journal of Cryptology 12, 1999.",
        "[9] Certicom Research. SEC 2: Recommended Elliptic Curve Domain Parameters, v2.0, 2010; RFC 7748, 2016.",
    ]
    story.extend(p(r, s["ReferenceSmall"]) for r in refs)
    doc.build(story)


def ascii_safe_wrap():
    pdf = pikepdf.Pdf.open(TEMP)
    for obj in pdf.objects:
        if not hasattr(obj, "get_raw_stream_buffer"):
            continue
        try:
            raw = bytes(obj.get_raw_stream_buffer())
        except pikepdf.PdfError:
            continue
        old = obj.get("/Filter", None)
        filters = [] if old is None else (list(old) if isinstance(old, pikepdf.Array) else [old])
        if filters and str(filters[0]) == "/ASCIIHexDecode":
            continue
        encoded = binascii.hexlify(raw) + b">"
        new_filters = pikepdf.Array([pikepdf.Name("/ASCIIHexDecode")] + filters)
        parms = obj.get("/DecodeParms", None)
        if parms is None:
            new_parms = None
        else:
            old_parms = list(parms) if isinstance(parms, pikepdf.Array) else [parms]
            new_parms = pikepdf.Array([pikepdf.Dictionary()] + old_parms)
        obj.write(encoded, filter=new_filters, decode_parms=new_parms)
    pdf.save(OUT, qdf=True, object_stream_mode=pikepdf.ObjectStreamMode.disable, compress_streams=False, normalize_content=False, deterministic_id=True)
    pdf.close()
    data = OUT.read_bytes()
    for i, value in enumerate(data):
        if value >= 128:
            # ReportLab/pikepdf use a four-byte binary header comment. Replace it
            # with a same-length ASCII comment so xref offsets do not move.
            assert data[i - 1] == 0x0A or i < 32
            start = data.rfind(b"%", 0, i)
            assert start >= 0 and i - start < 4
            data = data[:start] + b"%----" + data[start + 5 :]
            break
    assert max(data) < 128 and b"\r" not in data
    OUT.write_bytes(data)


def wrap_streams_and_reindex(data):
    """Wrap ASCII text streams, update lengths, and rebuild xref offsets."""
    text = data.decode("ascii")
    length_updates = {}
    stream_pattern = re.compile(
        r"(?ms)^(?P<object>\d+) 0 obj\n(?P<header>.*?)^stream\n(?P<payload>.*?)^endstream"
    )

    def wrap(match):
        payload = match.group("payload").replace("\n", "")
        wrapped = "".join(payload[i : i + 76] + "\n" for i in range(0, len(payload), 76))
        length_ref = re.search(r"/Length (\d+) 0 R", match.group("header"))
        if length_ref:
            length_updates[int(length_ref.group(1))] = len(wrapped)
        return f"{match.group('object')} 0 obj\n{match.group('header')}stream\n{wrapped}endstream"

    text = stream_pattern.sub(wrap, text)
    for object_id, length in length_updates.items():
        text = re.sub(
            rf"(?m)^{object_id} 0 obj\n\d+\n(?=endobj)",
            f"{object_id} 0 obj\n{length}\n",
            text,
        )
    offsets = {
        int(match.group(1)): match.start()
        for match in re.finditer(r"(?m)^(\d+) 0 obj\n", text)
    }
    prefix, rest = text.split("xref\n", 1)
    count_line, rest = rest.split("\n", 1)
    count = int(count_line.split()[1])
    _, trailer = rest.split("trailer", 1)
    entries = ["0000000000 65535 f "]
    entries.extend(f"{offsets[i]:010d} 00000 n " for i in range(1, count))
    xref_offset = len(prefix)
    text = prefix + "xref\n" + f"0 {count}\n" + "\n".join(entries) + "\ntrailer" + trailer
    text = re.sub(r"startxref\n\d+", f"startxref\n{xref_offset}", text)
    data = text.encode("ascii")
    assert max(len(line) for line in data.splitlines()) < 2000
    return data


def main():
    build_binary()
    ascii_safe_wrap()
    TEMP.unlink()
    OUT.write_bytes(wrap_streams_and_reindex(OUT.read_bytes()))
    print(f"wrote {OUT} ({OUT.stat().st_size} ASCII-only bytes)")


if __name__ == "__main__":
    main()
