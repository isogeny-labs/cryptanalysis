"""Matched input and arithmetic receipts."""
import csv
from hashlib import sha256
from pathlib import Path
import unittest

HERE=Path(__file__).resolve().parent


class Costs(unittest.TestCase):
    def test_powergrid(self):
        data=(HERE/'costs.csv').read_bytes()
        self.assertEqual(sha256(data).hexdigest(),(HERE/'outputs.sha256').read_text().split()[0])
        old=(HERE/'../s4_associators_20261213/costs.csv').read_bytes()
        self.assertEqual(sha256(old).hexdigest(),'03ac5d9efbfb7840ae3ae3f137702c9d3ec070e5e002cdabee6451e2969cb510')
        before=list(csv.DictReader(old.decode().splitlines()))
        after=list(csv.DictReader(data.decode().splitlines()))
        self.assertEqual(len(after),39)
        total=[0]*3
        for a,b in zip(before,after,strict=True):
            for k in ('mask','t','n'):
                self.assertEqual(a[k],b[k])
            counts=[sum(int(v) for k,v in b.items() if k.endswith('_'+key))
                    for key in ('mul','add','inv')]
            w=int(a['mask']).bit_count()
            self.assertEqual(counts[2],w*(w+1)*(w+2)//6)
            original=sum(int(a[k]) for k in ('base_mul','scale','forward','back'))
            self.assertLess(10*counts[0],original)
            self.assertEqual(counts[0]<int(a['base_mul']),w<=11)
            total=[x+y for x,y in zip(total,counts)]
        self.assertEqual(total,[93859018,94590771,5460])


if __name__=='__main__':
    unittest.main()
