"""Independent evaluation of completions and control tables on sorted triples."""
from collections import Counter
import csv
import hashlib
import itertools as it
import json
from pathlib import Path
import sys
import unittest

import complete as c
import construct
import tables
import fixed
from test_nested import check_table, lift, minimum, rank, F, zeros


def read(path):
    return json.loads(path.read_text())


def digest(tables):
    return hashlib.sha256((json.dumps(tables,separators=(',',':'))+'\n').encode()).hexdigest()


def degrees(seq):
    return [max(map(len,p)) for p in seq]


def audit_classes(dest,pts,plans):
    parent = c.parent
    groups = read(dest/'groups.json')
    starts = {}
    triples = read(c.seven.parent/'winners.json')['triples']
    freq = Counter()
    with (dest/'classes.csv').open() as src:
        rows = list(csv.reader(src))[1:]
    assert len(rows)==1818
    for idx,*words,g in rows:
        assert words[:3]==triples[int(idx)] and len(set(words))==len(words)==7
        freq[int(idx)] += 1
        assert len(words[0])==len(words[1])==4
        first = starts.setdefault(int(g),[{w:1} for w in words])
        assert sorted(next(iter(p)) for p in first)==sorted(words)
    with (parent/'counts.csv').open() as src:
        for r in csv.DictReader(src):
            assert freq[int(r['index'])]==int(r['chains'])
    assert len(starts)==154 and len(groups)==156
    selected = read(parent/'selected.json')
    assert set(plans)=={'6','8','deg22','deg23'}
    for name,g in [('6',3),('8',154),('deg22',155),('deg23',118)]:
        first = selected[name]
        if g>=154:
            starts[g]=first
        else:
            assert sorted(next(iter(p)) for p in first)==sorted(next(iter(p)) for p in starts[g])
        assert plans[name]==first+[{w:1} for w in groups[g][2]]
        for a in range(1,8):
            for t,grid in enumerate(pts):
                L = minimum(t,a,len(grid))-1
                assert rank(F,lift(grid,first[:a]),L)==len(grid)
    hs = [[rank(F,grid,e) for e in range(7)] for grid in pts]
    assert [max(len(grid)-h[e] for grid,h in zip(pts,hs)) for e in range(2,6)]==[47,37,23,6]
    caps = [max(4,max(next(e for e,n in enumerate(h) if n>=min(k+4,len(grid)))
                       for grid,h in zip(pts,hs))) for k in range(1,54)]
    assert caps==[4]*17+[5]*3+[6]*33
    for j,(g,ranks,tail) in enumerate(groups):
        assert g==j and len(tail)==46 and ranks==[11]*13
        assert all(2<=len(w)<=6 and sorted(w)==list(w) and set(w)<=set('012') for w in tail)
        seq = starts[g]+[{w:1} for w in tail]
        profile = degrees(seq)
        assert sum(profile)==219 and [max(profile[:k]) for k in range(1,54)]==caps
        for grid in pts:
            # A square nonsingular matrix implies independence for every earlier
            # subset of its columns and full span for all later supersets.
            square = lift(grid,seq[:len(grid)-4])
            assert F.rank([[1,*x] for x in square])==len(grid)
    print('verified 1818 ordered starts, 156 completions and 2028 square matrices',flush=True)


def quadratic(r,grid,seq):
    n = len(grid)
    assert r['regularity']==r['D']==2 and len(seq)==r['a']==n-4
    assert list(map(tuple,r['tails']))==[()]+[(i,) for i in range(n-1)]
    vals = [[1,*x] for x in lift(grid,seq)]
    assert F.rank(vals)==n
    heads = set(it.combinations_with_replacement(range(n-1),2))
    nnz = 0
    for (i,j),row in r['rows']:
        heads.remove((i,j))
        assert len(row)==n and all(0<=x<13 for x in row)
        nnz += sum(bool(c) for c in row)
        for x in vals:
            assert (sum(map(int.__mul__,x,row))-x[i+1]*x[j+1])%13==0
    assert not heads
    return [n-4,sum(map(len,seq)),sum(degrees(seq)),n*(n-1)//2,n*n*(n-1)//2,nnz]


def check(source,dest):
    pts = [[x for _,x in zeros(t)] for t in range(13)]
    plans = read(dest/'plans.json')
    audit_classes(dest,pts,plans)
    with source.open() as stream:
        inputs = [json.loads(next(stream)) for _ in pts]
    base = Path(fixed.__file__).parent
    banks = read(base/'formulas.json')
    ref,_ = fixed.apply(inputs,banks)
    assert digest(ref)==(base/'outputs.sha256').read_text().splitlines()[1].split()[0]
    old = {r['t']:quadratic(r,pts[r['t']],banks['linear'][:r['a']]) for r in ref if r['D']==2}
    # Reproduce the canonical plan order in #2856/tables.py for its byte digest.
    previous = tables.construct(source,{k:plans[k][:7] for k in ('6','8','deg23','deg22')})
    assert digest(previous)==(c.parent/'outputs.sha256').read_text().split()[0]
    cubic = {}
    for r in previous:
        t,a = r['t'],r['a']
        if r['D']==3 and a==next(i for i in range(1,8) if minimum(t,i,len(pts[t]))==3):
            m = check_table(r,pts[t],r['p'])
            cubic[r['index'],t] = [a,*m[2:]]
    assert len(old)==13 and len(cubic)==52
    data = read(dest/'tables.json')
    construct.costs(dest,data,{t:v[-1] for t,v in old.items()})
    expected = set(it.product(plans,range(13)))
    with (dest/'costs.csv').open() as stream:
        for r,(name,t,*vals) in zip(data,list(csv.reader(stream))[1:],strict=True):
            t = int(t)
            expected.remove((name,t))
            assert r['t']==t and name==r['index'] and r['p']==plans[name][:r['a']]
            result = quadratic(r,pts[t],r['p'])
            assert list(map(int,vals))==[*result,*old[t],*cubic[name,t]]
    assert not expected
    print('verified 52 first quadratic tables, 13 quadratic and 52 cubic controls')


class FrontierTests(unittest.TestCase):
    def test_frontier(self):
        plans = read(Path(__file__).with_name('plans.json'))
        for name,seq in plans.items():
            self.assertEqual(len(seq),53)
            self.assertEqual(sum(degrees(seq)),219)
            self.assertEqual(sum(map(len,seq)),53 if name in ('6','deg23') else 54)


if __name__=='__main__':
    if len(sys.argv)>2:
        check(Path(sys.argv.pop(1)),Path(sys.argv.pop(1)))
    unittest.main()
