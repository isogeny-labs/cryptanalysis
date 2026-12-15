#!/usr/bin/env bash
set -euo pipefail
mkdir -p "$1"/{build,s4_bucket_check_20261213}
cp ../s4_bucket_check_20261213/{main.rs,verify.rs} "$1/s4_bucket_check_20261213/"
sed -n '2,39p' ../s4_symbolic_20261213/algebra.rs >"$1/build/input.inc"
cp ../s4_symbolic_20261213/cases.csv "$1/build/"
cp main.rs block.txt "$1/build/"
cp audit.rs "$1/build/"
