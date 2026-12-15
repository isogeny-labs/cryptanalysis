"""Threshold matrix from the verified six-case summary."""
import csv
from pathlib import Path
with open("thresholds.csv",encoding="utf8") as f:
    rows=list(csv.DictReader(f))
assert len(rows)==6
out=['<svg xmlns="http://www.w3.org/2000/svg" width="1100" height="695">',
     '<rect width="100%" height="100%" fill="#f9faf6"/>']
ink,green,amber="#1f3145","#006859","#f4c870"

def label(x,y,s,size=16,color=ink,bold=False,anchor="start"):
    out.append(f'<text x="{x}" y="{y}" font-family="DejaVu Sans" font-size="{size}" '
               f'font-weight="{700 if bold else 400}" fill="{color}" text-anchor="{anchor}">{s}</text>')

label(40,43,"S₄   /   THREE COEFFICIENTS    •    FIELD OF 13 ELEMENTS",15,green,True)
label(40,91,"How far must the multipliers go?",34,ink,True)
label(40,129,"Each cell shows the first degree filled by the top ideal after filtering. Smaller is better.",18)
label(40,172,"Unchanged",16,ink,True)
label(205,172,"Improved",16,"#80510b",True)
label(363,172,"Interpolation optimum",16,green,True)
for x,title in [(40,"Width"),(118,"t"),(163,"Triples"),(250,"Maximum multiplier degree k"),(1055,"Multiplications")]:
    label(x,222,title,15,ink,True,"end" if x==1055 else "start")
label(1055,247,"at first drop",14,ink,False,"end")
for k in range(9):
    label(282+69*k,250,k,15,ink,True,"middle")
for i,r in enumerate(rows):
    y=287+46*i
    for x,k in [(40,"width"),(118,"t"),(165,"s")]:
        label(x,y,r[k],17)
    for k,v in enumerate(r["degrees"].split(":")):
        color=green if v==r["optimum"] else ("#e1e8ef" if v==r["width"] else amber)
        out.append(f'<rect x="{250+69*k}" y="{y-24}" width="64" height="39" rx="4" fill="{color}"/>')
        label(282+69*k,y+2,v,19,"white" if color==green else ink,True,"middle")
    label(1055,y,format(int(r["first_drop_mul"]),","),16,ink,False,"end")
label(40,573,"The last tested degree spans the entire grid algebra. Further multipliers cannot lower the cutoff.",16)
label(40,607,"Counts include grid setup, remainders, filtration and one rank profile. Verification work is separate.",16)
label(40,658,"Source   suite/research/s4_threshold_20261213/thresholds.csv    •    PR #2779    •    [pcc:unverified]",14,green)
Path("report.svg").write_text("\n".join(out+["</svg>"])+"\n",encoding="utf8")
