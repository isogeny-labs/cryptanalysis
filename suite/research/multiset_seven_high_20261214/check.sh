#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
build=(exp build --)
compute=(exp compute --)
if [[ ${GITHUB_ACTIONS:-} == true ]]; then build=(); compute=(); fi
for name in low high; do
    "${build[@]}" g++ -std=c++17 -O3 -Wall -Wextra -I../multiset_packing_20261214 "$name.cpp" -o "$1/seven-$name"
done
"${compute[@]}" python3 -B test_high.py "$1"
ulimit -c 0
"${compute[@]}" python3 -B controls.py "$1"
