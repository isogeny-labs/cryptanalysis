#!/usr/bin/env bash
set -euo pipefail
mkdir -p "$1"/{build,s4_double_20261213}
cp ../s4_double_20261213/points.rs "$1/s4_double_20261213/"
cp search.rs forms.rs "$1/build/"
sed -n '1,3p; /^fn insert(/,/^fn main()/{ /^fn main()/!p; }' ../s4_nine_20261213/search.rs |sed '/^#!/d' >"$1/build/span.inc"
xz -dc ../s4_selector_20261213/results.csv.xz >"$1/build/ref.csv"
cp initial.csv probe.rs shared.rs "$1/build/"
cp short.rs "$1/build/"
cp eight.rs "$1/build/"
cp deep.rs "$1/build/"
