#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
sha256sum -c inputs.sha256
tmp=$(mktemp -d)
cleanup(){
    rm -f "$tmp"/{bases,reduced,reduce,axioms,audit,ranks} "$tmp"/build/{main.rs,core.inc,graph.inc,construct,audit.rs,check.inc,search.rs,reference.csv,control.inc,frontier.csv} "$tmp"/s4_symbolic_20261213/{main.rs,algebra.rs,cases.csv} "$tmp"/s4_bucket_check_20261213/{main.rs,verify.rs} "$tmp"/s4_double_20261213/points.rs
    rmdir "$tmp"/{build,s4_symbolic_20261213,s4_bucket_check_20261213,s4_double_20261213} "$tmp"
}
trap cleanup EXIT
exp build -- lean Macaulay.lean >"$tmp/axioms"
diff -u lean-axioms.txt "$tmp/axioms"
(cd ../s4_frontier_20261213; ./prepare.sh "$tmp")
exp build -- rustc --edition=2021 -O -C overflow-checks=yes "$tmp/build/main.rs" -o "$tmp/build/construct"
exp compute -- "$tmp/build/construct" >"$tmp/bases"
(cd "$tmp"; sha256sum bases) | diff -u ../s4_frontier_20261213/bases.sha256 -
exp build -- rustc --edition=2021 -O -C overflow-checks=yes main.rs -o "$tmp/reduce"
exp compute -- "$tmp/reduce" "$tmp/bases" >"$tmp/reduced"
(cd "$tmp"; sha256sum reduced) | diff -u reduced.sha256 -
grep -v '^R ' "$tmp/reduced" | diff -u <(xz -dc results.csv.xz) -
./audit-inputs.sh "$tmp"
exp build -- rustc --edition=2021 -O -C overflow-checks=yes "$tmp/build/audit.rs" -o "$tmp/audit"
exp compute -- "$tmp/audit" "$tmp/reduced" >"$tmp/ranks"
diff -u <(xz -dc ranks.csv.xz) "$tmp/ranks"
if [[ -n ${1:-} ]]; then
    (set -o noclobber; cat "$tmp/reduced" >"$1")
fi
