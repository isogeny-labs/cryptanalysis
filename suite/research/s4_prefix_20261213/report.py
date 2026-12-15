"""Check panel membership and summarize the pinned prefix experiment."""
import csv
import gzip
from collections import Counter
from pathlib import Path

def read(path):
    opener=gzip.open if path.endswith(".gz") else open
    with opener(path,"rt",encoding="utf8") as f:
        return list(csv.DictReader(f))

rows=[{k:int(v) for k,v in r.items()} for r in read("results.csv.gz")]
original=[r for r in rows if r["mask"]==(1<<r["width"])-1]
fresh=[r for r in rows if r not in original]
assert len(rows)==1192 and len(original)==35 and len(fresh)==1157
assert [(r["width"],r["t"]) for r in original]==[
    (int(r["width"]),int(r["t"])) for r in read("../s4_extension_20261213/results.csv")]
assert {(r["width"],r["mask"],r["t"]) for r in fresh}=={
    (m.bit_count(),m,t) for m in range(8192) if m.bit_count() in (11,12)
    and m!=(1<<m.bit_count())-1 for t in range(13)}
def summary(group):
    return {k:sum(r[k] for r in group) for k in ("fixed_mul","stop_mul","full_mul","compact_mul","check_mul")}
for w in (11,12,13):
    a=[r for r in original if r["width"]==w]
    print(w,Counter((r["lower"],r["compact"],r["low"],r["gain"]) for r in a),summary(a))
    for primary in (True,False):
        b=[r for r in fresh if r["width"]==w and (r["initial"]==1)==primary]
        if b:
            print(w,primary,len(b),Counter(r["first"] for r in b),Counter((r["fixed_reg"],r["full_reg"]) for r in b),summary(b))
print("original",summary(original))
print("primary",summary([r for r in fresh if r["initial"]==1]))

assert all(r["lower"] == r["compact"] > 0 for r in original)
assert all(r["full_reg"]==r["width"]-2 for r in rows)
for r in fresh:
    assert r["fixed"]=={11:36,12:35}[r["width"]]
    assert (r["first"]<=r["fixed"])==(r["fixed_reg"]<=r["width"]-2)
    if r["initial"]==1:
        assert r["first"]<=r["fixed"]
    if r["first"]>r["fixed"]:
        assert r["t"]==7

ink,green,amber="#173553","#00665a","#a14509"
out=['<svg xmlns="http://www.w3.org/2000/svg" width="1100" height="690">',
     '<rect width="100%" height="100%" fill="#fafaf6"/>']
def label(x,y,s,size=16,color=ink,bold=False,anchor="start"):
    out.append(f'<text x="{x}" y="{y}" font-family="DejaVu Sans" font-size="{size}" '
               f'font-weight="{700 if bold else 400}" fill="{color}" text-anchor="{anchor}">{s}</text>')

label(40,53,"How far into the next layer must we go?",31,ink,True)
label(40,96,"Original 35 cases   /   rows processed to reach regularity w − 2",19,ink,True)
label(40,133,"Ordinary prefix",16,green,True)
label(280,133,"Minimum-size combinations",16,amber,True)
label(662,133,"Full candidate pool",16,ink,True)
for i,w in enumerate((11,12,13)):
    a=[r for r in original if r["width"]==w]
    pool=(w-1)*(w-2)//2
    y=184+65*i
    label(40,y+5,f"Width {w}",17,ink,True)
    label(1025,y+5,f"{pool}",17,ink,True)
    out.append(f'<rect x="170" y="{y-13}" width="{pool*12}" height="24" fill="#dbe3ea"/>')
    for dy,key,col in [(-6,"first",green),(6,"compact",amber)]:
        vals=sorted(set(r[key] for r in a))
        x=170+vals[-1]*12
        out.append(f'<path d="M170 {y+dy}H{x}" stroke="{col}" stroke-width="9"/>')
        label(x+12,y+dy*2+6,"–".join(map(str,vals)),16,col,True)
label(40,384,"New grids   /   first sufficient prefix compared with prediction",19,ink,True)
for x,s in zip((40,185,503,688,865),("Width","Initial gap at w − 1","Earlier","Exact","Later")):
    label(x,426,s,16,ink,True)
for i,(w,one) in enumerate(((11,True),(12,True),(11,False),(12,False))):
    a=[r["first"]-r["fixed"] for r in fresh if r["width"]==w and (r["initial"]==1)==one]
    vals=(w,"One" if one else "Other",sum(x<0 for x in a),a.count(0),sum(x>0 for x in a))
    for x,s in zip((40,185,503,688,865),vals):
        label(x,465+34*i,s,17,amber if x==865 and s else ink,x==865 and bool(s))
label(40,612,"Predictions used 36 rows at width 11 and 35 at width 12. Every late case had fourth coordinate 7.",16)
label(40,658,"S₄ over the field of 13 elements   •   results.csv   •   PR #2798   •   [pcc:unverified]",14)
Path("report.svg").write_text("\n".join(out+["</svg>"])+"\n",encoding="utf8")
