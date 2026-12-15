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
fi
compile(){
    "${build[@]}" rustc --edition=2021 -O -C overflow-checks=yes "$@"
}
run(){
    "${compute[@]}" "$@"
}
./prepare.sh "$tmp"
compile search.rs -o "$tmp/search"
run "$tmp/search" |diff -u <(xz -dc search.csv.xz) -
python3 bound.py >"$tmp/lower.cnf"
(cd "$tmp";sha256sum lower.cnf) |diff -u <(head -1 proof.sha256) -
compile --cfg initial "$tmp/build/main.rs" -o "$tmp/initial"
run "$tmp/initial" >"$tmp/stream"
(cd "$tmp";sha256sum stream) |diff -u initial.sha256 -
run python3 reference.py "$tmp/stream" >"$tmp/ref"
compile "$tmp/build/main.rs" -o "$tmp/main"
run "$tmp/main" >"$tmp/stream"
cmp "$tmp/ref" "$tmp/stream"
run python3 test_blocks.py "$tmp/stream"
compile "$tmp/build/audit.rs" -o "$tmp/audit"
run "$tmp/audit" "$tmp/stream" >"$tmp/results.csv"
(cd "$tmp";sha256sum stream results.csv)
(cd "$tmp";sha256sum stream) |diff -u stream.sha256 -
diff -u <(xz -dc results.csv.xz) "$tmp/results.csv"
python3 -m unittest test_blocks
python3 test_blocks.py
if [[ -n ${1:-} ]];then
    (set -o noclobber; cat "$tmp/stream" >"$1")
fi
