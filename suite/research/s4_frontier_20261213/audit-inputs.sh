#!/usr/bin/env bash
set -euo pipefail
mkdir -p "$1/s4_double_20261213"
cp ../s4_double_20261213/points.rs "$1/s4_double_20261213/"
cp audit.rs ../s4_cascade_20261213/search.rs "$1/build/"
sed '/^fn main()/,$d' ../s4_cascade_20261213/audit.rs >"$1/build/check.inc"
xz -dc ../s4_selector_20261213/results.csv.xz >"$1/build/reference.csv"
