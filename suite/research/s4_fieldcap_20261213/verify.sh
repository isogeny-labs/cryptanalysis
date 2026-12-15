#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
tmp=$(mktemp -d)
trap 'rm -f "$tmp/check" "$tmp/actual.csv" "$tmp/output"; rmdir "$tmp"' EXIT
exp build -- rustc --edition=2021 -C opt-level=1 -C overflow-checks=yes --test main.rs -o "$tmp/check"
exp compute -- "$tmp/check" --exact fieldcap --nocapture | tee "$tmp/output"
grep -E '^p,|^[0-9]+,' "$tmp/output" >"$tmp/actual.csv"
diff -u results.csv "$tmp/actual.csv"