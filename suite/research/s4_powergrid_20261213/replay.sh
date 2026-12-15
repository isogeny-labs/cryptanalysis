#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
export OPENBLAS_NUM_THREADS=1 PYTHONDONTWRITEBYTECODE=1
tmp=$(mktemp -d)
trap 'find "$tmp" -depth -delete' EXIT
build=(exp build --)
compute=(exp compute --)
if [[ ${GITHUB_ACTIONS:-} == true ]];then build=(); compute=(); fi
"${build[@]}" rustc --edition 2021 --test -O -C overflow-checks=yes quartic.rs -o "$tmp/quartic"
"${compute[@]}" "$tmp/quartic"
"${build[@]}" rustc --edition 2021 -O -C overflow-checks=yes main.rs -o "$tmp/direct"
for w in {1..13};do
    for t in 0 1 7;do
        m=$(((1<<w)-1))
        p="$tmp/$m-$t"
        "${compute[@]}" "$tmp/direct" "$m" "$t" "$p.table" "$p.cert" >"$p.stats"
    done
done
"${compute[@]}" python3 check.py "$tmp"
(cd "$tmp";sha256sum costs.csv) | diff -u outputs.sha256 -
diff -u costs.csv "$tmp/costs.csv"
python3 test_powergrid.py
../s4_allsets_20261213/replay.sh "$tmp/parent"
python3 cache.py "$tmp/parent" | diff -u cache.txt -
if [[ -n ${1:-} ]];then
    mkdir "$1"
    cp "$tmp"/*.table "$tmp"/*.cert "$tmp"/costs.csv "$1/"
fi
