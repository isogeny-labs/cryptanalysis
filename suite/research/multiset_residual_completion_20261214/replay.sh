#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
(cd ../../.. && sha256sum -c suite/research/multiset_residual_completion_20261214/parent.sha256)
tmp=$(mktemp -d)
trap 'find "$tmp" -depth -delete' EXIT
build=(exp build --)
compute=(exp compute --)
if [[ ${GITHUB_ACTIONS:-} == true ]]; then build=(); compute=(); fi
"${build[@]}" g++ -std=c++17 -O3 residual.cpp -o "$tmp/residual"
"${compute[@]}" python3 -B test_residual.py "$tmp/residual"
