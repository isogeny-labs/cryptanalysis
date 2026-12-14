#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
export PYTHONDONTWRITEBYTECODE=1
tmp=$(mktemp -d)
trap 'find "$tmp" -depth -delete' EXIT
build=(exp build --)
compute=(exp compute --)
if [[ ${GITHUB_ACTIONS:-} == true ]];then
    build=()
    compute=()
fi
compile(){
    "${build[@]}" rustc --edition=2021 -O -C overflow-checks=yes "$1" -o "$2"
}
run(){
    "${compute[@]}" "$@"
}
(
 cd ../s4_pair_20261213
 ../s4_blocks_20261213/prepare.sh "$tmp"
 compile "$tmp/build/main.rs" "$tmp/pair"
 run "$tmp/pair" >"$tmp/stream"
 (cd "$tmp"; sha256sum stream) |diff -u <(head -1 outputs.sha256) -
)
parent=../s4_reduce_20261213
sed -n '4,19p;107,219p' "$parent/main.rs" >"$tmp/input.inc"
echo '}' >>"$tmp/input.inc"
cp main.rs ../s4_symbolic_20261213/cases.csv "$tmp/"
compile "$tmp/main.rs" "$tmp/reduce"
"${build[@]}" rustc --edition=2021 --test "$tmp/main.rs" -o "$tmp/tests"
run "$tmp/tests"
run "$tmp/reduce" "$tmp/stream" "$tmp/forms" compare >"$tmp/complete.csv"
cut -d, -f1-21 "$tmp/complete.csv" >"$tmp/counts.csv"
(cd "$tmp";sha256sum forms counts.csv)|diff -u outputs.sha256 -
xz -dc counts.csv.xz |diff -u - "$tmp/counts.csv"
cut -d, -f1,2,22-27 "$tmp/complete.csv" |diff -u <(xz -dc setup.csv.xz) -
run "$tmp/reduce" "$tmp/stream" "$tmp/standalone"
cmp "$tmp/forms" "$tmp/standalone"
python3 test_border.py
run python3 test_border.py "$tmp/forms" "$tmp/stream"
if [[ -n ${1:-} ]];then
    (set -o noclobber;cat "$tmp/forms" >"$1")
fi
