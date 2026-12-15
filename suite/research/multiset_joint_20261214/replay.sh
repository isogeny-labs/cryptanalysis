#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
if [[ $# -eq 0 ]]; then
    w=$(mktemp -d)
    trap 'find "$w" -depth -delete' EXIT
else
    w=$(realpath -m "$1")
    mkdir "$w"
fi
(cd ../../.. && sha256sum -c suite/research/multiset_joint_20261214/parent.sha256)
bash ../multiset_forced_20261214/replay.sh "$w/data"
compute=(exp compute --)
if [[ ${GITHUB_ACTIONS:-} == true ]]; then compute=(); fi
"${compute[@]}" python3 -B test_joint.py "$w/data/data/data"
