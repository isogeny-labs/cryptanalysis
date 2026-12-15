"""Display the recorded projective depth rows verbatim."""
import json
from pathlib import Path

import matplotlib.pyplot as plt
from matplotlib.patches import Rectangle

raw = Path("../slopes-o/tests.stdout").read_text().splitlines()
data = next(json.loads(s[s.index("{"):]) for s in raw if '"depths"' in s)
ink, teal = "#203852", "#007264"
plt.rcParams.update({"svg.fonttype": "none", "font.size": 10})
fig, ax = plt.subplots(figsize=(6.6, 2.55))
fig.subplots_adjust(left=.12, right=.98, top=.71, bottom=.06)
for depth, row in enumerate(data["depths"], 1):
    for j, label in enumerate(row):
        color = "#edf2f6" if not label else ink if j == 0 else teal
        ax.add_patch(Rectangle((j-.5, depth-.5), 1, 1, facecolor=color,
                               edgecolor="white", linewidth=2))
        ax.text(j, depth, f"{label:,}", ha="center", va="center",
                weight="bold" if label else "normal", color="white" if label else "#5e7384")
ax.set_yticks([1, 2, 3, 4])
ax.set_ylabel("Chain depth")
ax.set_xticks(range(5), [f"{s:,}" for s in data["sizes"]])
ax.xaxis.tick_top()
ax.xaxis.set_label_position("top")
ax.set_xlabel("Number of inputs sent to the identity per line", labelpad=9, color=ink)
ax.set_xlim(-.5, 4.5)
ax.set_ylim(4.5,.5)
ax.spines[:].set_visible(False)
ax.tick_params(length=0, pad=6)
for fmt in ("pdf", "svg", "png"):
    fig.savefig("slopes."+fmt, dpi=150)
svg=Path("slopes.svg")
svg.write_text("".join(s.rstrip()+"\n" for s in svg.read_text().splitlines()))
