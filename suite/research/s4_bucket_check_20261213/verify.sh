#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
tmp=$(mktemp -d)
trap 'rm -f "$tmp/check" "$tmp/actual.csv" "$tmp/output"; rmdir "$tmp"' EXIT
exp build -- rustc --edition=2021 -O -C overflow-checks=yes --test main.rs -o "$tmp/check"
exp compute -- "$tmp/check" --nocapture | tee "$tmp/output"
{
    echo 'width,t,variables,dimension,dreg,rows,terms,max_degree,dense_slots'
    grep -E '^[0-9]+(,[0-9]+){8}$' "$tmp/output"
} >"$tmp/actual.csv"
diff -u results.csv "$tmp/actual.csv"
