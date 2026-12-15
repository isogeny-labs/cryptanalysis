"""Byte-bound cold-cost comparison to the canonical block constructor."""
from hashlib import sha256
from pathlib import Path
import csv
import unittest

HERE=Path(__file__).resolve().parent


def load_csv(path,pin):
    raw=path.read_bytes()
    if sha256(raw).hexdigest()!=pin:
        raise ValueError(path)
    return list(csv.DictReader(raw.decode().splitlines()))


class Projection(unittest.TestCase):
    def test_projection(self):
        old=load_csv(HERE/'../s4_factorgrid_20261213/costs.csv',
                     'd56c60fe3b372260286b6c57c577bd849e7d964e8a5a134993102b4ba57c0028')
        pins={r.split()[1]:r.split()[0] for r in (HERE/'outputs.sha256').read_text().splitlines()}
        current=load_csv(HERE/'costs.csv',pins['costs.csv'])
        compare=load_csv(HERE/'comparison.csv',pins['comparison.csv'])
        self.assertEqual({(r['mask'],r['t']) for r in current},
                         {(r['mask'],r['t']) for r in compare})
        self.assertEqual(len(compare),39)
        self.assertEqual([sum(int(r[k]) for r in compare) for k in
                          ('copy_mul','copy_add','distinct_mul','distinct_add')],
                         [9736749,10283597,6886362,7290282])
        self.assertEqual(len(current),39)
        self.assertEqual(max(int(r['peak']) for r in current),293562)
        self.assertEqual(max(int(r['peak'])+40*int(r['monomials']) for r in current),332162)
        total=[0,0,0]
        hits=[0,0]
        for a,b in zip(old,current,strict=True):
            for k in ('mask','t','n'):
                self.assertEqual(a[k],b[k])
            n=int(b['n'])
            for j,k in enumerate(('mul','add','inv')):
                before=sum(int(x) for name,x in a.items() if name.endswith('_'+k))
                after=int(b[k])
                total[j]+=after
                if j==2:
                    self.assertEqual(after,before)
                else:
                    hits[j]+=int(2*after<=before)
                    self.assertEqual(after==before,n<=1)
                    self.assertLessEqual(after,before)
            self.assertEqual(int(b['probes']),int(b['monomials'])*max(0,2*n-1))
            self.assertLessEqual(int(b['largest']),int(b['monomials']))
            self.assertEqual(int(b['live']),int(b['monomials'])*2+n*int(b['roots']))
        self.assertEqual(total,[2702430,6037211,5460])
        self.assertEqual(hits,[11,4])
        self.assertLessEqual(2*total[0],13756969)
        self.assertLessEqual(2*total[1],13764598)


if __name__=='__main__':
    unittest.main()
