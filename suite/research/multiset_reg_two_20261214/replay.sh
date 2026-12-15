#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
(cd ../../.. && sha256sum -c suite/research/multiset_reg_two_20261214/parent.sha256)
tmp=$(mktemp -d)
trap 'find "$tmp" -depth -delete' EXIT
build=(exp build --)
compute=(exp compute --)
if [[ ${GITHUB_ACTIONS:-} == true ]];then build=();compute=();fi
d=${1:-"$tmp/export"}
mkdir "$d"
prev=../multiset_seven_cuts_20261214
parent=../multiset_grid_generators_20261214
"${compute[@]}" python3 -B "$prev/setup.py" "$d" > "$tmp/columns"
"${build[@]}" g++ -std=c++17 -O3 "$parent/reduce.cpp" -o "$tmp/table"
"${compute[@]}" "$tmp/table" "$d" < "$tmp/columns" > "$tmp/profile"
grep '  draw7\.' "$parent/tables.sha256" | (cd "$d"; sha256sum -c -)
"${build[@]}" rustc --edition 2021 -O -C overflow-checks=yes "$prev/symbolic.rs" -o "$tmp/symbolic"
"${compute[@]}" "$tmp/symbolic" "$d"
sed '/^int main(/,$d' "$prev/impose.cpp" > "$tmp/ambient.hpp"
"${build[@]}" g++ -std=c++17 -O3 -Wall -Wextra -I"$tmp" ../multiset_cubic_width_20261214/prepare.cpp -o "$tmp/prepare"
"${compute[@]}" "$tmp/prepare" "$d"
grep -E '  (map|quartics)\.bin$' "$prev/outputs.sha256" | (cd "$d"; sha256sum -c -)
grep -E '  (pool|quotients)\.bin$' ../multiset_cubic_width_20261214/outputs.sha256 | (cd "$d";sha256sum -c -)
"${compute[@]}" python3 -B tables.py "$d"
(cd "$d";sha256sum -c -) < tables.sha256
"${compute[@]}" python3 -B test_reg_two.py "$d"
for file in flag.json audit.csv profile.csv;do diff -q "$file" "$d/$file";done
