#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
(cd ../../.. && sha256sum -c suite/research/multiset_localized_20261214/parent.sha256)
tmp=$(mktemp -d)
trap 'find "$tmp" -depth -delete' EXIT
build=(exp build --)
compute=(exp compute --)
if [[ ${GITHUB_ACTIONS:-} == true ]];then build=(); compute=(); fi
"${build[@]}" rustc --edition 2021 -O -C overflow-checks=yes local.rs -o "$tmp/local"
"${compute[@]}" "$tmp/local" >"$tmp/local.jsonl"
"${compute[@]}" python3 -B emit.py "$tmp"
(cd "$tmp"; sha256sum local.jsonl rules.json) | diff -u outputs.sha256 -
"${build[@]}" g++ -std=c++17 -O3 -Wall -Wextra check.cpp -o "$tmp/check"
"${compute[@]}" python3 -B test_localized.py "$tmp"
diff -u costs.csv "$tmp/costs.csv"
if [[ -n ${1:-} ]];then
    mkdir "$1"
    cp "$tmp"/{local.jsonl,rules.json,costs.csv} "$1/"
fi
