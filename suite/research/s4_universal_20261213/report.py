"""Compare rank checks using one cached graph value per survivor."""
import csv
import lzma
from math import comb

def read(path):
    with lzma.open(path, 'rt') as f:
        return list(csv.DictReader(f))

prior = read('../s4_menu_20261213/results.csv.xz')
rows = read('results.csv.xz')
def key(row):
    return row['mask'], row['t']

lookup = {key(row):row for row in rows}
assert len(lookup) == len(rows) == 891 and len(prior) == 1782
for row in prior:
    ref = lookup[key(row)]
    assert ref['n'] == row['n'] and ref['opt'] == row['opt']
    n, d = int(row['n']), int(row['cutoff'])
    # Each old square substitution multiplied by an extra base factor
    # for every z in every column. Cache the square once per survivor.
    row['mul'] = int(row['mul']) + n*(1-comb(d+4,5))
    row['add'] = int(row['sub']) + n
    if row['opt'] == row['cutoff']:
        assert (ref['cols'],ref['quotient']) == (row['cols'],row['quotient'])
for row in rows:
    profile = list(map(int,row['profile'].split(':')))
    assert sum(profile) == int(row['n']) and profile.index(0) == int(row['opt'])
v, r = prior[::2], prior[1::2]
checks = [('Universal',rows)]
for a,b,label in [(v,r,'v'),(r,v,'r')]:
    winners = [x if x['opt']==x['cutoff'] else y for x,y in zip(a,b)]
    probes = [x for x in a if x['opt']!=x['cutoff']]
    checks.extend([(label+' ties',winners),(label+' first',winners+probes)])
checks.append(('Both squares',prior))
for label,group in checks:
    print(label,len(group),*(sum(int(x[k]) for x in group)
          for k in ('cols','quotient','mul','add','inv')))

from collections import Counter
import re
miss = Counter()
reject = Counter()
seen = set()
for line in lzma.open('search.txt.xz','rt').read().splitlines():
    kind = line.split()[0]
    digits = list(map(int,re.findall(r'\d+',line)))
    if kind == 'MISS':
        index,*q,mask,t,rank,n = digits
        assert index == len(seen) and len(q) == 6 and tuple(q) not in seen
        seen.add(tuple(q))
        assert rank < n == int(lookup[str(mask),str(t)]['n'])
        miss[mask,t] += 1
    if kind == 'REJECT':
        mask,t,n = digits
        reject[mask,t] = n
assert reject == miss and sum(miss.values()) == 1271
print('Support of rejected forms',Counter(sum(x!=0 for x in q) for q in seen))
print('First failures', len(miss), miss.most_common(5))
parts = ['<svg xmlns="http://www.w3.org/2000/svg" width="790" height="352" font-family="DejaVu Sans" fill="#183048">',
         '<rect width="100%" height="100%" fill="#f5f8fb"/>']
def label(x,y,s,size=15):
    parts.append(f'<text x="{x}" y="{y}" font-size="{size}">{s}</text>')
label(24,37,'One fixed quadratic reaches every target',25)
label(24,67,'Field products for rank checks with cached graph values, in millions')
for j,(name,group) in enumerate(checks):
    value = sum(int(row['mul']) for row in group)/1e6
    y = 105+35*j
    color = '#067763' if not j else '#396492'
    label(24,y, ['Universal','v² on ties','v² first','r² on ties','r² first','Both squares'][j])
    parts.append(f'<rect x="158" y="{y-17}" width="{value*4.65}" height="23" fill="{color}"/>')
    label(169+value*4.65,y,f'{value:.2f}')
label(24,315,'Tie policies assume known winners. First-choice policies include rejected checks.',14)
label(24,339,'S₄  •  PR #2806  •  [pcc:unverified]',13)
with open('report.svg','w') as f:
    print(*parts,'</svg>',sep='\n',file=f)
