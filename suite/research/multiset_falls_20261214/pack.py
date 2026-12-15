import json
from pathlib import Path
import sys

d = Path(sys.argv[1])
rules = json.loads((d/'ambient.json').read_text())['rules']
q = json.loads((d/'constraints.json').read_text())
assert len(rules)==1365 and len(q)==13
assert all(len(row)==455 for row in rules+q)
(d/'input.bin').write_bytes(b''.join(map(bytes,rules+q)))
