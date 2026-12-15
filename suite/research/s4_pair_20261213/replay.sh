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
    "${build[@]}" rustc --edition=2021 -C opt-level=2 -C overflow-checks=yes "$@"
}
run(){
    "${compute[@]}" "$@"
}
../s4_blocks_20261213/prepare.sh "$tmp"
compile "$tmp/build/main.rs" -o "$tmp/main"
run "$tmp/main" >"$tmp/stream"
compile "$tmp/build/audit.rs" -o "$tmp/audit"
run "$tmp/audit" "$tmp/stream" >"$tmp/results.csv"
(cd "$tmp";sha256sum stream results.csv)
(cd "$tmp";sha256sum stream results.csv) |diff -u outputs.sha256 -
diff -u <(xz -dc results.csv.xz) "$tmp/results.csv"
run python3 test_pair.py "$tmp/stream"
python3 -m unittest test_pair
run python3 trim.py |diff -u trim.txt -
(
    cd ../s4_blocks_20261213
    ./prepare.sh "$tmp/parent"
    compile "$tmp/parent/build/main.rs" -o "$tmp/parent/main"
    run "$tmp/parent/main" >"$tmp/parent/stream"
    (cd "$tmp/parent";sha256sum stream) |diff -u stream.sha256 -
)
run python3 reference.py "$tmp/parent/stream" "$tmp/ref" "$tmp/ref.csv"
cmp "$tmp/ref" "$tmp/stream"
cmp "$tmp/ref.csv" "$tmp/results.csv"
if [[ -n ${1:-} ]];then
    (set -o noclobber; cat "$tmp/stream" >"$1")
fi
