#!/usr/bin/env bash
# Reproduce the report in reverse chronological order, without editing the archive.
set -euo pipefail
cd "$(dirname "$0")"
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
parts=()
for n in {12..02}; do
    pdflatex -no-shell-escape -halt-on-error -interaction=batchmode -output-directory="$tmp" "notes/cycle$n.tex" || {
        tail -30 "$tmp/cycle$n.log"
        exit 1
    }
    parts+=("$tmp/cycle$n.pdf")
done
pdfunite "${parts[@]}" "$tmp/rebuilt.pdf"
pdftotext -layout consolidated.pdf "$tmp/reference.txt"
pdftotext -layout "$tmp/rebuilt.pdf" "$tmp/rebuilt.txt"
diff -u "$tmp/reference.txt" "$tmp/rebuilt.txt"
echo 'Rebuilt PDF matches the extracted report text.'
