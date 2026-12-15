#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
(cd ../../.. && sha256sum -c suite/research/multiset_affine_grid_20261214/parent.sha256)
tmp=$(mktemp -d)
trap 'find "$tmp" -depth -delete' EXIT
build=(exp build --)
compute=(exp compute --)
if [[ ${GITHUB_ACTIONS:-} == true ]];then build=(); compute=(); fi
d="$tmp/export"
mkdir "$d"
"${compute[@]}" python3 -B grid.py "$d"
"${build[@]}" g++ -std=c++17 -O3 -Wall -Wextra search.cpp -o "$tmp/search"
"${compute[@]}" "$tmp/search" "$d"
"${build[@]}" rustc --edition 2021 -O -C overflow-checks=yes append.rs -o "$tmp/append"
"${compute[@]}" "$tmp/append" "$d"
(cd "$d";sha256sum -c -) < outputs.sha256
"${build[@]}" g++ -std=c++17 -O3 -Wall -Wextra verify.cpp -o "$d/verify"
"${compute[@]}" python3 -B test_affine_grid.py "$d"
if [[ -f summary.csv ]];then diff -u summary.csv "$d/summary.csv"; fi
if [[ -n ${1:-} ]];then
    mkdir "$1"
    cp "$d"/{frame.txt,search.csv,rules.bin,definitions.bin,map.bin,constraints.json,costs.csv,summary.csv} "$1/"
fi
