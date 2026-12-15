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
python3 receipts.py "$tmp"
diff -u costs.csv "$tmp/costs.csv"
../s4_factorgrid_20261213/replay.sh "$tmp/old"
for item in 8191-5 8191-10 8191-12 4096-8 4097-4 5461-3 8187-2 7679-9;do
    p="$tmp/$item"
    "${compute[@]}" "$tmp/direct" "${item%-*}" "${item#*-}" "$p.table" "$p.cert" >"$p.stats"
done
"${compute[@]}" python3 verify_projection.py "$tmp"
(cd "$tmp";sha256sum costs.csv comparison.csv) | diff -u outputs.sha256 -
diff -u comparison.csv "$tmp/comparison.csv"
python3 test_projection.py
if [[ -n ${1:-} ]];then
    mkdir "$1"
    cp "$tmp"/*.table "$tmp"/*.cert "$tmp"/*.stats "$tmp"/*.csv "$1/"
fi
