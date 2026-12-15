#!/usr/bin/env bash
set -euo pipefail
../s4_qmin_20261213/prepare.sh "$1"
src=../s4_qmin_20261213
sed -n '4,86p;88,104p' "$src/main.rs" >"$1/build/parent.inc"
sed -n '25,51p' ../s4_frontier_20261213/main.rs >"$1/build/stair.inc"
sed -i 's/h1: usize)/h1: usize, flags:\&mut usize)/; /if p.is_empty()/i            *flags += 1;' "$1/build/stair.inc"
sed -i 's/forms:\&\[Form\]/forms:\&[Form],words:\&[Vec<usize>]/;s/apply(g, \&cache/multiply(g, \&cache/;s/cost,forms)/cost,forms,words)/' "$1/build/elimination.inc"
cp codes.csv "$1/build/"
