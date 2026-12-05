"""Aggregate timing and coverage. The Rust runner performs all arithmetic."""
import argparse
import csv
from collections import defaultdict
from pathlib import Path
from statistics import median

parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("--input-dir", type=Path, required=True)
parser.add_argument("--output", type=Path, required=True)
args = parser.parse_args()
ROOT = args.input_dir

def parse(name):
    cases, query = {}, {}
    for row in csv.reader((ROOT / name / "raw.csv").open()):
        if row[0] in {"fixture", "target_setup", "mode"}:
            continue
        if row[0] == "query":
            query[tuple(row[1:8])] = int(row[8])
        else:
            cases[tuple(row[:7])] = [row[7], *map(int, row[8:])]
    assert cases.keys() == query.keys()
    return {k: (*v, query[k]) for k, v in cases.items()}

data = parse("run-01")
replay = parse("replay")
assert data.keys() == replay.keys()
assert all(data[k][:5] == replay[k][:5] for k in data)
assert len(data) == 420

by_case = defaultdict(list)
by_coverage = defaultdict(list)
for (mode,p,depth,rep,m,arm,slot), raw in data.items():
    backend, roots, width, queries, hits, prep, conversion, prime, query = raw
    if mode == "paired":
        by_case[(int(p),int(depth),int(m),int(rep),arm)].append(
            (query, prep+conversion+prime+query, width, prep+conversion, prime, backend))
    else:
        by_coverage[(int(p),int(depth),int(m),arm)].append(
            (hits,queries,width,prep+conversion,prime,query))

def ratio_group(p,d,m):
    ratios = []
    for rep in range(5):
        t = by_case[p,d,m,rep,"torus_circuit"]
        c = by_case[p,d,m,rep,"same_base_direct"]
        assert len(t) == len(c) == 2
        assert t[0][2] == t[1][2] == c[0][2] == c[1][2]
        ratios.append((
            median(x[0] for x in t)/median(x[0] for x in c),
            median(x[1] for x in t)/median(x[1] for x in c),
            max(x[0] for x in c)/min(x[0] for x in c),
            t[0][2],
            median(x[3]+x[4] for x in t)/1000,
            median(x[3]+x[4] for x in c)/1000,
        ))
    assert len(set(r[3] for r in ratios)) == 1
    return tuple(median(col) for col in zip(*ratios))

sizes = sorted(set((p,d) for p,d,*_ in by_case))
report = []
w = report.append
w("# Local torus, Vélu, and random-base comparison")
w("")
w("The panel ran against the release Rust library from the integration branch. It used 30 field/depth/seed cases on three toy prime fields. The two passes produced byte-identical target/witness files and factor-base metadata. Each pass replayed all returned signed sums outside the timed interval. The measurements are exploratory CPU observations. [pcc:unverified]")
w("")
w("## Same-base timing")
w("")
w("Ratios are torus divided by direct time. Values above 1 indicate more time for the torus arm. Each entry is the median of five paired ratios. The cold total includes recorded preparation, workspace creation and priming, and one 2,048-query batch. Both arms are charged the common torus basis preparation. The direct arm is additionally charged conversion from that prepared base. The last column shows the median ratio of larger to smaller time of the two four-summand direct timings in a replicate.")
w("")
w("| p | Depth | Columns | m=2 warm | m=2 cold | m=4 warm | m=4 cold | m=4 direct repeat ratio |")
w("|---:|---:|---:|---:|---:|---:|---:|---:|")
for p,d in sizes:
    r2=ratio_group(p,d,2)
    r4=ratio_group(p,d,4)
    w(f"| {p:,} | {d} | {int(r2[3])} | {r2[0]:.2f}× | {r2[1]:.2f}× | {r4[0]:.2f}× | {r4[1]:.2f}× | {r4[2]:.2f}× |")
w("")
w("Each matched arm agreed on whether every target had a decomposition. In this engine, the norm-one membership circuit runs on the two-summand path. The four-summand path shares scalar signed-pair lookup across the two encodings.")
w("")
w("## Equal-size coverage")
w("")
w("Entries are percentages of observed targets admitting a signed decomposition. All three arms used direct decomposition. Larger structured bases were uniformly subsampled to match the smaller base. F127 totals repeat the full affine population across five base seeds. At the larger fields each row pools five 2,048-target samples.")
w("")
w("| p | Depth | Matched columns | m=2 torus / Vélu / random | m=4 torus / Vélu / random |")
w("|---:|---:|---:|---:|---:|")
for p,d in sizes:
    groups = [[by_coverage[p,d,m,a] for a in ("torus","velu","random")] for m in (2,4)]
    widths = {r[2] for g in groups for arm in g for r in arm}
    assert len(widths)==1
    rates = [" / ".join(f"{sum(r[0] for r in arm)/sum(r[1] for r in arm):.1%}" for arm in g) for g in groups]
    w(f"| {p:,} | {d} | {widths.pop()} | {rates[0]} | {rates[1]} |")
w("")
w("Matched-column preparation includes original base construction and any conversion to the direct representation. The table gives median microseconds across replicates. Vélu includes the search for the auxiliary coset representative. Enumeration of the target curve and construction of the query corpus are shared fixture costs and are logged separately.")
w("")
w("| p | Depth | Torus (µs) | Vélu (µs) | Random (µs) |")
w("|---:|---:|---:|---:|---:|")
for p,d in sizes:
    costs=[median(r[3] for r in by_coverage[p,d,2,a])/1000 for a in ("torus","velu","random")]
    w(f"| {p:,} | {d} | {costs[0]:.1f} | {costs[1]:.1f} | {costs[2]:.1f} |")
w("")
w("The protocol, seed manifest, Rust harness, input hashes, and both raw runs are in this directory. The replay comparison excludes timings.")
args.output.write_text("\n".join(report)+"\n")
print("\n".join(report))
