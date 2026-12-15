#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
export OPENBLAS_NUM_THREADS=1 PYTHONDONTWRITEBYTECODE=1
tmp=$(mktemp -d)
trap 'find "$tmp" -depth -delete' EXIT
build=(exp build --)
compute=(exp compute --)
if [[ ${GITHUB_ACTIONS:-} == true ]];then build=(); compute=(); fi
parent=../s4_allsets_20261213
"$parent/replay.sh" "$tmp/data"
"$parent/build.sh" "$tmp"
"${build[@]}" rustc --edition 2021 -O -C overflow-checks=yes compress.rs -o "$tmp/compress"
for w in {1..13};do
    for t in 0 1 7;do
        m=$(((1<<w)-1))
        p="$tmp/$m-$t"
        "${compute[@]}" "$tmp/emit" "$m" "$t" "$p.bin" >"$p.stats"
        "${compute[@]}" "$tmp/compress" "$p.bin" "$p.table" >"$p.cost"
    done
done
"${compute[@]}" python3 audit.py "$tmp"
(cd "$tmp"; sha256sum costs.csv ranks.csv) | diff -u outputs.sha256 -
diff -u costs.csv "$tmp/costs.csv"
python3 test_associators.py
if [[ -n ${1:-} ]];then
    mkdir "$1"
    cp "$tmp"/*.table "$tmp"/*.csv "$1/"
fi
