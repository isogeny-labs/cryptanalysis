#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
sha256sum -c inputs.sha256
(set -o noclobber; xz -dc ../s4_graph_20261213/results.csv.xz >panel.csv)
tmp=$(mktemp -d)
trap 'rm -f panel.csv "$tmp/check" "$tmp/actual.csv" "$tmp/output" "$tmp/axioms"; rmdir "$tmp"' EXIT
exp build -- lean Menu.lean >"$tmp/axioms"
diff -u lean-axioms.txt "$tmp/axioms"
exp build -- rustc --edition=2021 -C opt-level=1 -C overflow-checks=yes --test main.rs -o "$tmp/check"
exp compute -- "$tmp/check" --exact menu --nocapture | tee "$tmp/output"
grep -E '^mask,|^[0-9]+,' "$tmp/output" >"$tmp/actual.csv"
xz -dc results.csv.xz | diff -u - "$tmp/actual.csv"
sed -n '/^CUBIC /p' "$tmp/output" | diff -u cubics.txt -
