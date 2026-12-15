#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
export PYTHONDONTWRITEBYTECODE=1
tmp=$(mktemp -d)
trap 'find "$tmp" -depth -delete' EXIT
build=(exp build --)
compute=(exp compute --)
if [[ ${GITHUB_ACTIONS:-} == true ]];then build=(); compute=(); fi
for name in main panel;do
    "${build[@]}" rustc --edition 2021 -O -C overflow-checks=yes "$name.rs" -o "$tmp/$name"
done
"${compute[@]}" "$tmp/main" 2 1,1 0,1,2,3 '1,0,0,1;0,0,0,2' >"$tmp/example";head -1 "$tmp/example"
"${compute[@]}" "$tmp/panel" "$tmp"
(cd "$tmp";sha256sum dims.csv) | diff -u <(grep '  dims.csv$' ../s4_allsets_20261213/outputs.sha256) -
"${build[@]}" rustc --edition 2021 --test -O -C overflow-checks=yes modular.rs -o "$tmp/modular"
"${compute[@]}" "$tmp/modular"
"${compute[@]}" python3 summary.py "$tmp"
(cd "$tmp";sha256sum cases.csv dims.csv sizes.csv) | diff -u outputs.sha256 -
diff -u sizes.csv "$tmp/sizes.csv"
"${compute[@]}" "$tmp/main" 13 0 0,1,2,3,4,5,6,7,8,9,10,11,12 s4=0 >"$tmp/s4"
python3 test_orbitbase.py "$tmp"
if [[ -n ${1:-} ]];then
    mkdir "$1"
    cp "$tmp"/*.csv "$tmp"/example "$tmp"/s4 "$1/"
fi
