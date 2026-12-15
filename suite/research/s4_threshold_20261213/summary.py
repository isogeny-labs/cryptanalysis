"""Extract minima and check the endpoint for every registered input."""
import csv
import sys
from pathlib import Path

path = Path(sys.argv[1]) if len(sys.argv)>1 else Path("results.csv")
with path.open(encoding="utf8") as f:
    data = [{k:(list(map(int,v.split(":"))) if k=="deficits" else int(v))
             for k,v in row.items()} for row in csv.DictReader(f)]
assert len(data)==42
out=csv.writer(sys.stdout,lineterminator="\n")
out.writerow(["width","t","s","first_drop","first_optimal","optimum","degrees",
              "first_drop_mul","endpoint_mul","all_profiles_mul","raw_elimination_mul"])
for w in (5,7,9):
    for t in (0,3):
        group=[r for r in data if (r["width"],r["t"])==(w,t)]
        assert [r["k"] for r in group]==list(range(w))
        end=group[-1]
        degrees=[r["regularity"] for r in group]
        assert degrees==sorted(degrees,reverse=True)
        assert degrees[0]==w and degrees[-1]==end["optimum"]
        assert sum(end["deficits"])==end["s"]==end["remainder_cols"]-end["rank"]
        for r in group:
            assert r["optimum"]==end["optimum"] and r["s"]==end["s"]
            assert r["deficits"][-1]==0 and all(r["deficits"][:-1])
            assert len(r["deficits"])==1+r["regularity"]
        first=next((r for r in group if r["regularity"]<w),None)
        best=degrees.index(end["optimum"])
        def mul(r):
            return sum(r[key+"_mul"] for key in ["grid","nf","filter","heads"])
        out.writerow([w,t,end["s"],first["k"] if first else "-",best,end["optimum"],
                      ":".join(map(str,degrees)),mul(first) if first else "-",mul(end),
                      mul(end)+sum(r["heads_mul"] for r in group[:-1]),end["raw_mul"]])
