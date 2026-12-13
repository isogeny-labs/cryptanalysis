#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
sha256sum -c --quiet inputs.sha256
for folder in ../s4_grid_blocks_20261212 ../s4_grid_boundary_20261212; do
    (cd "$folder" && sha256sum -c --quiet inputs.sha256)
done
(cd ../s4_rank_profile_20261212/baseline && sha256sum -c --quiet basis.sha256)
build=()
run=()
if command -v exp >/dev/null; then
    build=(exp build --)
    run=(exp compute --)
fi
flags=(--edition 2021 -Dwarnings -C overflow-checks=yes -C codegen-units=1)
"${build[@]}" rustc "${flags[@]}" fixtures.rs -o "$tmp/fixtures"
"$tmp/fixtures" >"$tmp/fresh.tsv"
cmp fresh.tsv "$tmp/fresh.tsv"
"${build[@]}" rustc "${flags[@]}" -C opt-level=1 --test main.rs -o "$tmp/tests"
"${build[@]}" "$tmp/tests" --test-threads=1
if [[ ${1:-} == --test ]]; then exit 0; fi
"${build[@]}" rustc "${flags[@]}" -C opt-level=3 main.rs -o "$tmp/panel"
"${run[@]}" "$tmp/panel" >"$tmp/results.tsv" 2>"$tmp/counts" || {
    tail -12 "$tmp/counts" | cut -c1-180 >&2
    exit 1
}
files=(results.tsv)
for panel in old held fresh; do
    awk -F'\t' -v src="$panel" 'NR==1 || $1==src' "$tmp/counts" >"$tmp/$panel-stages.tsv"
    files+=("$panel-stages.tsv")
done
case "${1:-}" in
    --record)
        for file in "${files[@]}"; do test ! -e "$file"; done
        for file in "${files[@]}"; do cp "$tmp/$file" "$file"; done ;;
    "")
        for file in "${files[@]}"; do cmp "$tmp/$file" "$file"; done ;;
    *) echo 'Usage: ./verify.sh [--test | --record]' >&2; exit 2 ;;
esac
echo 'All arithmetic, coefficient and evaluation checks passed.'
