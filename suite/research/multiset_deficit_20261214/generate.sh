#!/usr/bin/env bash
set -euo pipefail
w="$1"
build=(exp build --)
compute=(exp compute --)
if [[ ${GITHUB_ACTIONS:-} == true ]];then build=();compute=();fi
p=../multiset_packing_20261214
sed 's/if(__builtin_popcount(s\&716)>=4)/if(__builtin_popcount(s\&716)<4)/' "$p/cross.cpp" > "$w/all.cpp"
for src in "$p"/{enumerate,extensions,cross}.cpp "$w/all.cpp" pairs.cpp; do
    "${build[@]}" g++ -std=c++17 -O3 -I"$p" "$src" -o "$w/$(basename "$src" .cpp)"
done
"${compute[@]}" python3 -B prepare.py "$w" 2>"$w/parent.log" &
parent=$!
while [[ ! -s "$w/ten" ]] && kill -0 "$parent" 2>/dev/null;do sleep 1;done
jobs=("$parent")
for b in 4 512;do
    "${compute[@]}" "$w/all" "$b" 128 <"$w/ten" >"$w/x$b" 2>"$w/log$b" &
    jobs+=("$!")
done
for i in 0 1 2 3;do
    "${compute[@]}" "$w/pairs" "$i" 4 <"$w/nine" >"$w/pair$i" 2>"$w/p$i.log" &
    jobs+=("$!")
done
for job in "${jobs[@]}";do wait "$job";done
wc -l "$w"/{low.txt,x4,x512,pair[0-3]}
bash projections.sh "$w"
