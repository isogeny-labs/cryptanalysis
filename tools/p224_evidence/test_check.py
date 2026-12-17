"""Tamper only with temporary copies."""
from pathlib import Path
import tempfile
import unittest

import check


class Evidence(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.manifest = (check.HERE / "inventory.tsv").read_bytes()
        if check.digest(cls.manifest) != check.PIN:
            raise ValueError("wrong manifest")
        check.compare(cls.manifest, check.build())

    def test_revision_swap(self):
        old, new = (check.REVISIONS[i].encode() for i in (2929, 2932))
        with self.assertRaises(ValueError):
            check.compare(self.manifest, self.manifest.replace(new, old))

    def test_incomplete_manifest(self):
        with self.assertRaises(ValueError):
            check.compare(self.manifest, self.manifest.rsplit(b"\n", 2)[0])

    def test_snapshot(self):
        with tempfile.TemporaryDirectory() as temp:
            root = Path(temp).resolve()
            for row in self.manifest.decode().splitlines()[5:]:
                prs, mode, oid, _, path = row.split("\t")
                if "2932" in prs.split(","):
                    target = root / path
                    target.parent.mkdir(parents=True, exist_ok=True)
                    target.write_bytes(check.git("cat-file", "blob", oid))
                    target.chmod(int(mode, 8))
            check.check_files(root, self.manifest, 2932)
            report = root / "research/p224_gradient/REPORT.md"
            transcript = root / "research/p224_gradient/expected.txt"
            original = report.read_bytes()
            stale = check.git("show", check.REVISIONS[2929] + ":research/p224_gradient/REPORT.md")
            for label, data in [("missing", None), ("changed", original + b"!"),
                                ("swapped", transcript.read_bytes()), ("stale", stale)]:
                with self.subTest(label=label):
                    if data is None:
                        report.unlink()
                    else:
                        report.write_bytes(data)
                    with self.assertRaisesRegex(ValueError, "REPORT.md"):
                        check.check_files(root, self.manifest, 2932)


if __name__ == "__main__":
    unittest.main()
