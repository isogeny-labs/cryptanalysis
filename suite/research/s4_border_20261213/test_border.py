"""Cross-check operation tables and optionally verify the entire binary stream."""
import csv
import hashlib
import lzma
import sys
import unittest
from pathlib import Path


def records():
    data=lzma.decompress(Path("counts.csv.xz").read_bytes())
    assert hashlib.sha256(data).hexdigest()==Path("outputs.sha256").read_text().splitlines()[1].split()[0]
    rows=list(csv.DictReader(data.decode().splitlines()))
    with lzma.open("../s4_reduce_20261213/counts.csv.xz","rt") as f:
        parent=list(csv.DictReader(f))
    assert len(rows)==len(parent)==891
    for row,old in zip(rows,parent,strict=True):
        for k in ("mask","t","n"):
            assert row[k]==old[k]
        for op in ("mul","add","inv"):
            row["baseline_"+op]=int(old["setup_"+op])+int(old["cubic_"+op])
            row["parent_"+op]=int(old["compact_"+op])
            row["initial_"+op]=int(old["setup_"+op])
    return [{k:int(v) for k,v in row.items()} for row in rows]


def report(rows):
    for name in ("baseline","parent","full","lazy","plain","cached","setup"):
        print(name,*(sum(r[name+"_"+op] for r in rows) for op in ("mul","add","inv")))
    for name in ("full","lazy","plain","cached"):
        for op in ("mul","add","inv"):
            delta=[r[name+"_"+op]-r["baseline_"+op] for r in rows]
            worst=rows[delta.index(max(delta))]
            print(name,op,sum(x<0 for x in delta),delta.count(0),sum(x>0 for x in delta),
                  min(delta),max(delta),worst["mask"],worst["t"])
    for k in ("d8","d9","d10"):
        v=[r[k] for r in rows]
        print(k,min(v),max(v),sum(v))


def verify(path,stream):
    sys.path.insert(0,"../s4_reduce_20261213")
    import audit
    rows=records()
    with open(path,"rb") as f:
        # Parent verifier cross-checks setup against its cubic construction.
        for r in rows:
            for op in ("mul","add","inv"):
                r["setup_"+op]=r["initial_"+op]
        audit.verify(f,[{k:str(v) for k,v in row.items()} for row in rows],stream)


class Result(unittest.TestCase):
    def test_border(self):
        data=records()
        self.assertEqual(Path("outputs.sha256").read_text().split()[0],
                         Path("../s4_reduce_20261213/outputs.sha256").read_text().split()[0])
        original=lzma.decompress(Path("full.csv.xz").read_bytes())
        assert hashlib.sha256(original).hexdigest()==Path("full.sha256").read_text().splitlines()[1].split()[0]
        first=list(csv.DictReader(original.decode().splitlines()))
        for r,old in zip(data,first,strict=True):
            for key in ("mask","t","n","d8","d9","d10"):
                self.assertEqual(r[key],int(old[key]))
            for op in ("mul","add","inv"):
                self.assertEqual(r["full_"+op],int(old["plain_"+op]))
            self.assertEqual(r["d8"],45)
            self.assertLessEqual(r["d9"],55)
            self.assertLessEqual(r["d10"],66)
            self.assertLess(r["cached_mul"],r["plain_mul"])
            for op in ("add","inv"):
                self.assertEqual(r["cached_"+op],r["plain_"+op])
            for op in ("mul","add","inv"):
                self.assertLessEqual(r["setup_"+op],r["cached_"+op])
        with lzma.open("setup.csv.xz","rt") as f:
            setup=list(csv.DictReader(f))
        for r,s in zip(data,setup,strict=True):
            for key in ("mask","t"):
                self.assertEqual(r[key],int(s[key]))
            for name in ("plain","lazy"):
                for op in ("mul","add","inv"):
                    self.assertLessEqual(int(s[name+"_setup_"+op]),r[name+"_"+op])
            for op in ("add","inv"):
                self.assertEqual(r["setup_"+op],int(s["plain_setup_"+op]))
        self.assertEqual(sum(r["baseline_mul"] for r in data),2952789920)
        self.assertEqual(sum(r["parent_mul"] for r in data),6191876910)
        self.assertLess(sum(r["cached_mul"] for r in data),2952789920)
        self.assertEqual(sum(r["plain_mul"] for r in data),2818496280)
        self.assertEqual(sum(r["cached_mul"] for r in data),192699936)
        self.assertEqual(sum(r["plain_mul"]>r["baseline_mul"] for r in data),534)
        self.assertTrue(all(r["cached_mul"]<r["baseline_mul"] for r in data))


if __name__=="__main__":
    if len(sys.argv)==3:
        verify(*sys.argv[1:])
        report(records())
    else:
        unittest.main()
