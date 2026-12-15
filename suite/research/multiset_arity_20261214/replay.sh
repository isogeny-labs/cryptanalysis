#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
(cd ../../.. && sha256sum -c suite/research/multiset_arity_20261214/parent.sha256)
tmp=$(mktemp -d)
trap 'find "$tmp" -depth -delete' EXIT
build=(exp build --)
compute=(exp compute --)
if [[ ${GITHUB_ACTIONS:-} == true ]];then build=(); compute=(); fi
python3 count.py "$tmp/parent.rs"
flags=(--edition 2021 -O -C overflow-checks=yes main.rs)
"${build[@]}" rustc "${flags[@]}" -o "$tmp/plain"
"${build[@]}" env COUNTED_PARENT="$tmp/parent.rs" rustc --cfg counted "${flags[@]}" -o "$tmp/counted"
"${compute[@]}" python3 -B test_arity.py "$tmp"
(cd "$tmp";sha256sum cases.csv) | tee "$tmp/actual"
python3 summary.py "$tmp/cases.csv" | tee "$tmp/summary.csv"
if [[ -n ${1:-} ]];then
    mkdir "$1"
    cp "$tmp"/*.csv "$1/"
fi
diff -u cases.sha256 "$tmp/actual"
diff -u summary.csv "$tmp/summary.csv"
