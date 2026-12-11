#!/usr/bin/env python3
"""Render the exploratory genus-2 lever pilot without retyping its outputs."""
import json
from pathlib import Path
from reportlab.lib.pagesizes import A4
from reportlab.lib.units import mm
from reportlab.pdfgen import canvas

D = Path(__file__).resolve().parent
rows = [json.loads(line) for line in (D / "pilot-runs.jsonl").read_text().splitlines()]
c = canvas.Canvas(str(D / "pilot-report.pdf"), pagesize=A4)
w, h = A4
y = h - 18 * mm
c.setFont("Helvetica-Bold", 14)
c.drawString(16 * mm, y, "Genus-2 lever pilot (historical seed 1)")
y -= 9 * mm
c.setFont("Helvetica", 9)
for text in [
    "Exploratory screen only; [pcc:unverified]. Fresh validation uses a different seed panel.",
    "All 16 walk/comb/fast/decomposition solves at 16/20/24 bits verified.",
    "The three 28-bit walk arms were refused by the 30,000-place cap; both decomposition arms verified.",
    "The fresh protocol therefore uses a 50,000-place cap for both arms.",
]:
    for line in __import__("textwrap").wrap(text, 100):
        c.drawString(16 * mm, y, line)
        y -= 4.5 * mm
    y -= 2 * mm
y -= 2 * mm
c.setFont("Courier-Bold", 7.5)
c.drawString(16 * mm, y, "nb  arm         exit  Nbits  wall_s    engine_s  rows    group_ops   LA_mulmods")
y -= 4 * mm
c.setFont("Courier", 7.5)
for r in rows:
    rep = r["report"]
    ic = rep.get("index_calculus") or {}
    la = (rep.get("linear_algebra") or {}).get("stats") or {}
    line = (f"{r['nb']:2d}  {r['arm']:11s}  {str(r['exit']):4s}  "
            f"{str((rep.get('group') or {}).get('n_bits', '-')):5s}  "
            f"{r['external_wall_seconds']:8.4f}  {rep.get('seconds_total', 0):9.4f}  "
            f"{str((rep.get('relations') or {}).get('total', '-')):6s}  "
            f"{str(ic.get('group_ops', '-')):9s}  {str(la.get('mulmods', '-')):>12s}")
    c.drawString(16 * mm, y, line)
    y -= 3.6 * mm
c.setFont("Helvetica", 8)
c.drawString(16 * mm, 12 * mm, "Raw evidence: pilot-runs.jsonl; protocol: PILOT.md")
c.save()
print(D / "pilot-report.pdf")
