#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
(cd ../../.. && sha256sum -c suite/research/multiset_grid_generators_20261214/parent.sha256)
tmp=$(mktemp -d)
trap 'find "$tmp" -depth -delete' EXIT
build=(exp build --)
compute=(exp compute --)
if [[ ${GITHUB_ACTIONS:-} == true ]];then build=();compute=();fi
d=${1:-"$tmp/export"}
mkdir "$d"
"${compute[@]}" python3 -B columns.py >"$tmp/columns"
"${build[@]}" g++ -std=c++17 -O3 -Wall -Wextra reduce.cpp -o "$tmp/reduce"
"${compute[@]}" "$tmp/reduce" "$d" <"$tmp/columns" | tee "$d/profile.csv"
(cd "$d";sha256sum *.bin *.sel > tables.sha256)
"${build[@]}" g++ -std=c++17 -O3 -Wall -Wextra verify.cpp -o "$d/verify"
"${compute[@]}" python3 -B test_grid_generators.py "$d"
for file in tables.sha256 profile.csv summary.csv selection.csv;do diff -u "$file" "$d/$file";done
