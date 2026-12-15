#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
(cd ../../.. && sha256sum -c suite/research/multiset_half_count_20261214/parent.sha256)
compute=(exp compute --)
if [[ ${GITHUB_ACTIONS:-} == true ]]; then compute=(); fi
"${compute[@]}" python3 -B test_half.py
