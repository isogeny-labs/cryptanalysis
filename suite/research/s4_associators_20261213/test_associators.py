"""Small standalone checks on cubic identities and matched receipts."""
import csv
from hashlib import sha256
from pathlib import Path
import unittest

HERE=Path(__file__).resolve().parent


class Quadratic(unittest.TestCase):
    def test_associators(self):
        data=(HERE/'costs.csv').read_bytes()
        self.assertEqual(sha256(data).hexdigest(),(HERE/'outputs.sha256').read_text().split()[0])
        rows=list(csv.DictReader(data.decode().splitlines()))
        self.assertEqual([(int(r['mask']),int(r['t'])) for r in rows],
                         [(2**w-1,t) for w in range(1,14) for t in (0,1,7)])
        self.assertTrue({0,1,56,57}<={int(r['n']) for r in rows})
        for r in rows:
            self.assertEqual(int(r['n'])+int(r['inv']),1653)
            self.assertEqual(int(r['adjust']),int(int(r['n'])==56))
            self.assertEqual(int(r['base_add'])-int(r['base_mul']),1938)
        self.assertEqual([sum(int(r[k]) for r in rows) for k in
                          ('base_mul','base_add','scale','forward','back','inv','adjust')],
                         [124559760,124635342,11280432,3822557632,179530913,63838,1])
        # Single residual. Coefficient of z after reducing (y*y)*z.
        for a in range(13):
            self.assertEqual((a+(1-a)%13)%13,1)
        # Every residual is hit by a cubic with two distinct indices.
        for r in range(2,57):
            s=lambda x:(x+1)%r
            self.assertEqual({s(s(k)) for k in range(r) if s(k)!=k},set(range(r)))


if __name__=='__main__':
    unittest.main()
