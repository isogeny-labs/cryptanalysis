#!/usr/bin/env bash
set -euo pipefail
cp audit.rs "$1/build/"
cp ../s4_double_20261213/points.rs "$1/build/"
sed -n '/^fn insert(/,/^}/p' ../s4_frontier_20261213/audit.rs >"$1/build/rank.inc"
sed -n '/^type Row/,/^fn main()/{ /^fn main()/!p; }' ../s4_macaulay_20261213/audit.rs | sed 's/\[0; 10\]/[0; 12]/g' >>"$1/build/rank.inc"
xz -dc ../s4_frontier_20261213/results.csv.xz >"$1/build/frontier.csv"
