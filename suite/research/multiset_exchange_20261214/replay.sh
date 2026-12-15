#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
(cd ../../.. && sha256sum -c suite/research/multiset_exchange_20261214/parent.sha256)
tmp=$(mktemp -d)
trap 'find "$tmp" -depth -delete' EXIT
build=(exp build --)
compute=(exp compute --)
if [[ ${GITHUB_ACTIONS:-} == true ]];then build=();compute=();fi
d=$(realpath -m "${1:-$tmp/export}")
mkdir "$d"
../multiset_balance_20261214/replay.sh "$d/parent"
maps="$d/parent/parent"
"${compute[@]}" python3 -B ../multiset_balance_20261214/synthesize.py "$maps" assignments.txt 17
cp "$maps/scaled.json" "$d/before.json"
"${compute[@]}" python3 -B sparse.py "$maps" assignments.txt 17 1200 seeds.txt
cp "$maps/scaled.json" "$d/"
cmp scaled.json "$d/scaled.json"
"${build[@]}" g++ -std=c++17 -O3 ../multiset_scaled_20261214/degree9.cpp -o "$tmp/degree9"
"${compute[@]}" python3 -B test_exchange.py "$d" "$tmp/degree9"
