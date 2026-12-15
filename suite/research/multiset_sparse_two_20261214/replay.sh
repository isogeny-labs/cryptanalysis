#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
(cd ../../.. && sha256sum -c suite/research/multiset_sparse_two_20261214/parent.sha256)
tmp=$(mktemp -d)
trap 'find "$tmp" -depth -delete' EXIT
build=(exp build --)
compute=(exp compute --)
if [[ ${GITHUB_ACTIONS:-} == true ]];then build=();compute=();fi
d=$(realpath -m "${1:-$tmp/export}")

../multiset_reg_two_20261214/replay.sh "$d"
"${build[@]}" g++ -std=c++17 -Wall -Wextra -O3 frames.cpp -o "$tmp/frames"
"${compute[@]}" python3 -B adapt.py "$d" "$tmp/frames"
(cd "$d";sha256sum -c -) < changes.sha256
"${build[@]}" g++ -std=c++17 -O3 -Wall -Wextra independent.cpp -o "$tmp/verify"
"${compute[@]}" python3 -B test_sparse_two.py "$d" "$tmp/verify"
