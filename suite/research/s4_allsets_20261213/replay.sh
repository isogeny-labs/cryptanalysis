#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
export PYTHONDONTWRITEBYTECODE=1
tmp=$(mktemp -d)
trap 'find "$tmp" -depth -delete' EXIT
compute=(exp compute --)
if [[ ${GITHUB_ACTIONS:-} == true ]];then
    compute=()
fi
run(){
    "${compute[@]}" "$@"
}
./build.sh "$tmp" panel
(cd "$tmp";run ./panel;sha256sum template grid.csv quartic.csv dims.csv)
for w in {1..13};do
    mask=$(( (1<<w)-1 ))
    for t in 0 1 7;do
        run "$tmp/emit" "$mask" "$t" "$tmp/$mask-$t.bin" >"$tmp/$mask-$t.stats"
    done
done
export OPENBLAS_NUM_THREADS=1
run python3 check.py "$tmp"
(cd "$tmp";sha256sum template grid.csv quartic.csv dims.csv cases.csv widths.csv wide.csv examples.csv)|diff -u outputs.sha256 -
diff -u widths.csv "$tmp/widths.csv"
for name in wide examples;do xz -dc "$name.csv.xz" |diff -u - "$tmp/$name.csv";done
python3 test_allsets.py
if [[ -n ${1:-} ]];then
    mkdir "$1"
    cp "$tmp"/*.csv "$tmp"/template "$1/"
fi
