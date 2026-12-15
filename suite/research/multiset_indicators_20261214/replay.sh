#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
(cd ../../.. && sha256sum -c suite/research/multiset_indicators_20261214/parent.sha256)
tmp=$(mktemp -d)
trap 'find "$tmp" -depth -delete' EXIT
build=(exp build --)
compute=(exp compute --)
if [[ ${GITHUB_ACTIONS:-} == true ]];then build=(); compute=(); fi
"${compute[@]}" python3 -B sites.py >"$tmp/sites"
"${build[@]}" rustc --edition 2021 -O -C overflow-checks=yes frames.rs -o "$tmp/frames"
"${compute[@]}" "$tmp/frames" <"$tmp/sites" >"$tmp/proof.txt"
diff -u proof.txt "$tmp/proof.txt"
"${build[@]}" g++ -std=c++17 -Wall -Wextra -O2 check.cpp -o "$tmp/check"
"${compute[@]}" python3 -B test_indicators.py "$tmp"
diff -u costs.csv "$tmp/costs.csv"
