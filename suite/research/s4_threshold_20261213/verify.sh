#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
sha256sum -c inputs.sha256
tmp=$(mktemp -d)
trap 'rm -f "$tmp/check" "$tmp/actual.csv" "$tmp/output"; rmdir "$tmp"' EXIT
exp build -- rustc --edition=2021 -O -C overflow-checks=yes --test main.rs -o "$tmp/check"
exp compute -- "$tmp/check" --exact threshold_profiles --nocapture | tee "$tmp/output"
grep -E '^width,|^[0-9]+,' "$tmp/output" >"$tmp/actual.csv"
diff -u results.csv "$tmp/actual.csv"
python3 summary.py "$tmp/actual.csv" | diff -u thresholds.csv -
