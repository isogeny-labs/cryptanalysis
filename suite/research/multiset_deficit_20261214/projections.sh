#!/usr/bin/env bash
set -euo pipefail
w="$1"
compute=(exp compute --)
if [[ ${GITHUB_ACTIONS:-} == true ]];then compute=();fi
jobs=()
for i in {0..7};do
    "${compute[@]}" "$w/pairs" "$i" 8 project <"$w/nine" >"$w/base$i" 2>"$w/b$i.log" &
    jobs+=("$!")
done
for job in "${jobs[@]}";do wait "$job";done
