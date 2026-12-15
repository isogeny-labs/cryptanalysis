"""Retain only the basis and common rows needed through degree four."""
from pathlib import Path
import json
import sys

dest = Path(sys.argv[1])
full = json.loads((dest/'common.json').read_text())
basis = [w for w in full['basis'] if len(w)<=4]
rules = [[h,a] for h,a in full['rules'] if len(h)<=4]
assert len(basis)==280 and len(rules)==22
assert all(len(a)<=len(basis) for h,a in rules)
(dest/'common4.json').write_text(json.dumps(dict(basis=basis,rules=rules),separators=(',',':'))+'\n')
