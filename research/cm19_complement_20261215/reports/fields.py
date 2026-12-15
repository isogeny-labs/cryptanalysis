"""Plot recorded fixed-vector counts, restricted to the labelled degrees."""
import json
from pathlib import Path

import matplotlib.pyplot as plt
from matplotlib.patches import Rectangle

raw = Path("../fields-m/tests.stdout").read_text().splitlines()
rows = [json.loads(line[line.index("{"):]) for line in raw if '"first_full"' in line]
colors = {9:"#dbe9ef", 81:"#82c2b8", 729:"#107973", 6561:"#203852"}
plt.rcParams.update({"svg.fonttype": "none", "font.size": 10})
fig, ax = plt.subplots(figsize=(6.6, 2.25))
fig.subplots_adjust(left=.11, right=.965, top=.76, bottom=.24)
for row in rows:
    for degree, count in enumerate(row["degree_1_to_108"], 1):
        if degree % 4 == 0:
            ax.add_patch(Rectangle((degree-2, row["level"]-.5), 4, 1, lw=1,
                                   ec="white", fc=colors[count]))
ax.set_xlim(2,110)
ax.set_ylim(4.5,.5)
ax.set_yticks([1,2,3,4])
ax.set_xticks([4,12,24,36,48,60,72,84,96,108])
ax.set_ylabel("Depth")
ax.set_xlabel("Extension degree")
ax.tick_params(length=0)
ax.spines[:].set_visible(False)
ax.legend(handles=[Rectangle((0,0), 1, 1, fc=c, label=f"{n:,} points")
                   for n,c in colors.items()], ncol=4, frameon=False,
          loc="lower center", bbox_to_anchor=(.48,1), columnspacing=1, handlelength=1)
for fmt in ("pdf", "svg", "png"):
    fig.savefig("fields."+fmt, dpi=150)
svg=Path("fields.svg")
svg.write_text("".join(s.rstrip()+"\n" for s in svg.read_text().splitlines()))
