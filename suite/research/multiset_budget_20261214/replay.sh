#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
(cd ../../.. && sha256sum -c suite/research/multiset_budget_20261214/parent.sha256)
tmp=$(mktemp -d)
trap 'find "$tmp" -depth -delete' EXIT
compute=(exp compute --)
if [[ ${GITHUB_ACTIONS:-} == true ]];then compute=(); fi
"${compute[@]}" python3 -B test_budget.py "$tmp"
cat "$tmp/sweep.csv"
if [[ -n ${1:-} ]];then
    mkdir "$1"
    cp "$tmp/sweep.csv" "$tmp/profiles.csv" "$1/"
fi
diff -u sweep.csv "$tmp/sweep.csv"
diff -u profiles.csv "$tmp/profiles.csv"
