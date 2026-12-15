#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
parent=../multiset_actions_20261214
(cd ../../.. && sha256sum -c suite/research/multiset_degree_20261214/parent.sha256)
tmp=$(mktemp -d)
trap 'find "$tmp" -depth -delete' EXIT
build=(exp build --)
compute=(exp compute --)
if [[ ${GITHUB_ACTIONS:-} == true ]];then build=(); compute=(); fi
"${build[@]}" rustc --edition 2021 -O -C overflow-checks=yes "$parent/export.rs" -o "$tmp/export"
"${compute[@]}" "$tmp/export" >"$tmp/actions.jsonl"
"${compute[@]}" python3 -B "$parent/actions.py" <"$tmp/actions.jsonl" >"$tmp/tables.jsonl"
(cd "$tmp";sha256sum actions.jsonl tables.jsonl) | diff -u "$parent/outputs.sha256" -
"${compute[@]}" python3 -B search.py "$tmp/actions.jsonl" "$tmp"
(cd "$tmp";sha256sum formulas.json tables.json work.json) | tee "$tmp/digest"
diff -u outputs.sha256 "$tmp/digest"
diff -u formulas.json "$tmp/formulas.json"
"${compute[@]}" python3 -B fixed.py "$tmp/actions.jsonl" "$tmp"
cmp "$tmp/tables.json" "$tmp/fixed.json"
"${compute[@]}" python3 -B test_degree.py "$tmp"
diff -u costs.csv "$tmp/costs.csv"
diff -u work.csv "$tmp/work.csv"
if [[ -n ${1:-} ]];then
    mkdir "$1"
    cp "$tmp"/*.json "$tmp"/*.csv "$1/"
fi
