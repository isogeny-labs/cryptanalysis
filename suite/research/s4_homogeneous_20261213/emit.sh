#!/usr/bin/env bash
set -euo pipefail
export PYTHONDONTWRITEBYTECODE=1
tmp=$(mktemp -d)
trap 'find "$tmp" -depth -delete' EXIT
build=(exp build --)
compute=(exp compute --)
if [[ ${GITHUB_ACTIONS:-} == true ]];then
    build=()
    compute=()
fi
compile(){
    "${build[@]}" rustc --edition=2021 -C opt-level=2 -C overflow-checks=yes "$@"
}
run(){
    "${compute[@]}" "$@"
}
mask=${1:?expected mask, parameter and fresh output directory}
t=${2:?missing parameter}
dest=${3:?missing fresh output directory}
mkdir "$dest"
dest=$(realpath "$dest")
cd "$(dirname "$0")"
p=../s4_widepair_20261213
mkdir -p "$tmp"/{build,s4_bucket_check_20261213}
cp ../s4_bucket_check_20261213/{main.rs,verify.rs} "$tmp/s4_bucket_check_20261213/"
sed -n '2,39p' ../s4_symbolic_20261213/algebra.rs >"$tmp/build/input.inc"
sed -n '2,/^struct Table {/ { /^struct Table {/!p; }' "$p/main.rs" >"$tmp/build/ordinary.inc"
cp one.rs main.rs "$p/omit.txt" "$tmp/build/"
compile "$tmp/build/one.rs" -o "$tmp/one"
compile "$tmp/build/main.rs" -o "$tmp/emit"
run "$tmp/one" "$mask" "$t" >"$tmp/rows"
run "$tmp/emit" block.txt "$tmp/rows" "$dest/template" "$dest/matrix.bin" "$mask" "$t" >"$dest/costs.txt"
cp block.txt "$dest/"
cat "$dest/costs.txt"
