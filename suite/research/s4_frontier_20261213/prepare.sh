#!/usr/bin/env bash
set -euo pipefail
../s4_double_20261213/prepare.sh "$1"
# Retain the exact #2815 selector and multiplication. Parameterize
# its tagged elimination by a choice of multiplication routine.
src=../s4_cascade_20261213
sed -n '5,/^    fn extend(/{ /fn extend(/!p; }' "$src/main.rs" >"$1/build/graph.inc"
sed -n '/^    fn extend(/,/^    }$/p' "$src/main.rs" |
    sed 's/k: usize) -> Output/k: usize, stair: Option<\&[Vec<usize>]>) -> Output/; s/apply(g, \&cache\[\&parent\], j, \&mut cost, witness(k))/multiply(g, \&cache[\&parent], j, \&mut cost, k, stair)/' >>"$1/build/graph.inc"
