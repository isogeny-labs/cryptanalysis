#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
(cd ../../.. && sha256sum -c suite/research/multiset_seven_four_20261214/parent.sha256)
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
"${build[@]}" g++ -std=c++17 -O3 -Wall -Wextra -I"$tmp" four.cpp -o "$tmp/impose"
"${compute[@]}" "$tmp/impose" "$d" | tee "$d/results.csv"
grep -E '  (map|quartics|flag|normal)\.bin$' "$prev/outputs.sha256" | (cd "$d"; sha256sum -c -)

"${compute[@]}" python3 -B "$prev/package_rows.py" "$d"
grep '  common.json' "$prev/outputs.sha256" | (cd "$d";sha256sum -c -)
"${compute[@]}" python3 -B ../multiset_seven_five_20261214/alternatives.py "$d"
"${compute[@]}" python3 -B trim.py "$d"
"${build[@]}" g++ -std=c++17 -O3 "$parent/verify.cpp" -o "$d/graph"
"${compute[@]}" python3 -B test_seven_four.py "$d"
(cd "$d";sha256sum cuts.bin mixed.bin equations.json alternatives.json common4.json > outputs.sha256)
for file in outputs.sha256 results.csv audit.csv search.csv mixed.csv common4.json equations.json alternatives.json;do diff -u "$file" "$d/$file";done
