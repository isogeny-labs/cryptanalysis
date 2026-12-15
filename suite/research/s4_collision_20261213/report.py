"""Summarize the fixed Rust output, keeping the synthetic controls separate."""
import csv
from pathlib import Path
from collections import Counter

with open("results.csv", encoding="utf8") as f:
    rows = list(csv.DictReader(f))
assert len(rows)==75
ink,green,red,amber = "#18334b","#056958","#9f3717","#f6cb77"
out=['<svg xmlns="http://www.w3.org/2000/svg" width="1130" height="760">',
     '<rect width="100%" height="100%" fill="#f9faf6"/>']
def label(x,y,text,size=16,color=ink,bold=False,anchor="start"):
    out.append(f'<text x="{x}" y="{y}" font-family="DejaVu Sans" font-size="{size}" '
               f'font-weight="{700 if bold else 400}" fill="{color}" text-anchor="{anchor}">{text}</text>')

label(40,42,"S₄   /   FIRST MULTIPLIER COLLISION     •     FIELD OF 13 ELEMENTS",15,green,True)
label(40,88,"Does degree w − 1 fill at the first collision?",31,ink,True)
label(40,127,"Cells show the missing dimension before and after accounting for lower-degree cancellations.",17)
label(40,169,"Filled directly",16,green,True)
label(230,169,"Filled by lower rows",16,"#835403",True)
label(481,169,"Still missing",16,red,True)
label(40,217,"Width",15,ink,True)
label(125,217,"Map size",15,ink,True)
label(234,195,"Fourth coordinate",14,ink,True)
for t in range(13):
    label(263+65*t,219,t,14,ink,False,"middle")
def pair(r):
    return int(r["thin_gap"]),int(r["exact_gap"])
def display(r):
    x,y=pair(r)
    return str(x) if x==y else f"{x}→{y}"
for i,w in enumerate(range(9,14)):
    panel=[r for r in rows if int(r["width"])==w]
    s=panel[:13]
    assert [r["t"] for r in s]==list(map(str,range(13)))
    assert [r["t"] for r in panel[13:]]==["r4","r4+u"]
    print(w,Counter(map(pair,s)),Counter(int(r["regularity"]) for r in s),
          "controls",[(r["t"],pair(r),r["regularity"]) for r in panel[13:]])
    y=265+i*54
    label(48,y,w,17,ink,True)
    label(124,y,s[0]["domain"]+"→"+s[0]["target"])
    for t,r in enumerate(s):
        x=233+t*65
        before,after=pair(r)
        bg,fg=(green,"white") if before==0 else ((amber,ink) if after==0 else ("#f6e2da",red))
        out.append(f'<rect x="{x}" y="{y-26}" width="60" height="41" rx="4" fill="{bg}"/>')
        label(x+30,y,display(r),15,fg,True,"middle")
    label(40+i*209,604,f"w = {w}",15,ink,True)
    for j,r in enumerate(panel[13:]):
        label(40+i*209,632+j*24,("r⁴" if j==0 else "r⁴ + u")+"     "+display(r),15)
label(40,537,"A single number means the deficit was unchanged. Map size gives domain → target dimensions.",15)
label(40,571,"Synthetic quartics on the same grids",17,ink,True)
label(40,722,"Source   suite/research/s4_collision_20261213/results.csv    •    PR #2781    •    [pcc:unverified]",14,green)
Path("report.svg").write_text("\n".join(out+["</svg>"])+"\n",encoding="utf8")
