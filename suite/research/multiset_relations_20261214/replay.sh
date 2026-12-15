#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
(cd ../../.. && sha256sum -c suite/research/multiset_relations_20261214/parent.sha256)
tmp=$(mktemp -d)
trap 'find "$tmp" -depth -delete' EXIT
build=(exp build --)
compute=(exp compute --)
if [[ ${GITHUB_ACTIONS:-} == true ]];then build=(); compute=(); fi
parent=../multiset_actions_20261214
"${build[@]}" rustc --edition 2021 -O -C overflow-checks=yes "$parent/export.rs" -o "$tmp/export"
"${compute[@]}" "$tmp/export" >"$tmp/actions.jsonl"
(cd "$tmp";sha256sum actions.jsonl) | diff -u <(head -1 "$parent/outputs.sha256") -
"${build[@]}" rustc --edition 2021 -O -C overflow-checks=yes short.rs -o "$tmp/short"
"${build[@]}" rustc --edition 2021 -O -C overflow-checks=yes polish.rs -o "$tmp/polish"
"${compute[@]}" python3 -B basis.py "$tmp"
(cd "$tmp";sha256sum rows.json ordered.json) | diff -u outputs.sha256 -
diff -u costs.csv "$tmp/costs.csv"
"${build[@]}" rustc --edition 2021 -O -C overflow-checks=yes verify.rs -o "$tmp/verify"
"${compute[@]}" python3 -B test_relations.py "$tmp"
if [[ -n ${1:-} ]];then
    mkdir "$1"
    cp "$tmp"/{rows.json,ordered.json,costs.csv} "$1/"
fi
