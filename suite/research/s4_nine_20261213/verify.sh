#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
sha256sum -c inputs.sha256
tmp=$(mktemp -d)
cleanup(){
    rm -f "$tmp"/{screen,search,systems,axioms,audit,ranks} "$tmp"/build/{main.rs,core.inc,elimination.inc,construct,audit.rs,points.rs,rank.inc,frontier.csv} "$tmp"/s4_symbolic_20261213/{main.rs,algebra.rs,cases.csv} "$tmp"/s4_bucket_check_20261213/{main.rs,verify.rs}
    rmdir "$tmp"/{build,s4_symbolic_20261213,s4_bucket_check_20261213} "$tmp"
}
trap cleanup EXIT
exp build -- lean Nine.lean >"$tmp/axioms"
diff -u lean-axioms.txt "$tmp/axioms"
exp build -- rustc --edition=2021 -O -C overflow-checks=yes search.rs -o "$tmp/search"
exp compute -- "$tmp/search" >"$tmp/screen"
diff -u screen.txt "$tmp/screen"
./prepare.sh "$tmp"
exp build -- rustc --edition=2021 -O -C overflow-checks=yes "$tmp/build/main.rs" -o "$tmp/build/construct"
exp compute -- "$tmp/build/construct" >"$tmp/systems"
(cd "$tmp"; sha256sum systems) | diff -u systems.sha256 -
grep -v '^R ' "$tmp/systems" | diff -u <(xz -dc results.csv.xz) -
./audit-inputs.sh "$tmp"
exp build -- rustc --edition=2021 -O -C overflow-checks=yes "$tmp/build/audit.rs" -o "$tmp/audit"
exp compute -- "$tmp/audit" "$tmp/systems" >"$tmp/ranks"
diff -u <(xz -dc ranks.csv.xz) "$tmp/ranks"
if [[ -n ${1:-} ]]; then
    (set -o noclobber; cat "$tmp/systems" >"$1")
fi
