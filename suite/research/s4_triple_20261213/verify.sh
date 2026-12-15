#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
sha256sum -c inputs.sha256
tmp=$(mktemp -d)
trap 'rm -f "$tmp"/{search,search.csv,search.rs,audit,audit.rs,ref.csv,plain.csv,bases,axioms} "$tmp"/s4_symbolic_20261213/{main.rs,algebra.rs,cases.csv} "$tmp"/build/{construct,core.inc,main.rs,search.rs,audit.rs,plain.csv,ref.csv} "$tmp"/s4_bucket_check_20261213/{main.rs,verify.rs} "$tmp"/s4_double_20261213/points.rs; rmdir "$tmp"/{build,s4_symbolic_20261213,s4_bucket_check_20261213,s4_double_20261213} "$tmp"' EXIT
../s4_double_20261213/prepare.sh "$tmp"
exp build -- lean TripleGraph.lean >"$tmp/axioms"
diff -u lean-axioms.txt "$tmp/axioms"
exp build -- rustc --edition=2021 -O -C overflow-checks=yes "$tmp/build/main.rs" -o "$tmp/build/construct"
exp compute -- "$tmp/build/construct" >"$tmp/bases"
mkdir "$tmp/s4_double_20261213"
cp ../s4_double_20261213/points.rs "$tmp/s4_double_20261213/"
cp search.rs audit.rs "$tmp/build/"
xz -dc ../s4_symbolic_20261213/results.csv.xz >"$tmp/build/plain.csv"
xz -dc ../s4_double_20261213/results.csv.xz >"$tmp/build/ref.csv"
exp build -- rustc --edition=2021 -O -C overflow-checks=yes "$tmp/build/search.rs" -o "$tmp/search"
exp compute -- "$tmp/search" | diff -u <(xz -dc search.csv.xz) -
exp build -- rustc --edition=2021 -O -C overflow-checks=yes "$tmp/build/audit.rs" -o "$tmp/audit"
exp compute -- "$tmp/audit" "$tmp/bases"
(cd "$tmp"; sha256sum bases) | diff -u bases.sha256 -
grep -v '^R ' "$tmp/bases" | diff -u <(xz -dc results.csv.xz) -
if [[ -n ${1:-} ]]; then
    (set -o noclobber; cat "$tmp/bases" >"$1")
fi
