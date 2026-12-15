#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
(cd ../../.. && sha256sum -c suite/research/multiset_balance_20261214/parent.sha256)
tmp=$(mktemp -d)
trap 'find "$tmp" -depth -delete' EXIT
build=(exp build --)
compute=(exp compute --)
if [[ ${GITHUB_ACTIONS:-} == true ]];then build=();compute=();fi
d=$(realpath -m "${1:-$tmp/export}")

mkdir "$d"
../multiset_sparse_two_20261214/replay.sh "$d/parent"
"${compute[@]}" python3 -B synthesize.py "$d/parent" assignments.txt 16
cp "$d/parent/scaled.json" "$d/"
diff -q scaled.json "$d/scaled.json"
for file in ../multiset_packing_20261214/{enumerate,extensions,cross} ../multiset_scaled_20261214/degree9;do
    "${build[@]}" g++ -std=c++17 -O3 -Wall -Wextra "$file.cpp" -o "$tmp/${file##*/}"
done
"${compute[@]}" python3 -B test_balance.py "$tmp"
