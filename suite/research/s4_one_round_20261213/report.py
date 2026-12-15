"""Render the paired CSV, checking the reported cutoff and deficit comparisons."""
from pathlib import Path
import csv

with open("results.csv", encoding="utf8") as f:
    rows=list(csv.DictReader(f))
assert len(rows)==12
out=['<svg xmlns="http://www.w3.org/2000/svg" width="1080" height="790">',
     '<rect width="100%" height="100%" fill="#faf9f6"/>']
ink, old, new="#163049","#9c4019","#00665e"

def label(x,y,text,size=16,color=ink,bold=False,anchor="start"):
    out.append(f'<text x="{x}" y="{y}" font-family="DejaVu Sans" font-size="{size}" '
               f'font-weight="{700 if bold else 400}" fill="{color}" text-anchor="{anchor}">{text}</text>')

label(40,43,"S₄    /    ONE ROUND OF VARIABLE MULTIPLES    •    FIELD OF 13 ELEMENTS",15,new,True)
label(40,91,"Eight smaller deficits, no earlier cutoff",34,ink,True)
label(40,126,"Missing dimensions one degree before the previous cutoff. Zero would mean earlier coverage.",17)
label(40,169,"Constant combinations",16,old,True)
label(296,169,"With variable multiples",16,new,True)
for x,title in [(40,"Width"),(124,"t"),(166,"Vars"),(240,"Deficit"),(718,"Cutoff"),(785,"Multiplications before → after")]:
    label(x,209,title,14,ink,True, "middle" if x==718 else "start")
for i,r in enumerate(rows):
    assert r["original"]==r["constant"]==r["one_round"]
    assert list(map(int,r["deficits"].split(":")))[-2:]==[int(r["gap"]),0]
    y=239+i*37
    if i%2==0:
        out.append(f'<path d="M40 {y-20}H1040" stroke="#d5d9d9"/>')
    for x,k in [(40,"width"),(124,"t"),(170,"n")]:
        label(x,y+6,r[k])
    for key,dy,color in [("prior_gap",-9,old),("gap",3,new)]:
        length=int(r[key])*2
        out.append(f'<rect x="240" y="{y+dy}" width="{length}" height="9" fill="{color}"/>')
        label(245+length,y+dy+9,r[key],12,color,True)
    label(718,y+6,r["one_round"],16,ink,True,"middle")
    label(1040,y+6,f'{int(r["prior_mul"]):,}  →  {int(r["mul"]):,}',15,ink,False,"end")
label(40,710,"Counts cover forward elimination only. The control falls from degree 3 to 2.",16)
label(40,751,"Source   suite/research/s4_one_round_20261213/results.csv    •    PR #2778    •    [pcc:unverified]",14,new)
Path("report.svg").write_text("\n".join(out+["</svg>"])+"\n",encoding="utf8")
