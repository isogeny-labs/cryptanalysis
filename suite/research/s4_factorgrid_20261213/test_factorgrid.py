"""Validate matched arithmetic and exact partition sizes without numerical dependencies."""
import csv
from hashlib import sha256
from itertools import combinations_with_replacement
from math import comb
from pathlib import Path
import unittest

HERE=Path(__file__).resolve().parent


def rows(path,pin):
    data=path.read_bytes()
    if sha256(data).hexdigest()!=pin:
        raise ValueError(path)
    return list(csv.DictReader(data.decode().splitlines()))


class Factors(unittest.TestCase):
    def test_factorgrid(self):
        direct=rows(HERE/'costs.csv',(HERE/'outputs.sha256').read_text().split()[0])
        prior=rows(HERE/'../s4_powergrid_20261213/costs.csv',
                   '03a8a0c4ca061d0028865f82e1e7cbfc5e96478370ba64ad3d600648212a02a3')
        old=rows(HERE/'../s4_associators_20261213/costs.csv',
                 '03ac5d9efbfb7840ae3ae3f137702c9d3ec070e5e002cdabee6451e2969cb510')
        self.assertEqual([(int(a['mask']),int(a['t'])) for a in direct],
                         [(2**w-1,t) for w in range(1,14) for t in (0,1,7)])
        def total(row,op):
            return sum(int(v) for k,v in row.items() if k.endswith('_'+op))
        for a,b,c in zip(direct,prior,old,strict=True):
            for k in ('mask','t','n'):
                self.assertEqual(a[k],b[k])
                self.assertEqual(a[k],c[k])
            w=int(a['mask']).bit_count()
            self.assertEqual(total(a,'inv'),comb(w+2,3))
            self.assertLess(total(a,'mul'),int(c['base_mul']))
            if w==1:
                self.assertEqual(total(a,'mul'),total(b,'mul'))
            else:
                self.assertLess(total(a,'mul'),total(b,'mul'))
        totals=[sum(total(r,k) for r in direct) for k in ('mul','add','inv')]
        self.assertEqual(totals,[13756969,13764598,5460])
        self.assertLess(totals[0],42012667)

    def test_sizes(self):
        for w in range(1,14):
            widths=[2]*max(1,w//2)
            widths[-1]+=w-sum(widths)
            dims=[]
            for labels in combinations_with_replacement(range(len(widths)),3):
                size=1
                for i,r in enumerate(widths):
                    k=labels.count(i)
                    size*=comb(r+k-1,k)
                dims.append(size)
            self.assertLessEqual(max(dims),12)
            self.assertEqual(sum(dims),comb(w+2,3))


if __name__=='__main__':
    unittest.main()
