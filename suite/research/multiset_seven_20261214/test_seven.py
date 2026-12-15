"""Verify all 73 classifications, 34 constructions and fixed control costs."""
import csv
import hashlib
import json
import math
from pathlib import Path
import sys
import unittest

import seven
# The two earlier studies both supply build.py. Bind the nested constructor
# before importing the older single-coordinate helpers.
sys.path.insert(0,str(seven.parent))
import apply
import fixed
from test_nested import check_table, zeros, F, rank, lift, minimum


def read(path):
    with path.open() as src:
        return list(csv.DictReader(src))


def series(path):
    return json.loads(path.read_text())


def check(dest):
    grids = [[x for _,x in zeros(t)] for t in range(13)]
    parent = seven.parent
    for t,pts in enumerate(grids):
        for a in range(1,8):
            assert seven.target(t,a)==minimum(t,a,len(pts))
    assert [len(grids[t]) for t in (4,8,11)]==[55]*3
    triples = series(parent/'winners.json')['triples']
    plans = series(dest/'plans.json')
    rows = read(dest/'extensions.csv')
    counts = read(dest/'counts.csv')
    assert len(triples)==73 and len(plans)==34
    verified = 0
    for i,(triple,row,count) in enumerate(zip(triples,rows,counts,strict=True)):
        assert int(count['index'])==i
        assert [row[k] for k in 'xyz']==triple
        p = [{w:1} for w in triple]
        for t,pts in enumerate(grids):
            grid = lift(pts,p)
            D = minimum(t,3,len(pts))
            r = rank(F,grid,2)
            if 'r'+str(t) in row:
                assert int(row['r'+str(t)])==r
            assert (r if D==3 else rank(F,grid,3))==len(pts)
        if row['status']=='blocked4':
            assert int(row['r4'])<28 and str(i) not in plans and int(count['chains'])==0
            continue
        seq = plans[str(i)]
        assert len(seq)==7 and seq[:3]==p
        assert all(len(poly) in (1,2) and
                   all(2<=len(w)<=4 and list(w)==sorted(w) and set(w)<=set('012')
                       and 1<=v<=12 for w,v in poly.items()) for poly in seq)
        if int(count['chains']):
            assert row['status']=='mono'
            assert seq[3:]==[{row['a'+str(a)]:1} for a in range(4,8)]
        else:
            assert row['status']=='exhausted' and list(map(len,seq))==[1,1,1,1,1,2,1]
        # Check every prefix against the first attainable full layer.
        for a in range(1,8):
            for t,pts in enumerate(grids):
                D = minimum(t,a,len(pts))
                assert math.comb(3+a+D-2,D-2)<len(pts)
                assert rank(F,lift(pts,seq[:a]),D-1)==len(pts)
                verified += 1
    print('verified',verified,'prefix ranks',flush=True)

    src = dest/'actions.jsonl'
    with src.open() as stream:
        inputs = [json.loads(next(stream)) for _ in range(13)]
    base = Path(fixed.__file__).parent
    banks = series(base/'formulas.json')
    prev,_ = fixed.apply(inputs,banks)
    digest = hashlib.sha256((json.dumps(prev,separators=(',',':'))+'\n').encode()).hexdigest()
    assert digest==(base/'outputs.sha256').read_text().splitlines()[1].split()[0]
    apply.apply(src,dest)
    assert hashlib.sha256((dest/'fixed.json').read_bytes()).hexdigest()==(
        parent/'outputs.sha256').read_text().splitlines()[2].split()[0]
    prior = {(r['t'],r['a']):r for r in series(dest/'fixed.json') if r['mode']=='mono'}
    oldprior = {k:check_table(r,grids[k[0]],r['p']) for k,r in prior.items()}
    choices = series(dest/'selected.json')
    assert len(choices)==36 and all(choices[k]==v for k,v in plans.items())
    assert sum(int(r['chains']) for r in counts)==1818
    assert min(int(r['min_total']) for r in counts if int(r['chains']))==23
    assert sum(int(r['chains'])>0 for r in counts)==14
    assert sum(r['status']=='blocked4' for r in rows)==39
    for key,terms,total in [('deg23',7,23),('deg22',8,22)]:
        seq = choices[key]
        assert len(seq)==7 and sum(map(len,seq))==terms
        degrees = [max(map(len,p)) for p in seq]
        assert max(degrees)==4 and sum(degrees)==total
        assert all(2<=len(w)<=4 and sorted(w)==list(w) and set(w)<=set('012')
                   and 1<=v<13 for p in seq for w,v in p.items())
    tables = series(dest/'tables.json')
    keys = {(r['t'],r['D']) for r in tables}
    controls = {(r['t'],r['D']):check_table(r,grids[r['t']],banks[r['bank']][:r['a']])
                for r in prev if (r['t'],r['D']) in keys}
    assert keys==set(controls)
    expected = {(key,t,a) for key in ('6','8','deg23','deg22') for t in range(13) for a in range(1,8)}
    with (dest/'costs.csv').open() as stream:
        for r,(index,*fields) in zip(tables,list(csv.reader(stream))[1:],strict=True):
            t,a,D = r['t'],r['a'],r['D']
            expected.remove((index,t,a))
            assert D==minimum(t,a,len(grids[t]))
            assert r['index']==index and r['p']==choices[index][:a]
            actual = check_table(r,grids[t],r['p'])
            key = t,min(a,3)
            if a<=2 and index in ('6','8'):
                assert all(r[k]==prior[key][k] for k in ('regularity','rows','tails'))
            assert list(map(int,fields))==[t,D,*actual,*controls[t,D],
                                            key[1],prior[key]['D'],*oldprior[key][-2:]]
    assert not expected
    print('verified',len(tables),'graphs',len(controls),'degree controls',len(prior),'nested controls')


class SevenTests(unittest.TestCase):
    def test_seven(self):
        counts = [57,56,26,27,55,56,27,42,55,26,56,55,56]
        for t,n in enumerate(counts):
            for a in range(1,8):
                self.assertEqual(seven.target(t,a),minimum(t,a,n))
        self.assertEqual([seven.count(a) for a in range(3,8)],[28,36,45,55,66])


if __name__=='__main__':
    if len(sys.argv)>1 and not sys.argv[1].startswith('-'):
        check(Path(sys.argv.pop(1)))
    unittest.main()
