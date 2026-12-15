#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
(cd ../../.. && sha256sum -c suite/research/multiset_cubic_20261214/parent.sha256)
tmp=$(mktemp -d)
trap 'find "$tmp" -depth -delete' EXIT
compute=(exp compute --)
if [[ ${GITHUB_ACTIONS:-} == true ]];then compute=(); fi
../multiset_arity_20261214/replay.sh "$tmp/parent"
"${compute[@]}" python3 -B test_cubic.py "$tmp"
"${compute[@]}" python3 -B s4.py "$tmp"
cat "$tmp/s4.csv"
cat "$tmp/summary.csv"
(cd "$tmp" && sha256sum costs.csv) | tee "$tmp/digest"
if [[ -n ${1:-} ]];then
    mkdir "$1"
    cp "$tmp"/*.csv "$1/"
fi
diff -u costs.sha256 "$tmp/digest"
diff -u summary.csv "$tmp/summary.csv"
diff -u s4.csv "$tmp/s4.csv"
