#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
compute=(exp compute --)
if [[ ${GITHUB_ACTIONS:-} == true ]]; then compute=(); fi
"${compute[@]}" python3 -B test_one_miss.py "$1"
