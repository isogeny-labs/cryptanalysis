#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
(cd ../../.. && sha256sum -c suite/research/multiset_rewrites_20261214/parent.sha256)
tmp=$(mktemp -d)
trap 'find "$tmp" -depth -delete' EXIT
build=(exp build --)
compute=(exp compute --)
if [[ ${GITHUB_ACTIONS:-} == true ]];then build=(); compute=(); fi
parent=../multiset_actions_20261214
"${build[@]}" rustc --edition 2021 -O -C overflow-checks=yes "$parent/export.rs" -o "$tmp/export"
"${compute[@]}" "$tmp/export" >"$tmp/actions.jsonl"
(cd "$tmp";sha256sum actions.jsonl) | diff -u <(head -1 "$parent/outputs.sha256") -
"${compute[@]}" python3 -B solve.py "$tmp"
(cd "$tmp";sha256sum rules.json) | diff -u outputs.sha256 -
diff -u costs.csv "$tmp/costs.csv"
"${build[@]}" rustc --edition 2021 -O -C overflow-checks=yes audit.rs -o "$tmp/audit"
"${compute[@]}" python3 -B test_rewrites.py "$tmp"
if [[ -n ${1:-} ]];then
    mkdir "$1"
    cp "$tmp"/{rules.json,costs.csv} "$1/"
fi
