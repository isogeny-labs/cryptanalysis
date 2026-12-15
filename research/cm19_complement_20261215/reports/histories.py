"""Layout of archived finite counts and the recorded quadratic example."""
import json
from pathlib import Path
import matplotlib.pyplot as plt

ink, teal, copper = "#203852", "#007264", "#b75822"
plt.rcParams.update({"svg.fonttype": "none", "font.size": 10})


def records(label):
    lines = (Path("..") / label / "tests.stdout").read_text().splitlines()
    return [json.loads(s[s.index("{"):]) for s in lines if "{" in s]


def save(fig, name):
    for fmt in ("pdf", "svg", "png"):
        fig.savefig(name + "." + fmt, dpi=150)
    path = Path(name+".svg")
    path.write_text("".join(s.rstrip()+"\n" for s in path.read_text().splitlines()))
    plt.close(fig)


def axes():
    fig, ax = plt.subplots(figsize=(6.6, 2.8))
    fig.subplots_adjust(left=.12, right=.965, top=.78, bottom=.21)
    ax.set_axisbelow(True)
    ax.spines[:].set_visible(False)
    ax.grid(axis="y", color="#e4ebef")
    ax.tick_params(length=0, pad=5, colors=ink)
    return fig, ax


def legend(ax):
    ax.legend(loc="lower center", bbox_to_anchor=(.5,1.02), frameon=False, ncol=3,
              columnspacing=1.2)


fig, ax = axes()
rows = records("history-r")
for key, label, col, marker in [
        ("words","Histories",ink,"o"),("kernels","Kernels",copper,"s"),
        ("map_count","Actions over F₇",teal,"^")]:
    ax.plot([r["depth"] for r in rows],[r[key] for r in rows],
            color=col, marker=marker, label=label, ms=4)
ax.set_yscale("log",base=2)
ax.set_yticks([1,8,64,512,4096],["1","8","64","512","4,096"])
ax.set_xticks([r["depth"] for r in rows])
ax.set_xlabel("Number of steps")
legend(ax)
save(fig,"histories")

fig, ax = axes()
rows = records("closure-s")[0]["depth_det_frontier_union"]
for j, name, col in [(2,"At this depth",teal),(3,"Through this depth",ink)]:
    ax.plot([r[0] for r in rows],[r[j] for r in rows],color=col,marker="o",ms=4,label=name)
ax.set_xticks([1,5,9,13,17,21])
ax.set_yticks([0,1320,3300,4950,6600],["0","1,320","3,300","4,950","6,600"])
ax.set_xlabel("Number of steps")
legend(ax)
save(fig,"closure")

fig, ax = axes()
rows = records("boundary-v")
ax.bar([r["precision"] for r in rows],[r["length"] for r in rows],color=teal,width=.65)
for r in rows:
    ax.annotate(f'{r["pairs"]:,}',(r["precision"],r["length"]),
                textcoords="offset points",xytext=(0,5),ha="center",color=ink)
ax.set_xticks([r["precision"] for r in rows])
ax.set_ylim(0,23)
ax.set_ylabel("First collision depth")
ax.set_xlabel("Torsion exponent m")
ax.set_title("Labels count colliding pairs",color=ink,fontsize=11,pad=10)
save(fig,"threshold")

fig, ax = axes()
record = records("trace-p")[0]
ax.bar(range(11),record["fibres"],width=.7,color=ink)
ax.set_xticks(range(11),["O"]+[str(i) for i in range(1,11)])
ax.set_yticks([0,75,150,225])
ax.set_xlabel("Index of the point over F₇")
ax.set_ylabel("Quartic preimages")
ax.set_title("Every fibre has the same size",color=teal,fontsize=11,pad=10)
save(fig,"trace")

latest = records("combined-aa")
joint = [r for r in latest if "split_at_121" in r]
single = [r for r in latest if "mutations" in r]
fig, ax = axes()
for series, key, label, color in [
    (single, "precision", "Torsion alone", copper),
    (joint, "m", "Torsion and rational pairs", teal),
]:
    ax.plot([r[key] for r in series], [r["length"] for r in series],
            "o-", color=color, label=label)
ax.set(xticks=range(1, 11), yticks=[2,6,10,14,18], xlabel="Ternary precision m",
       ylabel="First collision depth")
legend(ax)
save(fig, "joint")

tower = [r for r in latest if "det_next_digit" in r]
fig, ax = axes()
ax.set_yscale("log")
ax.plot([r["v"] for r in tower], [r["exponent"] for r in tower],
        "o-", color=teal, label="Minimum exponent")
ax.set(xlabel="Power of eleven in the extension degree", ylim=(3, 500000000))
ax.set_yticks([11, 1331, 161051, 19487171], ["11", "1,331", "161,051", "19,487,171"])
fig.subplots_adjust(left=.18)
legend(ax)
save(fig, "minimum")
