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
(cd ../../.. && sha256sum -c suite/research/multiset_site93_20261214/parent.sha256)
bash ../multiset_joint_endpoints_20261214/replay.sh "$w/data"
bash check.sh "$w/data/data/data/data/data/data/data/data/data/data/data/data/data/data"
