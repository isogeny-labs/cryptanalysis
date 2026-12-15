#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
(cd ../../.. && sha256sum -c suite/research/multiset_sparse_20261214/parent.sha256)
tmp=$(mktemp -d)
trap 'find "$tmp" -depth -delete' EXIT
build=(exp build --)
compute=(exp compute --)
if [[ ${GITHUB_ACTIONS:-} == true ]];then build=(); compute=(); fi
parent=../multiset_actions_20261214
"${build[@]}" rustc --edition 2021 -O -C overflow-checks=yes "$parent/export.rs" -o "$tmp/export"
"${compute[@]}" "$tmp/export" >"$tmp/actions.jsonl"
(cd "$tmp";sha256sum actions.jsonl) | diff -u <(head -1 "$parent/outputs.sha256") -
"${compute[@]}" python3 -B scan.py "$tmp"
(cd "$tmp";sha256sum scan.csv) | diff -u scan.sha256 -
"${compute[@]}" python3 -B build.py "$tmp"
"${build[@]}" rustc --edition 2021 -O -C overflow-checks=yes verify.rs -o "$tmp/verify"
"${compute[@]}" "$tmp/verify" "$tmp/scan.csv"
"${compute[@]}" python3 -B test_sparse.py "$tmp"
(cd "$tmp";sha256sum tables.json fronts.csv) | diff -u outputs.sha256 -
diff -u costs.csv "$tmp/costs.csv"
"${compute[@]}" python3 -B direct.py "$tmp/actions.jsonl" "$tmp/direct.json"
cmp "$tmp/tables.json" "$tmp/direct.json"
if [[ -n ${1:-} ]];then mkdir "$1";cp "$tmp"/*.csv "$tmp"/tables.json "$1/";fi
