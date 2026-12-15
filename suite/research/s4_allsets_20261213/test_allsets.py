"""Check committed receipts without rebuilding the panel."""
import csv
from hashlib import sha256
import lzma
from math import comb
from pathlib import Path
import unittest

HERE = Path(__file__).resolve().parent


class Certificates(unittest.TestCase):
    def test_allsets(self):
        pins = {name: h for h, name in (line.split() for line in
                (HERE/'outputs.sha256').read_text().splitlines())}

        def rows(name):
            data = ((HERE/name).read_bytes() if name == 'widths.csv' else
                    lzma.decompress((HERE/(name+'.xz')).read_bytes()))
            self.assertEqual(sha256(data).hexdigest(), pins[name])
            return list(csv.DictReader(data.decode().splitlines()))

        width = rows('widths.csv')
        self.assertEqual([int(r['w']) for r in width], list(range(1,14)))
        self.assertEqual(sum(int(r['cases']) for r in width), 106483)
        for w, r in enumerate(width, 1):
            self.assertEqual(int(r['cases']), 13*comb(13,w))
            self.assertEqual(int(r['add'])-int(r['mul']), 1938*int(r['cases']))
        wide = rows('wide.csv')
        self.assertEqual([(int(r['mask']),int(r['t'])) for r in wide],
                         [(m,t) for m in range(8192) if m.bit_count()>=12 for t in range(13)])
        for r in wide:
            delta = int(r['mul'])-int(r['trim_mul'])
            self.assertGreater(delta, 0)
            self.assertEqual(delta+20, int(r['extra_add']))
        cases = rows('examples.csv')
        self.assertEqual(len(cases), 39)
        n = {(int(r['mask']),int(r['t'])):int(r['n']) for r in cases}
        self.assertEqual(set(n), {(2**w-1,t) for w in range(1,14) for t in (0,1,7)})
        self.assertEqual([n[1,0], n[1,1], n[1,7], n[8191,0]], [1,0,1,57])


if __name__ == '__main__':
    unittest.main()
