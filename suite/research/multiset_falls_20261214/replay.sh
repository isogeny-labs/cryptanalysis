#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
(cd ../../.. && sha256sum -c suite/research/multiset_falls_20261214/parent.sha256)
tmp=$(mktemp -d)
trap 'find "$tmp" -depth -delete' EXIT
build=(exp build --)
compute=(exp compute --)
if [[ ${GITHUB_ACTIONS:-} == true ]];then build=(); compute=(); fi
parent=../multiset_ambient_20261214
"$parent/replay.sh" "$tmp/export"
d="$tmp/export"
"${compute[@]}" python3 -B pack.py "$d"
"${build[@]}" rustc --edition 2021 -O -C overflow-checks=yes falls.rs -o "$tmp/falls"
"${compute[@]}" "$tmp/falls" "$d"
(cd "$d"; sha256sum multiples.bin kernels.bin) | diff -u outputs.sha256 -
diff -u profiles.csv "$d/profiles.csv"
"${build[@]}" g++ -std=c++17 -Wall -Wextra -O3 verify.cpp -o "$d/verify"
"${compute[@]}" python3 -B test_falls.py "$d"
if [[ -n ${1:-} ]];then
    mkdir "$1"
    cp "$d"/{multiples.bin,kernels.bin,profiles.csv} hilbert.csv "$1/"
fi
