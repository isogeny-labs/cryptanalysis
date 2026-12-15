#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
sha256sum -c inputs.sha256
tmp=$(mktemp -d)
cleanup() {
    rm -f "$tmp"/{bases,axioms,audit,frontier} "$tmp"/build/{main.rs,core.inc,graph.inc,construct,audit.rs,check.inc,search.rs,reference.csv} "$tmp"/s4_symbolic_20261213/{main.rs,algebra.rs,cases.csv} "$tmp"/s4_bucket_check_20261213/{main.rs,verify.rs} "$tmp"/s4_double_20261213/points.rs
    rmdir "$tmp"/{build,s4_symbolic_20261213,s4_bucket_check_20261213,s4_double_20261213} "$tmp"
}
trap cleanup EXIT
./prepare.sh "$tmp"
exp build -- lean Frontier.lean >"$tmp/axioms"
diff -u lean-axioms.txt "$tmp/axioms"
exp build -- rustc --edition=2021 -O -C overflow-checks=yes "$tmp/build/main.rs" -o "$tmp/build/construct"
exp compute -- "$tmp/build/construct" >"$tmp/bases"
./audit-inputs.sh "$tmp"
exp build -- rustc --edition=2021 -O -C overflow-checks=yes "$tmp/build/audit.rs" -o "$tmp/audit"
exp compute -- "$tmp/audit" "$tmp/bases" >"$tmp/frontier"
diff -u <(xz -dc frontier.csv.xz) "$tmp/frontier"
(cd "$tmp"; sha256sum bases) | diff -u bases.sha256 -
grep -v '^R ' "$tmp/bases" | diff -u <(xz -dc results.csv.xz) -
if [[ -n ${1:-} ]]; then
    (set -o noclobber; cat "$tmp/bases" >"$1")
fi
