#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
sha256sum -c SHA256SUMS
root=$PWD
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
cd "$tmp"
python3 -B "$root/counts.py"
for f in proof.csv ratios.csv polynomial.csv; do
    cmp "$f" "$root/$f"
done
python3 -B - <<'PY'
from fractions import Fraction as F
V = F(2*49, 5*5040)*F(101, 100)**12
assert V == F(14*4, 45*320)*F(101, 100)**12
assert F(154, 1000) < F(15, 100)+V
assert F(24, 10)*(F(15, 100)+V)/F(63, 100)**2 < F(94, 100)
PY
cp "$root"/finite/{pairs,replay}.txt .
cmp pairs.txt replay.txt
node "$root/finite/certify.mjs" >result.txt
node "$root/finite/audit.mjs" >audit.txt
for f in rates.csv result.txt audit.txt; do
    cmp "$f" "$root/finite/$f"
done
echo 'Matched all coefficient tables and the finite rank certificate.'
