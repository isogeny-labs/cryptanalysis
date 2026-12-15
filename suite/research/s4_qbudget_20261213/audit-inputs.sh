#!/usr/bin/env bash
set -euo pipefail
../s4_nine_20261213/audit-inputs.sh "$1"
src=../s4_qmin_20261213/audit.rs
sed -n '4,57p' "$src" |sed 's/fn eval/fn prior/; s/k: \&Forms/k: \&usize/' >"$1/build/evaluation.inc"
sed -n '60,97p' "$src" >"$1/build/flats.inc"
