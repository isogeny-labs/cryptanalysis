# Resume T-852
## Goal
Improve 37–39 after #2901.
## Lead / hypothesis
Test full selections for both four-support families and the exchange at five.
## Spec
suite/research/multiset_full_interval_20261214/protocol.txt on research/multiset-full-interval-20261214, draft #2920.
## State
Parent cache at ~/work/.T797/fresh/parent from #2889. Results in /home/adamburan/work/.T852.
## Next steps
From suite/research/multiset_full_interval_20261214 follow protocol.txt. Run command below then inspect outputs.
## Runs in flight
Host wrx90, shell 1465594, /home/adamburan/work/.T852. x="$w/export82";repo="$PWD";cd "$x/best";mkdir "$x/check";cp "$x/raw/scaled.json" "$x/check/before.json";cp "$x/replay/maps/scaled.json" "$x/check/";cat >test_thirty_eight.py <<'PY'
"""Check heights, singleton decoding and exact degrees by direct evaluation."""
from collections import Counter
import json
from pathlib import Path
import sys
from unittest import TestCase

parent = Path("../multiset_completion_20261214")
sys.path.insert(0, str(parent.resolve()))
from test_completion import assignments, audit, check, records, weight


def test_thirty_eight(dest, exe):
    before = json.loads((dest / "before.json").read_text())
    after = json.loads((dest / "scaled.json").read_text())
    assert after["fibers"] == before["fibers"]
    assert sum(map(weight, before["forms"])) == 11834
    assert all(weight(b) <= weight(a) for a, b in zip(before["forms"], after["forms"], strict=True))
    rows = [list(map(int, line.split())) for line in Path("assignments.txt").read_text().splitlines()]
    assert check(Path("assignments.txt"), 19) == []
    assert rows == assignments(after)
    scopes = [sum(1 << t for t, i in enumerate(r) if i >= 0) for r in rows[1:]]
    assert len(set(scopes)) == 17
    assert Counter((s & 7475).bit_count() for s in scopes[:19]) == {7: 18, 8: 1}
    assert Counter(scopes[19:]) == {8191: 11, 8119: 10, 7675: 13, 7991: 1,
                                    8127: 1, 8183: 1, 8187: 1}
    raw = dest / "raw"
    raw.mkdir()
    (raw / "scaled.json").write_bytes((dest / "before.json").read_bytes())
    audit(raw, exe)
    audit(dest, exe)
    assert (raw / "audit.csv").read_bytes() == (dest / "audit.csv").read_bytes()
    for filename in ("degrees.csv", "audit.csv", "scaled.json"):
        assert Path(filename).read_bytes() == (dest / filename).read_bytes()
    degrees = records(dest / "degrees.csv")
    assert [int(r["degree"]) for r in degrees] == [9]*19 + [10]*38
    assert sum(int(r["terms"]) for r in degrees[:19]) == 2447
    assert sum(int(r["terms"]) for r in degrees[19:]) == 7045
    fibers = records(dest / "audit.csv")
    assert sum(int(r["terms"]) for r in fibers) == 15005
    assert sum(int(r["decoder"]) for r in fibers) == 1658
    assert all(len(f["picks"]) == int(r["n"])-1
               for f, r in zip(after["fibers"], fibers, strict=True))
    # A deleted membership and an unsupported degree reduction must fail.
    rows[1][0] = -1
    damaged = dest / "deleted.txt"
    damaged.write_text("".join(" ".join(map(str, r))+"\n" for r in rows))
    with TestCase().assertRaises(AssertionError):
        check(damaged, 19)
    assert any(j == 20 and d == 9 for j, d, *_ in check(Path("assignments.txt"), 20))
    print("19 degree nine, 38 degree ten, 15005 equation terms, 26155 total")


if __name__ == "__main__":
    if not __debug__:
        raise RuntimeError("checks require assertions")
    test_thirty_eight(*map(Path, sys.argv[1:]))
PY
exp compute -- python3 -B - "$x/check" "$x/degree9" <<PY
from pathlib import Path
source=Path("test_thirty_eight.py").read_text().replace("../multiset_completion_20261214","$repo/../multiset_completion_20261214")
import os
os.chdir("$repo")
exec(source.replace('Path("assignments.txt")','Path("$x/best/assignments.txt")').replace("Path(filename)",'Path("$x/best",filename)'))
PY
## Stop and success conditions
Require integer replay over all scopes before publishing exclusions.
