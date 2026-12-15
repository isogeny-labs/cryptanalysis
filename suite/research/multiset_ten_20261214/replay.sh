#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
(cd ../../.. && sha256sum -c suite/research/multiset_ten_20261214/parent.sha256)
tmp=$(mktemp -d)
trap 'find "$tmp" -depth -delete' EXIT
build=(exp build --)
compute=(exp compute --)
if [[ ${GITHUB_ACTIONS:-} == true ]];then build=();compute=();fi
(cd ../multiset_dictionary_20261214; "${compute[@]}" python3 -B test_dictionary.py)
"${build[@]}" g++ -std=c++17 -O3 -Wall -Wextra verify.cpp -o "$tmp/check"
"${compute[@]}" python3 -B test_ten.py "$tmp/check"
