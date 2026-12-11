#!/usr/bin/env python3
"""Build lane9b REPORT.pdf from REPORT.md and mapping.svg with Typst.

Non-arithmetic report glue only. The Markdown-to-Typst conversion supports the
headings, lists, code spans and pipe tables used by this report. Mathematical
notation is preserved as escaped text rather than recomputed.
"""
import pathlib
import re
import shutil
import subprocess
import sys

HERE = pathlib.Path(__file__).resolve().parent
SRC = HERE / "REPORT.md"
TYP = HERE / "REPORT.typ"
PDF = HERE / "REPORT.pdf"
IMG = "mapping.svg"
ESCAPE_CHARS = ["#", "*", "_", "[", "]", "<", ">", "@"]
LATEX_TEXT = [
    ("\\mathbb F", "𝔽"), ("\\mathbb Q", "ℚ"), ("\\mathbb P", "ℙ"),
    ("\\operatorname{range}", "range"), ("\\operatorname{ord}", "ord"),
    ("\\operatorname{contr}", "contr"), ("\\not\\equiv", "≢"),
    ("\\equiv", "≡"), ("\\ne", "≠"), ("\\le", "≤"), ("\\pm", "±"),
    ("\\chi", "χ"), ("\\langle", "⟨"), ("\\rangle", "⟩"),
    ("\\sum", "Σ"), ("\\to", "→"), ("\\perp", "⊥"), ("\\cap", "∩"),
    ("\\subset", "⊂"), ("\\times", "×"), ("\\mu", "μ"), ("\\alpha", "α"),
    ("\\quad", " "), ("\\%", "%"), ("\\{", "{"), ("\\}", "}"),
    ("\\ ", " "), ("$", ""),
]


def inline(s: str) -> str:
    parts = re.split(r"(`[^`]*`)", s)
    out = []
    for p in parts:
        if len(p) >= 2 and p.startswith("`") and p.endswith("`"):
            out.append(p)
            continue
        q = p
        for ch in ESCAPE_CHARS:
            q = q.replace(ch, "\\" + ch)
        q = re.sub(r"\\\*\\\*(.+?)\\\*\\\*", r"*\1*", q)
        for old, new in LATEX_TEXT:
            q = q.replace(old, new)
        out.append(q)
    return "".join(out)


def convert_table(block: list[str]) -> str:
    rows = []
    for line in block:
        cells = [c.strip() for c in line.strip().strip("|").split("|")]
        if all(re.fullmatch(r":?-{2,}:?", c) for c in cells):
            continue
        rows.append(cells)
    ncol = max(len(r) for r in rows)
    lines = ["#table(", "  columns: (" + ", ".join(["1fr"] * ncol) + "),",
             "  align: left,", "  stroke: 0.4pt + rgb(\"#9ca3af\"),",
             "  inset: 5pt,"]
    for i, row in enumerate(rows):
        cells = [inline(c) for c in row]
        if i == 0:
            cells = ["*" + c + "*" for c in cells]
        while len(cells) < ncol:
            cells.append("")
        cells = ["[" + c + "]" for c in cells]
        lines.append("  " + ", ".join(cells) + ",")
    lines.append(")")
    return "\n".join(lines)


def convert(md: str) -> str:
    out = []
    lines = md.split("\n")
    i = 0
    in_code = False
    while i < len(lines):
        line = lines[i]
        if line.strip().startswith("```"):
            in_code = not in_code
            out.append(line)
            i += 1
            continue
        if in_code:
            out.append(line)
            i += 1
            continue
        if line.startswith("|"):
            block = []
            while i < len(lines) and lines[i].startswith("|"):
                block.append(lines[i])
                i += 1
            out.append(convert_table(block))
            continue
        m = re.match(r"^(#{1,6})\s+(.*)$", line)
        if m:
            out.append("=" * len(m.group(1)) + " " + inline(m.group(2)))
            i += 1
            continue
        m = re.match(r"^(\s*)([-]|\d+\.)\s+(.*)$", line)
        if m:
            indent, marker, rest = m.groups()
            out.append(indent + marker + " " + inline(rest))
            i += 1
            continue
        out.append(inline(line))
        i += 1
    return "\n".join(out)


def main() -> int:
    typst = sys.argv[1] if len(sys.argv) > 1 else shutil.which("typst")
    if not typst:
        print("typst binary not found; pass it as argv[1]", file=sys.stderr)
        return 2
    body = convert(SRC.read_text())
    header = (
        '#set page(paper: "a4", margin: 1.7cm)\n'
        "#set text(size: 8.8pt, lang: \"en\")\n"
        "#set par(leading: 0.60em)\n"
        "#show heading: it => block(above: 0.9em, below: 0.5em, it)\n\n"
    )
    figure = (
        "\n\n#pagebreak()\n= Interface diagram\n\n"
        f"#image(\"{IMG}\", width: 100%)\n"
    )
    TYP.write_text(header + body + figure)
    result = subprocess.run(
        [typst, "compile", str(TYP), str(PDF), "--root", str(HERE)],
        capture_output=True,
        text=True,
    )
    if result.stdout.strip():
        print(result.stdout.strip())
    if result.stderr.strip():
        print(result.stderr.strip(), file=sys.stderr)
    if result.returncode != 0:
        return result.returncode
    print(f"wrote {PDF.name} ({PDF.stat().st_size} bytes), {TYP.stat().st_size} bytes typst source")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
