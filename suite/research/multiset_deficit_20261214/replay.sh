#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
(cd ../../.. && sha256sum -c suite/research/multiset_deficit_20261214/parent.sha256)
work=$(mktemp -d)
trap 'find "$work" -depth -delete' EXIT
compute=(exp compute --)
if [[ ${GITHUB_ACTIONS:-} == true ]];then compute=();fi
bash generate.sh "$work"
"${compute[@]}" python3 -B verify.py "$work"
