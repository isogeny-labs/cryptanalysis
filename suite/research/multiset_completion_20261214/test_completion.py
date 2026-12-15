"""Check both exported assignments against the original determinant fibers."""
from collections import Counter
import csv
import json
from pathlib import Path
import sys
import unittest

from diagnose import check
sys.path.insert(0, str(Path('../multiset_scaled_20261214').resolve()))
from test_scaled import audit

DEST = EXE = None


def weight(v):
    return sum(x != 0 for x in v)


def records(path):
    with path.open() as stream:
        return list(csv.DictReader(stream))


def assignments(data):
    # Reconstruct every site index and every omitted position from the decoder.
    sites = sorted({tuple(p) for f in data['fibers'] for p in f['decode']})
    assert len(sites) == 295
    result = [[-1] * 13 for _ in range(58)]
    for t, f in enumerate(data['fibers']):
        for j, p in zip([0] + f['picks'], f['decode'], strict=True):
            result[j][t] = sites.index(tuple(p))
    return result


class CompletionTests(unittest.TestCase):
    def test_completion(self):
        if DEST is None:
            self.skipTest('run ./replay.sh to regenerate the exports')
        for name, initial, nine, ten, decoder, domains in [
                ('.', 11877, 2386, 7144, 1661, 16),
                ('alternate', 11848, 2437, 7247, 1620, 17)]:
            src, dest = Path(name), DEST / name
            before = json.loads((dest / 'before.json').read_text())
            after = json.loads((dest / 'scaled.json').read_text())
            self.assertEqual(before['fibers'], after['fibers'])
            self.assertEqual(sum(map(weight, before['forms'])), initial)
            for a, b in zip(before['forms'], after['forms'], strict=True):
                self.assertLessEqual(weight(b), weight(a))
            path = src / 'assignments.txt'
            self.assertEqual(check(path, 18), [])
            rows = [list(map(int, r.split())) for r in path.read_text().splitlines()]
            self.assertEqual(assignments(after), rows)
            scopes = [sum(1 << t for t, i in enumerate(r) if i >= 0) for r in rows[1:]]
            self.assertEqual(len(set(scopes)), domains)
            self.assertTrue(all((s & 7475).bit_count() == 7 for s in scopes[:18]))
            self.assertEqual(sum(bool(s & 128) for s in scopes[:18]), 5)
            self.assertEqual(Counter(scopes[18:]),
                             {8191: 11, 8119: 11, 8187: 1, 7675: 13, 7991: 2, 7547: 1})
            raw = dest / 'raw'
            raw.mkdir()
            (raw / 'scaled.json').write_bytes((dest / 'before.json').read_bytes())
            audit(raw, EXE)
            audit(dest, EXE)
            self.assertEqual((raw / 'audit.csv').read_bytes(), (dest / 'audit.csv').read_bytes())
            for filename in ('degrees.csv', 'audit.csv'):
                self.assertEqual((src / filename).read_bytes(), (dest / filename).read_bytes())
            degrees = records(dest / 'degrees.csv')
            self.assertEqual([int(r['degree']) for r in degrees], [9]*18 + [10]*39)
            self.assertEqual(sum(int(r['terms']) for r in degrees[:18]), nine)
            self.assertEqual(sum(int(r['terms']) for r in degrees[18:]), ten)
            fibers = records(dest / 'audit.csv')
            self.assertEqual(sum(int(r['terms']) for r in fibers), 15005)
            self.assertEqual(sum(int(r['decoder']) for r in fibers), decoder)
            print(name, nine + ten, decoder, 15005 + nine + ten + decoder)


if __name__ == '__main__':
    if len(sys.argv) == 3:
        DEST, EXE = map(Path, sys.argv[1:])
        del sys.argv[1:]
    unittest.main()
