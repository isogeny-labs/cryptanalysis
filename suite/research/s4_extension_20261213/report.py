"""Check and render recorded row intervals and aggregate incremental costs."""
import csv
from pathlib import Path

def read(name):
    with open(name, encoding="utf8") as f:
        return list(csv.DictReader(f))

rows = read("results.csv")
old = read("../s4_direction_20261213/results.csv")
assert len(rows) == 35
assert [(r["width"],r["t"],r["full_mul"]) for r in rows] == [
    (r["width"],r["t"],r["next_mul"]) for r in old if int(r["one_reg"])]
for r in rows:
    assert r["combo"] == r["bound"]
    assert int(r["combo"]) < int(r["cover_bound"]) <= int(r["chosen"]) <= int(r["prefix"])
    assert len(set(r["indices"].split(":"))) == int(r["chosen"])

ink,green,amber = "#13314b","#006659","#9e4200"
out = ['<svg xmlns="http://www.w3.org/2000/svg" width="1040" height="605">',
       '<rect width="100%" height="100%" fill="#fafaf6"/>']
def label(x,y,s,size=16,color=ink,bold=False,anchor="start"):
    out.append(f'<text x="{x}" y="{y}" font-family="DejaVu Sans" font-size="{size}" '
               f'font-weight="{700 if bold else 400}" fill="{color}" text-anchor="{anchor}">{s}</text>')

label(40,50,"Extra rows needed for regularity w − 2",30,ink,True)
label(40,88,"Exact minimum for combinations",17,green,True)
label(422,88,"Lower and upper bounds for individual monomials",17,amber,True)
for n in range(0,41,5):
    x=178+n*20
    out.append(f'<path d="M{x} 140v280" stroke="#d6dfe2"/>')
    label(x,128,n,14,ink,False,"middle")
for i,w in enumerate((11,12,13)):
    group=[r for r in rows if int(r["width"])==w]
    def common(key):
        val,={int(r[key]) for r in group}
        return val
    a,b,c=map(common,["combo","cover_bound","prefix"])
    y=192+95*i
    label(40,y+6,f"w = {w}",18,ink,True)
    label(40,y+28,f"{len(group)} cases",14)
    out.append(f'<circle cx="{178+20*a}" cy="{y}" r="8" fill="{green}"/>')
    label(178+20*a,y-18,a,17,green,True,"middle")
    out.append(f'<path d="M{178+20*b} {y}H{178+20*c}" stroke="{amber}" stroke-width="8"/>')
    for n in [b,c]:
        label(178+20*n,y-18,n,17,amber,True,"middle")
label(40,460,"The upper endpoints use a common prefix per width. At width 11 two cases also admit 34 rows.",16)
for key in ("full_mul","combo_search","combo_replay","mono_search","prefix_mul","chosen_mul","cover_mul"):
    print(key,sum(int(r[key]) for r in rows))
label(40,503,"The minimum row count excludes the work of constructing the combinations.",16,ink,True)
label(40,562,"S₄ over the field of 13 elements      •      PR #2797      •      results.csv      •      [pcc:unverified]",14)
Path("report.svg").write_text("\n".join(out+["</svg>"])+"\n",encoding="utf8")
