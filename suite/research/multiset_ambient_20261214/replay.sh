#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
(cd ../../.. && sha256sum -c suite/research/multiset_ambient_20261214/parent.sha256)
tmp=$(mktemp -d)
trap 'find "$tmp" -depth -delete' EXIT
build=(exp build --)
compute=(exp compute --)
if [[ ${GITHUB_ACTIONS:-} == true ]];then build=(); compute=(); fi
for name in ambient append; do
    "${build[@]}" rustc --edition 2021 -O -C overflow-checks=yes "$name.rs" -o "$tmp/$name"
    "${compute[@]}" "$tmp/$name" "$tmp"
done
(cd "$tmp"; sha256sum ambient.json map.bin constraints.json) | diff -u outputs.sha256 -
"${build[@]}" g++ -std=c++17 -O3 -Wall -Wextra verify.cpp -o "$tmp/verify"
"${compute[@]}" python3 -B test_ambient.py "$tmp"
diff -u costs.csv "$tmp/costs.csv"
if [[ -n ${1:-} ]];then
    mkdir "$1"
    cp "$tmp"/{ambient.json,map.bin,constraints.json,costs.csv} "$1/"
fi
