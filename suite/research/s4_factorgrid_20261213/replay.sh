#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
export OPENBLAS_NUM_THREADS=1 PYTHONDONTWRITEBYTECODE=1
tmp=$(mktemp -d)
trap 'find "$tmp" -depth -delete' EXIT
build=(exp build --)
compute=(exp compute --)
if [[ ${GITHUB_ACTIONS:-} == true ]];then build=(); compute=(); fi
"${build[@]}" rustc --edition 2021 -O -C overflow-checks=yes main.rs -o "$tmp/direct"
for w in {1..13};do
    for t in 0 1 7;do
        m=$(((1<<w)-1))
        p="$tmp/$m-$t"
        "${compute[@]}" "$tmp/direct" "$m" "$t" "$p.table" "$p.cert" >"$p.stats"
    done
done
"${compute[@]}" python3 panel.py "$tmp" >"$tmp/summary.txt"
(cd "$tmp";sha256sum costs.csv) | diff -u outputs.sha256 -
diff -u costs.csv "$tmp/costs.csv"
for item in 8191-5 8191-10 8191-12 4096-8 4097-4 5461-3 8187-2 7679-9;do
    p="$tmp/$item"
    "${compute[@]}" "$tmp/direct" "${item%-*}" "${item#*-}" "$p.table" "$p.cert" >"$p.stats"
done
"${compute[@]}" python3 verify.py "$tmp" >>"$tmp/summary.txt"
"${build[@]}" rustc --edition 2021 -O -C overflow-checks=yes coverage.rs -o "$tmp/coverage"
"${compute[@]}" "$tmp/coverage" "$tmp/dims.csv" >>"$tmp/summary.txt"
(cd "$tmp";sha256sum dims.csv) | diff -u <(grep '  dims.csv$' ../s4_allsets_20261213/outputs.sha256) -
diff -u summary.txt "$tmp/summary.txt"
python3 test_factorgrid.py
if [[ -n ${1:-} ]];then
    mkdir "$1"
    cp "$tmp"/*.table "$tmp"/*.cert "$tmp"/*.stats "$tmp"/*.csv "$tmp"/summary.txt "$1/"
fi
