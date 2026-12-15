#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
sha256sum -c inputs.sha256
tmp=$(mktemp -d)
trap 'find "$tmp" -depth -delete' EXIT
build=(exp build --)
compute=(exp compute --)
if [[ ${GITHUB_ACTIONS:-} == true ]];then
    build=()
    compute=()
else
    exp build -- lean Qbudget.lean >"$tmp/axioms"
    diff -u lean-axioms.txt "$tmp/axioms"
fi
compile(){
    "${build[@]}" rustc --edition=2021 -O -C overflow-checks=yes "$1" -o "$2"
}
run(){
    "${compute[@]}" "$@"
}
./screen.sh "$tmp"
for stage in screen mixed squares early seven;do
    compile "$tmp/screen/$stage.rs" "$tmp/program"
    run "$tmp/program" >"$tmp/actual"
    diff -u "$stage.csv" "$tmp/actual"
done
python3 codes.py |diff -u codes.csv -
./prepare.sh "$tmp"
compile compress.rs "$tmp/compress"
# Replay the original codimension-one failures before the seven-coordinate change.
sed 's/k == 7 && n == 43/false/' "$tmp/build/main.rs" >"$tmp/build/initial.rs"
compile "$tmp/build/initial.rs" "$tmp/initial"
run "$tmp/initial" >"$tmp/systems"
(cd "$tmp"; sha256sum systems) |diff -u initial.sha256 -
run "$tmp/compress" "$tmp/systems" >"$tmp/trial0"
diff -u trial0.csv "$tmp/trial0"
compile "$tmp/build/main.rs" "$tmp/main"
run "$tmp/main" >"$tmp/systems"
(cd "$tmp"; sha256sum systems) |diff -u systems.sha256 -
grep -v '^R ' "$tmp/systems" |diff -u <(xz -dc results.csv.xz) -
run "$tmp/compress" "$tmp/systems" >"$tmp/trials"
diff -u trials.csv "$tmp/trials"
python3 projections.py "$tmp/trials" |diff -u projection.csv -
python3 compact.py "$tmp/systems" >"$tmp/compact"
(cd "$tmp"; sha256sum compact) |diff -u compact.sha256 -
grep -v '^R ' "$tmp/compact" |diff -u <(xz -dc compact.csv.xz) -
run "$tmp/compress" "$tmp/compact" verify >"$tmp/certificates"
diff -u <(xz -dc certificates.csv.xz) "$tmp/certificates"
./audit-inputs.sh "$tmp"
compile "$tmp/build/audit.rs" "$tmp/audit"
run "$tmp/audit" "$tmp/systems" >"$tmp/ranks"
run "$tmp/audit" "$tmp/compact" compact >"$tmp/compact-ranks"
for f in ranks compact-ranks;do diff -u <(xz -dc "$f.csv.xz") "$tmp/$f";done
python3 report.py "$tmp/budgets.csv.xz"
diff -u <(xz -dc budgets.csv.xz) <(xz -dc "$tmp/budgets.csv.xz")
if [[ -n ${1:-} ]];then
    (set -o noclobber; cat "$tmp/compact" >"$1")
fi
