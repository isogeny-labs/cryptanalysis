#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
tmp=$1
p=../s4_homogeneous_20261213
mkdir -p "$tmp"/{build,s4_bucket_check_20261213}
cp ../s4_bucket_check_20261213/{main.rs,verify.rs} "$tmp/s4_bucket_check_20261213/"
sed -n '2,39p' ../s4_symbolic_20261213/algebra.rs >"$tmp/build/input.inc"
sed -n '5,/^fn main() {/ { /^fn main() {/!p; }' "$p/main.rs"|sed 's/indices.len(), 959/indices.len(), 969/' >"$tmp/build/template.inc"
cp main.rs panel.rs "$p/block.txt" "$tmp/build/"
build=(exp build --)
if [[ ${GITHUB_ACTIONS:-} == true ]]; then build=(); fi
compile(){
    "${build[@]}" rustc --edition=2021 -O -C overflow-checks=yes "$tmp/build/main.rs" "$@"
}
compile -o "$tmp/emit"
if [[ ${2:-} == panel ]];then compile --cfg panel -o "$tmp/panel";fi
