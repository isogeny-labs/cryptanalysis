#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
sha256sum -c inputs.sha256
tmp=$(mktemp -d)
trap 'rm -f "$tmp"/{bases,audit,axioms,plain.csv,graph.csv,audit.rs} "$tmp"/build/{construct,algebra.rs,main.rs,cases.csv} "$tmp"/s4_bucket_check_20261213/{main.rs,verify.rs}; rmdir "$tmp"/{build,s4_bucket_check_20261213} "$tmp"' EXIT
exp build -- lean Symbolic.lean >"$tmp/axioms"
diff -u lean-axioms.txt "$tmp/axioms"
mkdir "$tmp"/{build,s4_bucket_check_20261213}
cp main.rs algebra.rs cases.csv "$tmp/build/"
cp ../s4_bucket_check_20261213/{main,verify}.rs "$tmp/s4_bucket_check_20261213/"
exp build -- rustc --edition=2021 -O -C overflow-checks=yes "$tmp/build/main.rs" -o "$tmp/build/construct"
exp compute -- "$tmp/build/construct" >"$tmp/bases"
xz -dc ../s4_graph_20261213/results.csv.xz >"$tmp/plain.csv"
xz -dc ../s4_universal_20261213/results.csv.xz >"$tmp/graph.csv"
cp audit.rs "$tmp/"
exp build -- rustc --edition=2021 -O -C overflow-checks=yes "$tmp/audit.rs" -o "$tmp/audit"
exp compute -- "$tmp/audit" "$tmp/bases"
(cd "$tmp"; sha256sum bases) | diff -u bases.sha256 -
grep -v '^R ' "$tmp/bases" | diff -u <(xz -dc results.csv.xz) -
if [[ -n ${1:-} ]]; then
    (set -o noclobber; cat "$tmp/bases" >"$1")
fi
