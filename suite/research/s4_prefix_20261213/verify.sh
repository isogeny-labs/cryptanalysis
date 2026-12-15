#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
sha256sum -c inputs.sha256
tmp=$(mktemp -d)
trap 'rm -f "$tmp/check" "$tmp/actual.csv" "$tmp/output" "$tmp/axioms"; rmdir "$tmp"' EXIT
exp build -- lean Prefix.lean >"$tmp/axioms"
diff -u lean-axioms.txt "$tmp/axioms"
exp build -- rustc --edition=2021 -C opt-level=1 -C overflow-checks=yes --test main.rs -o "$tmp/check"
exp compute -- "$tmp/check" --exact prefixes --nocapture | tee "$tmp/output"
grep -E '^width,|^[0-9]+,' "$tmp/output" >"$tmp/actual.csv"
gzip -dc results.csv.gz | diff -u - "$tmp/actual.csv"
