#!/usr/bin/env bash
# Materialize the exact first-parent implementation in a temporary directory.
set -euo pipefail
mkdir "$1"/{build,s4_symbolic_20261213,s4_bucket_check_20261213}
cp ../s4_symbolic_20261213/{main.rs,algebra.rs,cases.csv} "$1/s4_symbolic_20261213/"
cp ../s4_bucket_check_20261213/{main,verify}.rs "$1/s4_bucket_check_20261213/"
cp main.rs "$1/build/"
# Bring the private implementation into scope without its comparison driver.
sed -n '3p;6,123p' ../s4_adaptive_20261213/main.rs >"$1/build/core.inc"
