"""Render only the recorded finite observations."""
import csv
from pathlib import Path

with open("results.csv", encoding="utf8") as f:
    rows = list(csv.DictReader(f))
assert len(rows) == 75
s = [r for r in rows if r["t"].isdigit()]
one = [r for r in s if r["gaps"].split(":")[0] == "1"]
assert len(one) == 35 and all(r["trials"] == "1" for r in one)
print("Selected and full incremental multiplications", *(
    sum(int(r[key]) for r in one) for key in ("one_mul","next_mul")))
ink = "#123451"
out = ['<svg xmlns="http://www.w3.org/2000/svg" width="1110" height="605">',
       '<rect width="100%" height="100%" fill="#fafaf6"/>']
def label(x,y,s,size=16,color=ink,bold=False,anchor="start"):
    out.append(f'<text x="{x}" y="{y}" font-family="DejaVu Sans" font-size="{size}" '
               f'font-weight="{700 if bold else 400}" fill="{color}" text-anchor="{anchor}">{s}</text>')

label(40,52,"Which gaps can one extra row close?",31,ink,True)
label(40,92,"Each cell shows the original deficit at degree w − 1. Arrows give regularity before and after adding the row.",16)
label(40,137,"Projective evaluation",16,"#00685b",True)
label(290,137,"Rank-three functional",16,"#a04b00",True)
label(548,137,"Outside the one-dimensional test",16,"#566680",True)
label(40,184,"Width",15,ink,True)
label(128,165,"Fourth coordinate",14)
for t in range(13):
    label(162+72*t,188,t,15,ink,True,"middle")
for i,r in enumerate(s):
    w,t = int(r["width"]),int(r["t"])
    assert (w,t)==(9+i//13,i%13)
    x,y=128+t*72,203+(w-9)*60
    if t==0:
        label(51,y+32,w,19,ink,True)
    text=r["gaps"].split(":")[0]
    bg,fg={"1":("#cfece3","#00685b"),"3":("#ffe2bd","#934000"),"0":("#e6ebf0","#566680")}[r["flat"]]
    out.append(f'<rect x="{x}" y="{y}" width="68" height="55" rx="5" fill="{bg}"/>')
    extra=r["one_reg"]!="0"
    label(x+34,y+(21 if extra else 33),text,16,fg,True,"middle")
    if extra:
        label(x+34,y+43,f'{w}→{r["one_reg"]}',14,fg,False,"middle")
label(40,537,"The selected row uses the first tested multiplier in every highlighted case. Only S₄ cases are shown.",16)
label(40,578,"Field of 13 elements     •     PR #2793     •     results.csv     •     [pcc:unverified]",14)
Path("report.svg").write_text("\n".join(out+["</svg>"])+"\n",encoding="utf8")
