"""Encode the common normal forms for the coefficient-only multiplier pass."""
from pathlib import Path
import json
import sys

d = Path(sys.argv[1])
ambient = json.loads((d/'ambient.json').read_text())
targets = json.loads((d/'constraints.json').read_text())
assert len(ambient['rules'])==4505 and len(targets)==13
with (d/'input.bin').open('wb') as f:
    for i in ambient['omitted']:
        f.write(i.to_bytes(2,'little'))
    for v in ambient['rules']+targets:
        assert len(v)==455 and max(v)<13
        f.write(bytes(v))
