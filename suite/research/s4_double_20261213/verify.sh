#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
sha256sum -c inputs.sha256
tmp=$(mktemp -d)
trap 'rm -f "$tmp"/{search,search.log,search.rs,points.rs,audit,audit.rs,ref.csv,bases,axioms} "$tmp"/s4_symbolic_20261213/{main.rs,algebra.rs,cases.csv} "$tmp"/build/{construct,core.inc,main.rs} "$tmp"/s4_bucket_check_20261213/{main.rs,verify.rs}; rmdir "$tmp"/{build,s4_symbolic_20261213,s4_bucket_check_20261213} "$tmp"' EXIT
./prepare.sh "$tmp"
exp build -- lean DoubleGraph.lean >"$tmp/axioms"
diff -u lean-axioms.txt "$tmp/axioms"
exp build -- rustc --edition=2021 -O -C overflow-checks=yes "$tmp/build/main.rs" -o "$tmp/build/construct"
exp compute -- "$tmp/build/construct" >"$tmp/bases"
cp points.rs search.rs audit.rs "$tmp/"
xz -dc ../s4_symbolic_20261213/results.csv.xz >"$tmp/ref.csv"
exp build -- rustc --edition=2021 -O -C overflow-checks=yes "$tmp/search.rs" -o "$tmp/search"
exp compute -- "$tmp/search" | diff -u search.txt -
exp build -- rustc --edition=2021 -O -C overflow-checks=yes "$tmp/audit.rs" -o "$tmp/audit"
exp compute -- "$tmp/audit" "$tmp/bases"
(cd "$tmp"; sha256sum bases) | diff -u bases.sha256 -
grep -v '^R ' "$tmp/bases" | diff -u <(xz -dc results.csv.xz) -
if [[ -n ${1:-} ]]; then
    (set -o noclobber; cat "$tmp/bases" >"$1")
fi
