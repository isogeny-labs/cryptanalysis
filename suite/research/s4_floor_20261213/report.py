"""Validate all profiles, then render the fixed cutoff distribution."""
import csv
import gzip
from collections import Counter
from pathlib import Path

def read(path):
    with gzip.open(path,"rt",encoding="utf8") as f:
        return list(csv.DictReader(f))

rows=read("results.csv.gz")
old=read("../s4_eight_20261213/results.csv.gz")
assert len(rows)==len(old)==891
counts=Counter()
for r,b in zip(rows,old):
    assert (r["mask"],r["t"],r["cap9"])==(b["mask"],b["t"],b["full_profile"])
    for op in ("mul","sub","inv"):
        assert r["cap9_"+op]==b["full_"+op]
    gains=list(map(int,r["endpoint"].split(":")))
    cutoff=gains.index(0)
    assert cutoff==len(gains)-1 and sum(gains)==int(r["survivors"])==286-int(r["rank"])
    assert r["cutoffs"]==f'9:{len(r["cap9"].split(":"))-1}:{cutoff}'
    assert r["first7"]==("9" if len(r["cap9"].split(":"))==8 else "10")
    assert r["seven_reg"]=="7" and r["optimal_cap"]=="10"
    counts[(int(r["first7"]),cutoff)]+=1
print(sorted(counts.items()))
for k in ("cap9","cap10","opt","interp","bare"):
    print(k,*[sum(int(r[k+"_"+op]) for r in rows) for op in ("mul","sub","inv")])
for k in ("seven_size","opt_size","interp_size","bare_size"):
    a=[int(r[k]) for r in rows]
    print(k,min(a),max(a),sum(a))
print("Enumeration formula",sum(352*50+286*8+5*int(r["survivors"]) for r in rows))
ink,green,amber="#153453","#00685b","#9e4405"
out=['<svg xmlns="http://www.w3.org/2000/svg" width="1120" height="622">',
     '<rect width="100%" height="100%" fill="#fafaf6"/>']
def label(x,y,s,size=16,color=ink,bold=False,anchor="start"):
    out.append(f'<text x="{x}" y="{y}" font-family="DejaVu Sans" font-size="{size}" '
               f'font-weight="{700 if bold else 400}" fill="{color}" text-anchor="{anchor}">{s}</text>')

label(40,52,"Lowest attainable regularity in the fixed coordinates",30,ink,True)
label(40,94,"891 width-11 inputs   /   grouping by the first multiplier degree that reaches regularity 7 or below",17)
label(40,144,"Cap 9 sufficed",17,green,True)
label(293,144,"Cap 10 needed",17,amber,True)
label(40,193,"Cutoff",16,ink,True)
label(852,193,"Cap 9",16,green,True)
label(940,193,"Cap 10",16,amber,True)
label(1030,193,"Total",16,ink,True)
for i,d in enumerate(range(2,8)):
    y=230+50*i
    a,b=counts[(9,d)],counts[(10,d)]
    label(65,y,d,17,ink,True)
    out.append(f'<rect x="145" y="{y-16}" width="{a*.89}" height="21" fill="{green}"/>')
    out.append(f'<rect x="{145+a*.89}" y="{y-16}" width="{b*.89}" height="21" fill="{amber}"/>')
    for x,s,c in ((892,a,green),(992,b,amber),(1068,a+b,ink)):
        label(x,y,s,17,c,True,"end")
label(40,541,"All 76 exceptions at cap 9 improved at cap 10. Their final cutoffs were 6 or 7.",17,ink,True)
label(40,592,"S₄ over the field of 13 elements   •   results.csv.gz   •   PR #2803   •   [pcc:unverified]",14)
Path("report.svg").write_text("\n".join(out+["</svg>"])+"\n",encoding="utf8")
