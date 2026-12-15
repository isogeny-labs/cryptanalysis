#!/usr/bin/env bash
set -euo pipefail
sed '/^\/\/ Every added row/,$d' ../s4_qbudget_20261213/compress.rs >"$1/core.inc"
cp screen.rs "$1/"
cp nested.rs "$1/"
mkdir -p "$1/build"
../s4_qbudget_20261213/audit-inputs.sh "$1"
sed '/^include!("flats.inc");/,$d' ../s4_qbudget_20261213/audit.rs >"$1/build/eval.inc"
