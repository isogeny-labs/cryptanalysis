"""Render only the recorded finite observations."""
import csv
from pathlib import Path

with open("results.csv", encoding="utf8") as f:
    rows = list(csv.DictReader(f))
assert len(rows) == 50
s4 = [r for r in rows if r["t"].isdigit()]
assert len(s4) == 46
one = [r for r in s4 if r["gaps"].split(":")[0] == "1"]
assert len(one) == 27
assert all(r["one_reg"] != "0" and r["trials"] == "1" and r["flat"] == "1" for r in one)
print("27 codimension-one cases, all dropped by the first row, all rank-one")

ink = "#123451"
out = ['<svg xmlns="http://www.w3.org/2000/svg" width="1110" height="470">',
       '<rect width="100%" height="100%" fill="#fafaf6"/>']
def label(x, y, s, size=16, color=ink, bold=False, anchor="start"):
    out.append(f'<text x="{x}" y="{y}" font-family="DejaVu Sans" font-size="{size}" '
               f'font-weight="{700 if bold else 400}" fill="{color}" text-anchor="{anchor}">{s}</text>')

label(40, 50, "F\u2082\u2083 direction panel: the one-row drop persists at widths 14-15", 28, ink, True)
label(40, 88, "Each cell shows the deficit at degree w \u2212 1 at cap w \u2212 4. Green: the single extra row u^(w\u22123) drops it to w\u22121 (evaluation).", 15)
label(40, 110, "Grey: degree w \u2212 1 already filled at the cap. Orange: the exceptional coordinate t = 4 (root of z\u00b3+z+1), gap larger, no one-row test.", 15)
label(40, 150, "Width", 15, ink, True)
label(128, 131, "Fourth coordinate", 14)
for t in range(23):
    label(160 + 41 * t, 154, t, 13, ink, True, "middle")
for i, r in enumerate(s4):
    w, t = int(r["width"]), int(r["t"])
    x, y = 128 + t * 41, 170 + (w - 14) * 62
    if t == 0:
        label(51, y + 32, w, 19, ink, True)
    gap = r["gaps"].split(":")[0]
    if gap == "1":
        bg, fg = "#cfece3", "#00685b"
        text = "1\u2192" + r["one_reg"]
    elif gap == "0":
        bg, fg = "#e6ebf0", "#566680"
        text = "0"
    else:
        bg, fg = "#ffe2bd", "#934000"
        text = gap
    out.append(f'<rect x="{x}" y="{y}" width="38" height="55" rx="5" fill="{bg}"/>')
    label(x + 19, y + 33, text, 13, fg, True, "middle")
label(40, 320, "Restriction over F\u2082\u2083, verified for all t \u2260 4:  y = 4 + 3/(t\u22124),  S\u2084(4, y, z, t) = a\u00b2(bz+c)\u00b2,  every direction is [1, 4+y, 4y].", 17, ink, True)
label(40, 348, "F\u2081\u2083 replay control: 75 published rows reproduced byte for byte.   Controls: r\u2074 keeps gap w at every cap; r\u2074+u keeps [0:1:0], all pairings fail.", 15)
label(40, 376, "27 drops cost 5,249,311 incremental multiplications vs 196,222,294 for the full next layer.", 15)
label(40, 440, "Field of 23 elements     \u2022     PR #2826     \u2022     results.csv     \u2022     [pcc:unverified]", 14)
Path("report.svg").write_text("\n".join(out + ["</svg>"]) + "\n", encoding="utf8")
print("report.svg written")