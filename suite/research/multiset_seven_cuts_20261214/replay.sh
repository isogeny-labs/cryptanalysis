#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
(cd ../../.. && sha256sum -c suite/research/multiset_seven_cuts_20261214/parent.sha256)
tmp=$(mktemp -d)
trap 'find "$tmp" -depth -delete' EXIT
build=(exp build --)
compute=(exp compute --)
if [[ ${GITHUB_ACTIONS:-} == true ]];then build=();compute=();fi
d=${1:-"$tmp/export"}
mkdir "$d"
parent=../multiset_grid_generators_20261214
"${compute[@]}" python3 -B setup.py "$d" > "$tmp/columns"
"${build[@]}" g++ -std=c++17 -O3 "$parent/reduce.cpp" -o "$tmp/table"
"${compute[@]}" "$tmp/table" "$d" < "$tmp/columns" > "$tmp/profile"
grep '  draw7\.' "$parent/tables.sha256" | (cd "$d"; sha256sum -c -)
"${build[@]}" rustc --edition 2021 -O -C overflow-checks=yes symbolic.rs -o "$tmp/symbolic"
"${compute[@]}" "$tmp/symbolic" "$d"
"${build[@]}" g++ -std=c++17 -O3 -Wall -Wextra impose.cpp -o "$tmp/impose"
"${compute[@]}" "$tmp/impose" "$d" | tee "$d/results.csv"
"${compute[@]}" python3 -B package_rows.py "$d"
(cd "$d";sha256sum common.json equations.json map.bin quartics.bin normal.bin costs.csv flag.bin cuts.bin results.csv search.csv > outputs.sha256)
"${build[@]}" g++ -std=c++17 -O3 "$parent/verify.cpp" -o "$d/graph"
"${compute[@]}" python3 -B test_seven_cuts.py "$d"
for file in outputs.sha256 results.csv audit.csv search.csv costs.csv equations.json;do diff -u "$file" "$d/$file";done
