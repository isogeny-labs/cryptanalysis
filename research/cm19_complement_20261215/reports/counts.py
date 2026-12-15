"""Render native counts. No arithmetic on the field or the totals."""
from pathlib import Path
import json

import matplotlib.pyplot as plt

rows = [json.loads(line[line.index("{"):])
        for line in Path("../counts-i/tests.stdout").read_text().splitlines()
        if '"systems"' in line]
plt.rcParams.update({"svg.fonttype": "none", "font.size": 10})
fig, ax = plt.subplots(figsize=(6.6, 2.3))
fig.subplots_adjust(left=.18, right=.94, bottom=.23, top=.81)
ax.set_xlim(0, 165000)
ax.set_xticks([0, 50000, 100000, 150000], ["0", "50,000", "100,000", "150,000"])
ax.set_axisbelow(True)
ax.grid(axis="x", color="#e3ebef")
ax.spines[:].set_visible(False)
ax.tick_params(length=0, pad=6, colors="#203852")
for index, (name, color, offset) in enumerate([
    ("F₇ additions", "#14786c", .19), ("F₇ multiplications", "#203852", -.19)
]):
    bars = ax.barh([2+offset, 1+offset, offset],
                   [row["total"][index] for row in rows],
                   color=color, height=.31, label=name)
    ax.bar_label(bars, labels=[f'{row["total"][index]:,}' for row in rows],
                 padding=4, fontsize=9)
ax.set_yticks([2, 1, 0], ["Exhaustive", "Orbit", "Repeat"])
ax.legend(loc="lower center", bbox_to_anchor=(.48, 1.02), ncol=2, frameon=False)
for fmt in ["pdf", "svg", "png"]:
    fig.savefig("counts."+fmt, dpi=150)
svg=Path("counts.svg")
svg.write_text("".join(s.rstrip()+"\n" for s in svg.read_text().splitlines()))
