"""Exact records, size profile and matched cold costs."""
import csv
import hashlib
import lzma
from pathlib import Path
import unittest


def load(name):
    pins={r.split()[1]:r.split()[0] for r in Path('outputs.sha256').read_text().splitlines()}
    data=lzma.decompress(Path(name+'.log.xz').read_bytes())
    assert hashlib.sha256(data).hexdigest()==pins[name+'.log']
    meta,*lines=data.decode().splitlines()
    return list(map(int,meta.split(',')[1:])),[
        {k:int(v) for k,v in row.items()} for row in csv.DictReader(lines)]


class Homogeneous(unittest.TestCase):
    def test_emission(self):
        old,orig=load('orig')
        new,rows=load('new')
        self.assertEqual(old,[242528029,242118713,871,553340,197676,2])
        self.assertEqual(new,[1038002,1017048,835,46488,8105,2])
        cases=[(m,t) for m in range(8192) if m.bit_count()>=12 for t in range(13)]
        self.assertEqual(len(cases),182)
        for o,r,case in zip(orig,rows,cases,strict=True):
            for table in (o,r):
                self.assertEqual((table['mask'],table['t']),case)
                self.assertEqual(table['add'],table['mul']+1918)
                self.assertEqual(table['inv'],0)
            self.assertLess(100*r['mul'],959*969**2)
            self.assertLess(13*r['mul'],o['mul'])
            self.assertLess(r['nnz'],o['nnz'])
        def totals(table):
            return [sum(r[k] for r in table) for k in ('mul','add','nnz')]
        self.assertEqual(totals(orig),[19564041625,19564390701,177432240])
        self.assertEqual(totals(rows),[1426909300,1427258376,70054051])

    def test_profile(self):
        candidates=[]
        for a in range(35):
            for b in range(35-a):
                for c in range(35-a-b):
                    d=34-a-b-c
                    if a*(a+1)//2>=153 and a*b>=136 and a*c+b*(b+1)//2>=120 and a*d+b*c>=105:
                        candidates.append((a,b,c,d))
        self.assertEqual(candidates,[(17,8,5,4)])


if __name__=='__main__':
    unittest.main()
