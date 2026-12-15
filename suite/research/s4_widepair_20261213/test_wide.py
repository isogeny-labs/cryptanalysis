"""Frozen evidence checks. No solver or reference point data needed."""
import csv
import hashlib
import lzma
from math import comb
from pathlib import Path
import unittest


def load(name):
    data=lzma.decompress(Path(name+'.csv.xz').read_bytes())
    pins={row.split()[1]:row.split()[0] for row in Path('outputs.sha256').read_text().splitlines()}
    assert hashlib.sha256(data).hexdigest()==pins[name+'.csv']
    return [{k:int(v) for k,v in row.items()} for row in csv.DictReader(data.decode().splitlines())]


class Wide(unittest.TestCase):
    def test_widepair(self):
        rows=load('results')
        audit=load('audit')
        cases=[(m,t) for m in range(8192) if m.bit_count()>=12 for t in range(13)]
        self.assertEqual(len(rows),182)
        self.assertEqual(sum(r['n'] for r in rows),6863)
        self.assertEqual(min(r['n'] for r in rows),10)
        self.assertEqual(max(r['n'] for r in rows),57)
        self.assertEqual([sum(r[k] for r in rows) for k in ('mul','add','inv')],
                         [1482655459,1471518871,69000])
        for (mask,t),r,a in zip(cases,rows,audit,strict=True):
            w=mask.bit_count()
            n=r['n']
            grid=comb(w+2,3)
            self.assertEqual((r['width'],r['mask'],r['t']),(w,mask,t))
            self.assertEqual((a['mask'],a['t'],a['n']),(mask,t,n))
            self.assertEqual((a['grid_rows'],a['quartic_rows']),(969-grid,grid-10))
            self.assertEqual((a['affine_rank'],a['head_rank']),(1653-n,1596))
            self.assertEqual(r['seeds']+comb(w-2,3)+sum(r['p'+str(i)] for i in (1,2,3)),grid-n)
            self.assertLess(comb(w+1,3),grid-n)
            self.assertGreater(r['p3'],0)
            for i in (1,2,3):
                self.assertLessEqual(r['p'+str(i)],r['v'+str(i)])
                self.assertLessEqual(r['v'+str(i)],comb(w-2+i,2))
            for k in ('mul','add','inv'):
                self.assertLessEqual(r['setup_'+k],r[k])
        self.assertEqual(Path('obstruction.txt').read_text().splitlines()[-1],'s VERIFIED')


if __name__=='__main__':
    unittest.main()
