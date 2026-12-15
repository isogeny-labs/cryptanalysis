#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
export PYTHONDONTWRITEBYTECODE=1
sha256sum -c inputs.sha256
tmp=$(mktemp -d)
trap 'find "$tmp" -depth -delete' EXIT
build=(exp build --)
compute=(exp compute --)
if [[ ${GITHUB_ACTIONS:-} == true ]];then
    build=()
    compute=()
else
    exp build -- lean AffineSpan.lean >"$tmp/axioms"
    diff -u lean-axioms.txt "$tmp/axioms"
fi
compile(){
    "${build[@]}" rustc --edition=2021 -O -C overflow-checks=yes "$1" -o "$2"
}
run(){
    "${compute[@]}" "$@"
}
(
    cd ../s4_qbudget_20261213
    ./prepare.sh "$tmp"
    compile "$tmp/build/main.rs" "$tmp/main"
    run "$tmp/main" >"$tmp/systems"
    python3 compact.py "$tmp/systems" >"$tmp/compact"
    for id in systems compact;do
        (cd "$tmp";sha256sum "$id") |diff -u "$id.sha256" -
    done
)
./prepare.sh "$tmp"
for stage in screen nested;do
    compile "$tmp/$stage.rs" "$tmp/$stage"
done
run "$tmp/screen" "$tmp/systems" >"$tmp/trials"
diff -u trials.csv "$tmp/trials"
run "$tmp/nested" "$tmp/systems" "$tmp/compact" >"$tmp/upgrade"
diff -u nested.csv "$tmp/upgrade"
for p in direct nested repeat;do
    python3 construct.py "$tmp/systems" "$p" >"$tmp/$p.stream"
    grep -v '^R ' "$tmp/$p.stream" |diff -u <(xz -dc "$p.csv.xz") -
done
(cd "$tmp";sha256sum {direct,nested,repeat}.stream) |diff -u streams.sha256 -
compile "$tmp/build/audit.rs" "$tmp/audit"
run "$tmp/audit" "$tmp/compact" "$tmp"/{direct,nested,repeat}.stream >"$tmp/ranks"
diff -u <(xz -dc ranks.csv.xz) "$tmp/ranks"
python3 -m unittest test_affine
python3 test_affine.py
if [[ -n ${1:-} ]];then
    (set -o noclobber; cat "$tmp/direct.stream" >"$1")
fi
