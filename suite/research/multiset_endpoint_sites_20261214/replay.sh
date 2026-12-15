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
(cd ../../.. && sha256sum -c suite/research/multiset_endpoint_sites_20261214/parent.sha256)
bash ../multiset_one_miss_20261214/replay.sh "$w/data"
bash check.sh "$w/data/data/data/data/data/data/data/data/data/data/data/data/data/data/data/data/data/data/data"
