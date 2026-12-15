"""Lay out the recorded CLI witness cells. No torsion or graph computation."""
import json
from pathlib import Path

import matplotlib.pyplot as plt
from matplotlib.patches import Rectangle

ink, teal, sand = "#203852", "#007264", "#b75822"
plt.rcParams.update({"svg.fonttype": "none", "font.size": 10})


def save(fig, name):
    for fmt in ("svg", "pdf", "png"):
        fig.savefig(f"{name}.{fmt}", dpi=150)
    path = Path(f"{name}.svg")
    path.write_text("".join(x.rstrip() + "\n" for x in path.read_text().splitlines()))
    plt.close(fig)


fig = plt.figure(figsize=(6.6, 2.4))
ax = fig.add_axes([0, 0, 1, 1])
ax.axis("off")
for x, y, label in [
    (.13, .7, "E over F₇\ninput Q"),
    (.48, .7, "Jac(D)\nδ(Q)"),
    (.86, .7, "E over F₇\noutput Q"),
    (.86, .22, "Identity O"),
]:
    ax.text(x, y, label, ha="center", va="center", color=ink, weight="bold",
            bbox=dict(boxstyle="round,pad=.55", fc="#f3f6f9", ec=ink))
for a, b, color in [((.235, .7), (.38, .7), teal),
                    ((.58, .7), (.75, .7), teal),
                    ((.48, .50), (.75, .22), sand)]:
    ax.annotate("", b, a, arrowprops=dict(arrowstyle="->", lw=2, color=color))
ax.text(.305, .79, "K pull", color=teal, ha="center")
ax.text(.665, .79, "p₂ push", color=teal, ha="center")
ax.text(.49, .16, "H₃ push", color=sand)
ax.text(.035, .12, "Projection controls", color=ink)
save(fig, "projections")

record = json.loads(Path("../qualification/cli.stdout").read_text())
if record["status"] != "checks_passed":
    raise ValueError("Incomplete CLI record")
fig = plt.figure(figsize=(6.6, 3.32))
ax = fig.add_axes([.095, .16, .445, .79])
ax.set_aspect("equal")
ax.set_xlim(-.5, 8.5)
ax.set_ylim(8.5, -.5)
labels = ["O", "1", "2", "3", "4", "5", "6", "7", "8"]
ax.set_xticks(range(9), labels)
ax.set_yticks(range(9), labels)
ax.tick_params(length=0, colors=ink)
ax.set_xlabel("Index of P in E[3]", color=ink)
ax.set_ylabel("Index of Q in E[3]", color=ink)
for i, j, witness in record["kernel"]["pairs"]:
    ax.add_patch(Rectangle((i - .5, j - .5), 1, 1, ec="white",
                           fc=teal if witness is not None else "#e5ebf2"))
ax.spines[:].set_visible(False)
fig.text(.59, .81, "Fibre pairs over F₂₄₀₁", weight="bold", color=ink, fontsize=12)
fig.text(.59, .66, "■  Cubic witness retained", color=teal)
fig.text(.59, .55, "Pale cells have no witness.", color=ink)
fig.text(.59, .31, "O denotes the identity.\nOther labels follow the CLI\npoint list in order.", color=ink, linespacing=1.4)
save(fig, "kernel")
