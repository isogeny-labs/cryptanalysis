#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
(cd ../../.. && sha256sum -c suite/research/multiset_nested_20261214/parent.sha256)
tmp=$(mktemp -d)
trap 'find "$tmp" -depth -delete' EXIT
build=(exp build --)
compute=(exp compute --)
if [[ ${GITHUB_ACTIONS:-} == true ]];then build=(); compute=(); fi
parent=../multiset_actions_20261214
"${build[@]}" rustc --edition 2021 -O -C overflow-checks=yes "$parent/export.rs" -o "$tmp/export"
"${compute[@]}" "$tmp/export" >"$tmp/actions.jsonl"
(cd "$tmp";sha256sum actions.jsonl) | diff -u <(head -1 "$parent/outputs.sha256") -
"${compute[@]}" python3 -B ../multiset_sparse_20261214/scan.py "$tmp"
(cd "$tmp";sha256sum scan.csv) | diff -u ../multiset_sparse_20261214/scan.sha256 -
"${compute[@]}" python3 -B nested.py "$tmp"
"${compute[@]}" python3 -B build.py "$tmp"
"${build[@]}" rustc --edition 2021 -O -C overflow-checks=yes ../multiset_sparse_20261214/verify.rs -o "$tmp/verify"
"${compute[@]}" "$tmp/verify" "$tmp/scan.csv"
(cd "$tmp";sha256sum winners.json trace.json tables.json sizes.csv) | diff -u outputs.sha256 -
for file in costs.csv sizes.csv winners.json;do diff -u "$file" "$tmp/$file";done
"${compute[@]}" python3 -B apply.py "$tmp/actions.jsonl" "$tmp"
cmp "$tmp/fixed.json" "$tmp/tables.json"
"${compute[@]}" python3 -B test_nested.py "$tmp"
if [[ -n ${1:-} ]];then
    mkdir "$1"
    cp "$tmp"/{winners.json,trace.json,tables.json,scan.csv,costs.csv,sizes.csv} "$1/"
fi
