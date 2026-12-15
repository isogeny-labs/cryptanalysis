"""Draw five archived edges, reading labels directly from each record."""
import json
from pathlib import Path

import matplotlib.pyplot as plt

rows = json.loads(Path("../qualification/cli.stdout").read_text())["classes"]
keys = [[None, [1, 3]], [[5, 6], [5, 1]], [[1, 4], [2, 5]],
        [[4, 1], [4, 1]], [[1, 3], [3, 5]]]
edges = [next(r for r in rows if r[:2] == k) for k in keys]
positions = [(.50, .85), (.82, .57), (.71, .15), (.29, .15), (.18, .57)]
ink, teal = "#203852", "#007264"
plt.rcParams.update({"svg.fonttype": "none", "font.size": 10})
fig = plt.figure(figsize=(6.6, 2.65))
ax = fig.add_axes([0, 0, 1, 1])
ax.axis("off")
for edge, start in zip(edges, positions):
    end = positions[keys.index([edge[4], edge[7]])]
    ax.annotate("", xy=end, xytext=start,
                arrowprops=dict(arrowstyle="-|>", lw=1.6, color=teal,
                                shrinkA=39, shrinkB=39, connectionstyle="arc3,rad=-.22"))
for row, (x, y) in zip(edges, positions):
    label = "   ".join("O" if p is None else f"({p[0]},{p[1]})" for p in row[:2])
    ax.text(x, y, label, ha="center", va="center", weight="bold", color=ink,
            bbox=dict(boxstyle="round,pad=.5", fc="#f0f5f9", ec=ink))
ax.text(.5, .49, "P     Q", ha="center", color=teal, weight="bold")
ax.text(.5, .37, "Mixed coordinates", ha="center", color=ink)
for fmt in ("pdf", "svg", "png"):
    fig.savefig("cycle."+fmt, dpi=150)
path=Path("cycle.svg")
path.write_text("".join(t.rstrip()+"\n" for t in path.read_text().splitlines()))
