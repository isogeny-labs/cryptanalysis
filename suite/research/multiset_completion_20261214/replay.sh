#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
(cd ../../.. && sha256sum -c suite/research/multiset_completion_20261214/parent.sha256)
tmp=$(mktemp -d)
trap 'find "$tmp" -depth -delete' EXIT
build=(exp build --)
compute=(exp compute --)
if [[ ${GITHUB_ACTIONS:-} == true ]]; then build=(); compute=(); fi
d=$(realpath -m "${1:-$tmp/export}")
mkdir "$d"
maps="$d/maps"
../multiset_sparse_two_20261214/replay.sh "$maps"
"${build[@]}" g++ -std=c++17 -O3 ../multiset_scaled_20261214/degree9.cpp -o "$tmp/degree9"
"${compute[@]}" python3 -B diagnose.py
for name in . alternate; do
    out="$d/$name"
    mkdir -p "$out"
    "${compute[@]}" python3 -B ../multiset_balance_20261214/synthesize.py "$maps" "$name/assignments.txt" 18
    cp "$maps/scaled.json" "$out/before.json"
    "${compute[@]}" python3 -B ../multiset_exchange_20261214/sparse.py "$maps" "$name/assignments.txt" 18 2000 "$name/seeds.txt"
    cp "$maps/scaled.json" "$out/"
    cmp "$name/scaled.json" "$out/scaled.json"
done
"${compute[@]}" python3 -B test_completion.py "$d" "$tmp/degree9"
