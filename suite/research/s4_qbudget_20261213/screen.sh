#!/usr/bin/env bash
set -euo pipefail
mkdir -p "$1"/{screen,s4_double_20261213}
cp ../s4_double_20261213/points.rs "$1/s4_double_20261213/"
sed -n '1,3p; /^fn insert(/,/^fn main()/{ /^fn main()/!p; }' ../s4_nine_20261213/search.rs |sed '/^#!/d' >"$1/screen/span.inc"
cp screen.rs "$1/screen/"
xz -dc ../s4_qmin_20261213/results.csv.xz >"$1/screen/prior.csv"
cp mixed.rs screen.csv "$1/screen/"
cp squares.rs mixed.csv "$1/screen/"
cp early.rs squares.csv "$1/screen/"
cp seven.rs "$1/screen/"
sed '/let dim = r \* (r + 1)/i\    assert_eq!(heads.len(),23); let tail=heads.pop().unwrap(); for (i,row) in heads.iter_mut().enumerate(){for (x,\&y) in row.iter_mut().zip(\&tail){*x=m(*x+(i+1) as i32*y);}}' "$1/screen/span.inc" >"$1/screen/project.inc"
