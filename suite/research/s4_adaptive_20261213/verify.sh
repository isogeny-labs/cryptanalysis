#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
sha256sum -c inputs.sha256
tmp=$(mktemp -d)
sym="$tmp/s4_symbolic_20261213"
bucket="$tmp/s4_bucket_check_20261213"
trap 'rm -f "$tmp"/{audit,axioms,actual.csv} "$tmp"/build/{construct,main.rs,bases} "$sym"/{main.rs,algebra.rs,cases.csv,plain.csv,graph.csv,audit.rs} "$bucket"/{main.rs,verify.rs}; rmdir "$tmp"/build "$sym" "$bucket" "$tmp"' EXIT
mkdir "$tmp/build" "$sym" "$bucket"
exp build -- lean Adaptive.lean >"$tmp/axioms"
diff -u lean-axioms.txt "$tmp/axioms"
cp main.rs "$tmp/build/"
cp ../s4_symbolic_20261213/{main.rs,algebra.rs,cases.csv} "$sym/"
cp ../s4_bucket_check_20261213/{main,verify}.rs "$bucket/"
exp build -- rustc --edition=2021 -O -C overflow-checks=yes "$tmp/build/main.rs" -o "$tmp/build/construct"
(cd "$tmp/build"; exp compute -- ./construct) >"$tmp/actual.csv"
cp ../s4_symbolic_20261213/audit.rs "$sym/"
xz -dc ../s4_graph_20261213/results.csv.xz >"$sym/plain.csv"
xz -dc ../s4_universal_20261213/results.csv.xz >"$sym/graph.csv"
exp build -- rustc --edition=2021 -O -C overflow-checks=yes "$sym/audit.rs" -o "$tmp/audit"
exp compute -- "$tmp/audit" "$tmp/build/bases"
(cd "$tmp/build"; sha256sum bases) | diff -u ../s4_symbolic_20261213/bases.sha256 -
grep -v '^R ' "$tmp/build/bases" | diff -u <(xz -dc ../s4_symbolic_20261213/results.csv.xz) -
for policy in raw last first low; do
    grep -E "^mask,|,$policy," "$tmp/actual.csv" | diff -u <(xz -dc "$policy.csv.xz") -
done
