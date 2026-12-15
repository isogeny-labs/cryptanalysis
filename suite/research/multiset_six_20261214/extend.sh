#!/usr/bin/env bash
set -euo pipefail
root=$1
build=(exp build --)
compute=(exp compute --)
if [[ ${GITHUB_ACTIONS:-} == true ]]; then
    build=()
    compute=()
fi
"${build[@]}" g++ -std=c++17 -O3 -Wall -Wextra -I../multiset_packing_20261214 extensions.cpp -o "$root/extensions"
for a in 4 8; do
    if [[ $a == 4 ]]; then b=512; else b=64; fi
    jobs=()
    for i in {0..7}; do
        "${compute[@]}" "$root/extensions" "$a" "$b" "$root/six$i" \
            <"$root/parent/nine" >"$root/direct$a-$i" &
        jobs+=("$!")
    done
    for pid in "${jobs[@]}"; do wait "$pid"; done
done
