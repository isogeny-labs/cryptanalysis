#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
(cd ../../.. && sha256sum -c suite/research/multiset_twenty_20261214/parent.sha256)
if [[ $# -eq 0 ]];then
    w=$(mktemp -d)
    trap 'find "$w" -depth -delete' EXIT
else
    w=$(realpath -m "$1")
    mkdir "$w"
fi
build=(exp build --)
compute=(exp compute --)
if [[ ${GITHUB_ACTIONS:-} == true ]];then build=();compute=();fi
p=../multiset_packing_20261214
parent=../multiset_deficit_20261214
mkdir "$w/parent"
(cd "$parent" && bash generate.sh "$w/parent") &
root=$!
compile(){ "${build[@]}" g++ -std=c++17 -O3 -Wall -Wextra -I"$p" -I"$parent" "$@"; }
compile mixed.cpp -o "$w/high"
compile -DSIX mixed.cpp -o "$w/low"
compile stream.cpp -o "$w/stream"
sed 's/base=s|128;/base=s;/' "$parent/pairs.cpp" >"$w/six.cpp"
compile "$w/six.cpp" -o "$w/six"
while [[ ! -s "$w/parent/ten" ]] && kill -0 "$root" 2>/dev/null;do sleep 1;done
jobs=("$root")
for a in 4 512;do for b in 8 64;do
    "${compute[@]}" "$w/high" "$a" "$b" <"$w/parent/ten" >"$w/h$a-$b" &
    jobs+=("$!")
done;done
for i in {0..7};do
    (
    "${compute[@]}" "$w/six" "$i" 8 project <"$w/parent/nine" >"$w/six$i" 2>"$w/s$i.log"
    for a in 4 512;do for b in 8 64;do
        "${compute[@]}" "$w/low" "$a" "$b" "$w/six$i" <"$w/parent/nine" >"$w/l$i-$a-$b"
    done;done
    ) &
    jobs+=("$!")
done
for pid in "${jobs[@]}";do wait "$pid";done
"${compute[@]}" python3 -B classify.py "$w" "$w/parent"
"${compute[@]}" python3 -B verify.py "$w/parent" "$w" "$w/stream"
