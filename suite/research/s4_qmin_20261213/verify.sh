#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
sha256sum -c inputs.sha256
tmp=$(mktemp -d)
cleanup(){
    rm -f "$tmp"/{systems,axioms,audit,ranks} "$tmp"/build/{main.rs,core.inc,elimination.inc,construct,audit.rs,points.rs,rank.inc,frontier.csv} "$tmp"/s4_symbolic_20261213/{main.rs,algebra.rs,cases.csv} "$tmp"/s4_bucket_check_20261213/{main.rs,verify.rs}
    rm -f "$tmp"/screen/{program,actual} "$tmp"/screen/build/{search.rs,probe.rs,shared.rs,short.rs,eight.rs,deep.rs,forms.rs,initial.csv,ref.csv,span.inc} "$tmp"/screen/s4_double_20261213/points.rs
    rmdir "$tmp"/screen/{build,s4_double_20261213} "$tmp"/{screen,build,s4_symbolic_20261213,s4_bucket_check_20261213} "$tmp"
}
trap cleanup EXIT
build=(exp build --)
compute=(exp compute --)
if [[ ${GITHUB_ACTIONS:-} == true ]]; then
    # The workflow runs Lean in its own job.
    build=()
    compute=()
else
    exp build -- lean Qmin.lean >"$tmp/axioms"
    diff -u lean-axioms.txt "$tmp/axioms"
fi
compile_rust(){
    "${build[@]}" rustc --edition=2021 -O -C overflow-checks=yes "$1" -o "$2"
}
./screen-inputs.sh "$tmp/screen"
for stage in search probe shared short eight deep; do
    compile_rust "$tmp/screen/build/$stage.rs" "$tmp/screen/program"
    "${compute[@]}" "$tmp/screen/program" >"$tmp/screen/actual"
    ref="$stage.txt"
    if [[ $stage == search ]]; then ref=initial.csv; fi
    diff -u "$ref" "$tmp/screen/actual"
done
./prepare.sh "$tmp"
compile_rust "$tmp/build/main.rs" "$tmp/build/construct"
"${compute[@]}" "$tmp/build/construct" >"$tmp/systems"
(cd "$tmp"; sha256sum systems) | diff -u systems.sha256 -
grep -v '^R ' "$tmp/systems" | diff -u <(xz -dc results.csv.xz) -
../s4_nine_20261213/audit-inputs.sh "$tmp"
compile_rust "$tmp/build/audit.rs" "$tmp/audit"
"${compute[@]}" "$tmp/audit" "$tmp/systems" >"$tmp/ranks"
diff -u <(xz -dc ranks.csv.xz) "$tmp/ranks"
if [[ -n ${1:-} ]]; then
    (set -o noclobber; cat "$tmp/systems" >"$1")
fi
