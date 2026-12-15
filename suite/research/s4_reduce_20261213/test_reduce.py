"""Check the published panel and the exact operation comparisons."""
import csv
import hashlib
import lzma
from pathlib import Path
import unittest


def records(name, pin):
    data = lzma.decompress(Path(name+'.csv.xz').read_bytes())
    assert hashlib.sha256(data).hexdigest() == Path(pin).read_text().splitlines()[1].split()[0]
    return list(csv.DictReader(data.decode().splitlines()))


class Comparison(unittest.TestCase):
    def test_reduction(self):
        rows = records('counts','outputs.sha256')
        old = records('closure','closure.sha256')
        with lzma.open('../s4_pair_20261213/results.csv.xz','rt') as f:
            ref = list(csv.DictReader(f))
        self.assertEqual(len(rows),891)
        self.assertEqual(Path('outputs.sha256').read_text().split()[0],
                         Path('closure.sha256').read_text().split()[0])
        totals = [0]*4
        wins = [0]*3
        for row, previous, parent in zip(rows,old,ref,strict=True):
            for k in ('mask','t'):
                self.assertEqual(row[k],previous[k])
                self.assertEqual(row[k],parent[k])
            self.assertEqual(row['n'],parent['dim'])
            self.assertEqual(row['profile']+':'+row['n'],previous['profile'])
            self.assertEqual(row['profile'].split(':')[:2],['166','121'])
            self.assertEqual(len(row['profile'].split(':')),4)
            self.assertEqual(row['profile'].split(':')[-1],row['n'])
            self.assertLess(int(row['compact_mul']),int(previous['compact_mul']))
            for j,op in enumerate(('mul','add','inv')):
                def cost(name):
                    return int(row[name+'_'+op])
                self.assertLess(cost('compact'),cost('literal'))
                wins[j] += cost('compact') < cost('setup')+cost('cubic')
            for j,name in enumerate(('compact','literal','setup','cubic')):
                totals[j] += int(row[name+'_mul'])
        self.assertEqual(totals,[6191876910,22208786783,2395137284,557652636])
        self.assertEqual(wins,[14,14,891])


if __name__=='__main__':
    unittest.main()
