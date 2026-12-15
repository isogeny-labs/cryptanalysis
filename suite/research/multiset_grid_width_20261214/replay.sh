#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
(cd ../../.. && sha256sum -c suite/research/multiset_grid_width_20261214/parent.sha256)
tmp=$(mktemp -d)
trap 'find "$tmp" -depth -delete' EXIT
build=(exp build --)
compute=(exp compute --)
if [[ ${GITHUB_ACTIONS:-} == true ]];then build=();compute=();fi
d=${1:-"$tmp/export"}
mkdir "$d"
"${compute[@]}" python3 -B columns.py > "$tmp/input"
"${build[@]}" g++ -std=c++17 -O3 -Wall -Wextra table.cpp -o "$tmp/table"
"${compute[@]}" "$tmp/table" "$d" < "$tmp/input" | tee "$d/profile.csv"
(cd "$d";sha256sum *.bin > tables.sha256)
for file in profile.csv search.csv tables.sha256;do diff -u "$file" "$d/$file";done
"${compute[@]}" python3 -B test_grid_width.py "$d"
