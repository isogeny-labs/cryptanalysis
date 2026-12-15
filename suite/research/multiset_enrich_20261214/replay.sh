#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
(cd ../../.. && sha256sum -c suite/research/multiset_enrich_20261214/parent.sha256)
tmp=$(mktemp -d)
trap 'find "$tmp" -depth -delete' EXIT
build=(exp build --)
compute=(exp compute --)
if [[ ${GITHUB_ACTIONS:-} == true ]];then build=(); compute=(); fi
parent=../multiset_ambient_20261214
d="$tmp/export"
mkdir "$d"
k=33
if [[ ${1:-} == --emit ]];then
    k=${3:-33}
    case "$k" in 5|31|32|33) ;; *) exit 2 ;; esac
fi
for name in ambient append;do
    "${build[@]}" rustc --edition 2021 -O -C overflow-checks=yes "$parent/$name.rs" -o "$tmp/$name"
    "${compute[@]}" "$tmp/$name" "$d"
done
(cd "$d";sha256sum ambient.json map.bin constraints.json) | diff -u "$parent/outputs.sha256" -
"${compute[@]}" python3 -B ../multiset_falls_20261214/pack.py "$d"
"${build[@]}" g++ -std=c++17 -O3 -Wall -Wextra enrich.cpp -o "$tmp/enrich"
"${compute[@]}" python3 -B design.py "$d" 0
diff -u list.json "$d/list.json"
"${compute[@]}" "$tmp/enrich" "$d" emit "$k"
if [[ ${1:-} == --emit ]];then
    mkdir "${2:?fresh output directory required}"
    cp "$d"/{ambient.json,constraints.json,list.json,rows.bin,cost.csv} "$2/"
    exit 0
fi
# All constraint rows have already been constructed.
"${build[@]}" g++ -std=c++17 -O3 "$parent/verify.cpp" -o "$d/verify"
(cd "$parent"; "${compute[@]}" python3 -B test_ambient.py "$d")
"${compute[@]}" "$tmp/enrich" "$d" rank
"${compute[@]}" python3 -B select_list.py "$d" 0
(cd "$d";sha256sum list.json rows.bin ranks.csv cost.csv four.bin five.bin) | diff -u outputs.sha256 -
for file in four.bin five.bin;do
    (cd "$d";sha256sum "$file") | diff -u <(sed -n "s/kernels.bin/$file/p" ../multiset_falls_20261214/outputs.sha256) -
done
"${build[@]}" rustc --edition 2021 -O -C overflow-checks=yes verify.rs -o "$d/verify"
"${compute[@]}" python3 -B test_enrich.py "$d"
diff -u summary.csv "$d/summary.csv"
if [[ -n ${1:-} ]];then
    mkdir "$1"
    cp "$d"/{list.json,rows.bin,ranks.csv,cost.csv,summary.csv,four.bin,five.bin} "$1/"
fi
