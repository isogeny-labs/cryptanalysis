"""Validate the fixed panel and render aggregate counts from the replay."""
import csv
import gzip
from pathlib import Path

def read(path):
    opener = gzip.open if path.endswith(".gz") else open
    with opener(path, "rt", encoding="utf8") as f:
        return list(csv.DictReader(f))

rows = read("results.csv.gz")
old = read("../s4_support_20261213/results.csv")
prefix = {(r["mask"],r["t"]):r for r in read("../s4_prefix_20261213/results.csv.gz")
          if r["width"]=="11" and r["initial"]=="1"}
assert len(rows)==len(old)==len(prefix)==891
for r,o in zip(rows,old):
    key = r["mask"],r["t"]
    assert key==(o["mask"],o["t"])
    assert r["prefix_mul"]==prefix[key]["fixed_mul"]
    assert r["full_mul"]==prefix[key]["full_mul"]
    assert r["rank"]==r["support"]=="45" and r["free"]=="66"
    assert len(set(r["indices"].split(":")))==12
    profile = r["profile"].split(":")
    assert len(profile)==10 and profile.index("0")==9
    assert sum(int(r[k+"_mul"]) for k in ("thin","lift","finish"))==int(r["total_mul"])
    assert int(r["prefix_mul"])<int(r["total_mul"])<min(int(r["full_mul"]),int(r["projected_mul"]))

def total(key):
    return sum(int(r[key]) for r in rows)

for k in ("total","projected","full","prefix"):
    print(k,*[total(k+"_"+op) for op in ("mul","sub","inv")])
for k in ("selection","tagged","output","projected","full","prefix"):
    counts=[int(r[k+"_cells"]) for r in rows]
    print(k,min(counts),max(counts))

ink,green,blue,gray="#153453","#056856","#41679d","#698198"
out=['<svg xmlns="http://www.w3.org/2000/svg" width="1090" height="580">',
     '<rect width="100%" height="100%" fill="#fafaf6"/>']
def label(x,y,s,size=16,color=ink,bold=False,anchor="start"):
    out.append(f'<text x="{x}" y="{y}" font-family="DejaVu Sans" font-size="{size}" '
               f'font-weight="{700 if bold else 400}" fill="{color}" text-anchor="{anchor}">{s}</text>')

label(38,52,"Field multiplications to reach regularity 9",31,ink,True)
label(38,92,"891 width-11 inputs   /   incremental counts after the degree-7 multiplier layer",17)
for i,(key,name) in enumerate([("prefix","36-row prefix"),("total","Selective lift"),("full","45-row filtration"),("projected","Full projection")]):
    x=241
    y=145+70*i
    label(38,y+8,name,18,ink,True)
    for part,col in ([("thin",green),("lift",blue),("finish","#e39632")] if key=="total" else [(key,gray)]):
        w=total(part+"_mul")/1.4e6
        out.append(f'<rect x="{x}" y="{y-15}" width="{w}" height="34" fill="{col}"/>')
        x+=w
    label(x+15,y+8,f'{total(key+"_mul")/1e6:.1f} M',18,ink,True)
label(38,429,"Selective lift",17,ink,True)
for x,k,t,c in [(240,"thin","Selection",green),(507,"lift","Reconstruction",blue),(818,"finish","Profile","#a35a03")]:
    label(x,429,f'{t}  {total(k+"_mul")/1e6:.1f} M',16,c,True)
label(38,489,"Only selective lifting and full projection construct the same twelve complete rows.",17)
label(38,543,"S₄ over the field of 13 elements   •   results.csv.gz   •   PR #2801   •   [pcc:unverified]",14)
Path("report.svg").write_text("\n".join(out+["</svg>"])+"\n",encoding="utf8")
