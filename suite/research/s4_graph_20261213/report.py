"""Validate the panel join and render the graph comparison."""
import csv
import gzip
import lzma
from collections import Counter
from math import comb

with gzip.open('../s4_floor_20261213/results.csv.gz', 'rt') as f:
    panel = list(csv.DictReader(f))
with lzma.open('results.csv.xz', 'rt') as f:
    rows = list(csv.DictReader(f))
assert len(rows) == 10 * len(panel) == 8910
hits = Counter()
for i, ref in enumerate(panel):
    block = rows[10*i:10*i+10]
    assert ref['endpoint'] == block[0]['profile']
    n = int(ref['survivors'])
    d = len(ref['endpoint'].split(':')) - 1
    bound = 1 + max(d//2, next(j for j in range(d) if comb(j+4,4)-comb(j+2,4) >= n))
    for k, row in enumerate(block):
        assert all(row[x] == ref[x] for x in ('mask','t'))
        assert int(row['form']) == k and int(row['plain']) == d
        g = int(row['cutoff'])
        gains = list(map(int, row['profile'].split(':')))
        assert sum(gains) == n and len(gains) == g+1 and gains[-1] == 0
        assert bound <= g <= d
        for key, v in [('layer', 2), ('through', 3)]:
            size = comb(g+v+bool(k), v+bool(k))
            assert int(row[key]) == size
            assert int(row['q_'+key]) == size - (comb(g+v-1,v+1) if k else 0)
    best = min(int(row['cutoff']) for row in block)
    hits[best-bound, int(block[7]['cutoff'])-bound] += 1
print('Gaps to bound (best, form 7)', hits)
for key in ('layer','through','q_layer','q_through','mul','relations'):
    print(key, Counter((a > b)-(a < b) for a,b in zip(
        (int(r[key]) for r in rows[7::10]), (int(r[key]) for r in rows[::10]))))

svg = ['<svg xmlns="http://www.w3.org/2000/svg" width="850" height="513" font-family="DejaVu Sans" fill="#152943">',
       '<rect width="100%" height="100%" fill="#f6f9fc"/>']
def label(x, y, value, size=15, anchor='start', color='#152943'):
    svg.append(f'<text x="{x}" y="{y}" text-anchor="{anchor}" font-size="{size}" fill="{color}">{value}</text>')
label(24,36,'How much does one quadratic coordinate save?',25)
label(24,65,'Cutoff change across 891 inputs',16)
label(827,65,'Total monomials through cutoff',16,'end')
colors = ['#dee6ef','#3675a3','#00675f']
for j, title in enumerate(['Tied','Down 1','Down 2']):
    label(176+j*150,97,title,15,'start',colors[j] if j else '#526880')
label(701,97,'Raw',15,'end')
label(827,97,'Graph quotient',15,'end')
for k, name in enumerate(['Plain','u²','v²','r²','uv','ur','vr','uv + r²','ur − v²','Dense (9)']):
    group = rows[k::10]
    counts = Counter(int(r['plain'])-int(r['cutoff']) for r in group)
    assert sum(counts[j] for j in range(3)) == 891
    y = 126+34*k
    label(24,y,name,17)
    x = 137
    for j, color in enumerate(colors):
        w = counts[j]*0.51
        svg.append(f'<rect x="{x}" y="{y-18}" width="{w}" height="24" fill="{color}"/>')
        if w > 30:
            label(x+w/2,y-1,counts[j],14,'middle','#ffffff' if j else '#152943')
        x += w
    for key, xpos in [('through',701),('q_through',827)]:
        label(xpos,y,format(sum(int(r[key]) for r in group),','),16,'end')
label(24,482,'S₄  /  PR #2804  •  Counts include the cutoff degree. The quotient removes graph-head multiples.',14)
label(24,502,'[pcc:unverified]',12)
with open('report.svg','w') as out:
    print(*svg, '</svg>', sep='\n', file=out)
