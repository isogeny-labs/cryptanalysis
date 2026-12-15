"""Check all selected sizes and minimize over possible linear head ranks."""
import csv
import lzma
import unittest
from pathlib import Path


def records(name):
    with lzma.open(Path(__file__).with_name(name + '.csv.xz'), 'rt') as stream:
        return list(csv.DictReader(stream))


class Budget(unittest.TestCase):
    def test_qbudget(self):
        compact = records('compact')
        self.assertEqual(len(compact), 891)
        table = iter(records('budgets'))
        for row, ranks in zip(compact, records('compact-ranks'), strict=True):
            ident = row['mask'], row['t']
            self.assertEqual(ident, (ranks['mask'], ranks['t']))
            n, a, low = (int(row[f]) for f in ('dim', 'h1', 'minimum'))
            high = n - a
            self.assertLessEqual(low, high)
            for k in range(10):
                b = next(table)
                self.assertEqual((b['mask'], b['t'], int(b['budget'])), (*ident, k))
                best = ('2', str(high)) if k >= high else (
                    ('3', str(low)) if k >= low else ('neither', ''))
                self.assertEqual((b['category'], b['least_aux']), best)
            self.assertEqual((ranks['dreg'], row['aux']), best)
            v = 3 + int(row['aux'])
            affine = a + int(row['aux']) - 1
            self.assertEqual(int(ranks['free']), affine)
            bounds = []
            for s in range(affine, v+1):
                if ranks['dreg'] == '2':
                    bounds.append(v-s + s*(s+1)//2)
                else:
                    cubics = s*(s+1)*(s+2)//6
                    bounds.append(v-s + (cubics+s-1)//s)
            self.assertEqual(int(row['rows']), min(bounds))
        self.assertIsNone(next(table, None))
