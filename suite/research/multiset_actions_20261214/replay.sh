#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
(cd ../../.. && sha256sum -c suite/research/multiset_actions_20261214/parent.sha256)
tmp=$(mktemp -d)
trap 'find "$tmp" -depth -delete' EXIT
build=(exp build --)
compute=(exp compute --)
if [[ ${GITHUB_ACTIONS:-} == true ]];then build=(); compute=(); fi
"${build[@]}" rustc --edition 2021 -O -C overflow-checks=yes export.rs -o "$tmp/export"
"${compute[@]}" "$tmp/export" >"$tmp/actions.jsonl"
"${compute[@]}" python3 -B actions.py <"$tmp/actions.jsonl" >"$tmp/tables.jsonl"
(cd "$tmp";sha256sum actions.jsonl tables.jsonl) | tee "$tmp/digest"
"${compute[@]}" python3 -B test_actions.py "$tmp"
cat "$tmp/setup.csv" "$tmp/costs.csv"
if [[ -n ${1:-} ]];then
    mkdir "$1"
    cp "$tmp"/*.jsonl "$tmp"/*.csv "$1/"
fi
diff -u outputs.sha256 "$tmp/digest"
diff -u setup.csv "$tmp/setup.csv"
diff -u costs.csv "$tmp/costs.csv"
