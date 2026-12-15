#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
(cd ../../.. && sha256sum -c suite/research/multiset_dictionary_20261214/parent.sha256)
tmp=$(mktemp -d)
trap 'find "$tmp" -depth -delete' EXIT
build=(exp build --)
compute=(exp compute --)
if [[ ${GITHUB_ACTIONS:-} == true ]];then build=();compute=();fi
d=$(realpath -m "${1:-$tmp/export}")

mkdir "$d"
../multiset_sparse_two_20261214/replay.sh "$d/parent"
"${compute[@]}" python3 -B dictionary.py "$d/parent"
cp "$d/parent/dictionary.json" "$d/"
"${compute[@]}" python3 -B test_dictionary.py "$d"
for file in dictionary.json audit.csv degrees.csv;do diff -q "$file" "$d/$file";done
