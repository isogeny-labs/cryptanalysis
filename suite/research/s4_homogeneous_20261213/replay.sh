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
    "${build[@]}" rustc --edition=2021 -C opt-level=2 -C overflow-checks=yes "$@"
}
run(){
    "${compute[@]}" "$@"
}
p=../s4_widepair_20261213
mkdir -p "$tmp"/{build,s4_bucket_check_20261213}
cp ../s4_bucket_check_20261213/{main.rs,verify.rs} "$tmp/s4_bucket_check_20261213/"
sed -n '2,39p' ../s4_symbolic_20261213/algebra.rs >"$tmp/build/input.inc"
cp "$p"/{main.rs,block.txt} "$tmp/build/"
compile "$tmp/build/main.rs" -o "$tmp/wide"
run "$tmp/wide" "$tmp/rows" "$tmp/forms" >"$tmp/results.csv"
(cd "$tmp";sha256sum rows forms results.csv)|diff -u <(head -3 "$p/outputs.sha256") -
cp main.rs "$p/omit.txt" "$tmp/"
compile "$tmp/main.rs" -o "$tmp/emit"
for name in orig new;do
    block=block.txt
    if [[ $name == orig ]];then block="$p/block.txt";fi
    run "$tmp/emit" "$block" "$tmp/rows" "$tmp/$name.template" "$tmp/$name.bin" >"$tmp/$name.log"
    head -1 "$tmp/$name.log"
    (cd "$tmp";sha256sum "$name".{template,bin,log})
done
export OPENBLAS_NUM_THREADS=1
run python3 verify.py "$tmp" >"$tmp/check.csv"
(cd "$tmp";sha256sum orig.pairs new.pairs check.csv)
(cd "$tmp";sha256sum {orig,new}.{template,bin,log} orig.pairs new.pairs check.csv)|diff -u outputs.sha256 -
python3 test_emission.py
run python3 check_setup.py
./emit.sh 8191 7 "$tmp/single"
cmp "$tmp/single/template" "$tmp/new.template"
dd if="$tmp/new.bin" bs=2715879 skip=176 count=1 status=none |cmp - "$tmp/single/matrix.bin"
