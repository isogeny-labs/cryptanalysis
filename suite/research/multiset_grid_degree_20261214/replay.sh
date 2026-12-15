#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
(cd ../../.. && sha256sum -c suite/research/multiset_grid_degree_20261214/parent.sha256)
tmp=$(mktemp -d)
trap 'find "$tmp" -depth -delete' EXIT
build=(exp build --)
compute=(exp compute --)
if [[ ${GITHUB_ACTIONS:-} == true ]];then build=();compute=();fi
d=${1:-"$tmp/export"}
mkdir "$d"
"${compute[@]}" python3 -B construct.py "$d"
"${build[@]}" g++ -std=c++17 -O3 -Wall -Wextra verify.cpp -o "$d/verify"
"${compute[@]}" python3 -B test_grid_degree.py "$d"
for file in frontier.csv ranks.csv witnesses.json;do diff -u "$file" "$d/$file";done
