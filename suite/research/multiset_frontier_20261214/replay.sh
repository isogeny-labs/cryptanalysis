#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
(cd ../../.. && sha256sum -c suite/research/multiset_frontier_20261214/parent.sha256)
tmp=$(mktemp -d)
trap 'find "$tmp" -depth -delete' EXIT
build=(exp build --)
compute=(exp compute --)
if [[ ${GITHUB_ACTIONS:-} == true ]];then build=(); compute=(); fi
parent=../multiset_actions_20261214
"${build[@]}" rustc --edition 2021 -O -C overflow-checks=yes "$parent/export.rs" -o "$tmp/export"
"${compute[@]}" "$tmp/export" >"$tmp/actions.jsonl"
(cd "$tmp";sha256sum actions.jsonl) | diff -u <(head -1 "$parent/outputs.sha256") -
"${compute[@]}" python3 -B complete.py "$tmp"
diff -u plans.json "$tmp/plans.json"
"${compute[@]}" python3 -B construct.py "$tmp/actions.jsonl" "$tmp"
"${build[@]}" rustc --edition 2021 -O -C overflow-checks=yes verify.rs -o "$tmp/verify"
"${compute[@]}" "$tmp/verify" "$tmp/classes.csv"
(cd "$tmp";sha256sum classes.csv groups.json plans.json tables.json) | diff -u outputs.sha256 -
"${compute[@]}" python3 -B test_frontier.py "$tmp/actions.jsonl" "$tmp"
diff -u costs.csv "$tmp/costs.csv"
if [[ -n ${1:-} ]];then
    mkdir "$1"
    cp "$tmp"/{classes.csv,groups.json,plans.json,tables.json,costs.csv} "$1/"
fi
