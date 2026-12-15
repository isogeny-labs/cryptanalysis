#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
(cd ../../.. && sha256sum -c suite/research/multiset_seven_20261214/parent.sha256)
tmp=$(mktemp -d)
trap 'find "$tmp" -depth -delete' EXIT
build=(exp build --)
compute=(exp compute --)
if [[ ${GITHUB_ACTIONS:-} == true ]];then build=(); compute=(); fi
parent=../multiset_actions_20261214
"${build[@]}" rustc --edition 2021 -O -C overflow-checks=yes "$parent/export.rs" -o "$tmp/export"
"${compute[@]}" "$tmp/export" >"$tmp/actions.jsonl"
(cd "$tmp";sha256sum actions.jsonl) | diff -u <(head -1 "$parent/outputs.sha256") -
"${compute[@]}" python3 -B seven.py "$tmp"
diff -u extensions.csv "$tmp/extensions.csv"
"${compute[@]}" python3 -B mixed.py "$tmp"
diff -u plans.json "$tmp/plans.json"
"${build[@]}" rustc --edition 2021 -O -C overflow-checks=yes recount.rs -o "$tmp/recount"
"${compute[@]}" "$tmp/recount" "$tmp/extensions.csv" >"$tmp/counts.csv"
diff -u counts.csv "$tmp/counts.csv"
"${compute[@]}" python3 -B low.py "$tmp"
diff -u selected.json "$tmp/selected.json"
"${compute[@]}" python3 -B tables.py "$tmp/actions.jsonl" "$tmp"
(cd "$tmp";sha256sum tables.json costs.csv) | diff -u outputs.sha256 -
diff -u costs.csv "$tmp/costs.csv"
"${compute[@]}" python3 -B test_seven.py "$tmp"
if [[ -n ${1:-} ]];then
    mkdir "$1"
    cp "$tmp"/{tables.json,costs.csv,extensions.csv,counts.csv,selected.json} "$1/"
fi
