"""Check the panel, row counts and profiles before drawing the summary."""
from collections import Counter
import csv
import gzip
from pathlib import Path

def read(path):
    with gzip.open(path,"rt",encoding="utf8") as f:
        return list(csv.DictReader(f))

rows=read("results.csv.gz")
old=read("../s4_lift_20261213/results.csv.gz")
assert len(rows)==len(old)==891
counts=Counter()
for a,b in zip(rows,old):
    assert (a["mask"],a["t"])==(b["mask"],b["t"])
    assert a["cap"]=="9" and a["cap8_gap"]=="21"
    assert b["profile"].split(":")[8:]==["21","0"]
    for op in ("mul","sub","inv"):
        assert a["retained_"+op]==b["total_"+op]
    hist=list(map(int,a["pivots"].split(":")))
    assert hist[:6]==[0]*6 and sum(hist)+132==int(a["rank"])
    minimum=max(4,7-hist[6])
    assert minimum==int(a["bound"])==int(a["selected"])
    degrees=list(map(int,a["degrees"].split(":")))
    assert len(degrees)==minimum and set(degrees)<={6,7}
    assert a["profile"].split(":").index("0")==8
    counts[(hist[6],minimum)]+=1
print("Histogram",sorted(counts.items()))
print("Direct cutoffs",Counter(len(r["full_profile"].split(":"))-1 for r in rows))
for k in ("retained","search","replay","full"):
    print(k,*[sum(int(r[k+"_"+op]) for r in rows) for op in ("mul","sub","inv")])
print("Attempts",Counter(r["trial"] for r in rows))
print("Cheaper after including the twelve rows",sum(
    sum(int(r[k+"_mul"]) for k in ("retained","search","replay"))<int(r["full_mul"]) for r in rows))

ink,green,blue="#14324a","#006956","#3b6194"
out=['<svg xmlns="http://www.w3.org/2000/svg" width="1110" height="628">',
     '<rect width="100%" height="100%" fill="#fafaf6"/>']
def label(x,y,s,size=16,color=ink,bold=False,anchor="start"):
    out.append(f'<text x="{x}" y="{y}" font-family="DejaVu Sans" font-size="{size}" '
               f'font-weight="{700 if bold else 400}" fill="{color}" text-anchor="{anchor}">{s}</text>')
label(40,52,"From regularity 9 to 8",32,ink,True)
label(40,92,"Each new degree-6 head supplies at most six directions at degree 8. A degree-7 head supplies at most three.",16)
for x,s in [(40,"Available degree-6 pivots"),(352,"Minimum added rows"),(726,"Cases")]:
    label(x,147,s,17,ink,True)
for i,((low,n),freq) in enumerate(sorted(counts.items())):
    y=186+39*i
    label(148,y,low,18,ink,True)
    for j in range(n):
        out.append(f'<rect x="{352+38*j}" y="{y-16}" width="32" height="20" rx="3" fill="{green}"/>')
    label(357+38*n,y,n,17,green,True)
    out.append(f'<rect x="727" y="{y-15}" width="{freq*1.48}" height="17" fill="{blue}"/>')
    label(740+freq*1.48,y,freq,16,blue,True)
label(40,559,"All 891 cases retained the original twelve rows. The degree-9 multiplier cap was necessary and sufficient.",16)
label(40,603,"S₄ over the field of 13 elements   •   results.csv.gz   •   PR #2802   •   [pcc:unverified]",14)
Path("report.svg").write_text("\n".join(out+["</svg>"])+"\n",encoding="utf8")
