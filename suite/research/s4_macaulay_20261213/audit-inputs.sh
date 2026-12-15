#!/usr/bin/env bash
set -euo pipefail
mkdir -p "$1/build"
(cd ../s4_frontier_20261213; ./audit-inputs.sh "$1")
sed '/^fn main()/,$d' ../s4_frontier_20261213/audit.rs >"$1/build/control.inc"
cp audit.rs "$1/build/"
xz -dc ../s4_frontier_20261213/results.csv.xz >"$1/build/frontier.csv"
