#!/usr/bin/env bash
# Optional search. Supply a Python with OR-Tools via SOLVER_PYTHON.
set -euo pipefail
cd "$(dirname "$0")"
parent=$(realpath "$1")
root=$(realpath -m "$2")
k=$3; j=$4; seed=$5
name=$k-$j-$seed
solver=${SOLVER_PYTHON:-python3}
mkdir "$root"
for tool in complete enumerate extensions cross;do
    exp build -- g++ -O3 -std=c++17 "$tool.cpp" -o "$root/$tool"
done
exp compute -- python3 -B scan.py "$parent" "$root/enumerate" "$root"
exp compute -- python3 -B prepare.py "$parent" ../multiset_scaled_20261214/colors.txt >"$root/input"
cut -d' ' -f48- "$root/input" >"$root/nine"
cut -d' ' -f1-47 "$root/input" >"$root/ten"
exp compute -- "$root/extensions" "$root" <"$root/nine" >"$root/low.txt"
for bit in 4 512;do
    exp compute -- "$root/cross" "$bit" 128 <"$root/ten" >"$root/high$bit-128"
done
exp compute -- "$solver" -B prices.py "$root" >"$root/solution"
exp compute -- "$solver" -B joint.py "$root" "$k" "$j" "$seed"
exp compute -- python3 -B pin.py "$root" "$seed" "$((k+j))" "$root/joint$name" >"$root/start"
exp compute -- "$root/complete" "$seed" 4000000 "$root/candidate" "$((k+j-1))" "$k" <"$root/start" >"$root/result"
tail -1 "$root/result"
grep -qx 'best 0' "$root/result"
