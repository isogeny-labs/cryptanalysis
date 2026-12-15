#!/bin/sh
set -eu
mkdir "$1"
for source in preparation.tex report.tex run-*/*.tex; do
    name=$(basename "$source" .tex)
    for pass in 1 2; do
        pdflatex -halt-on-error -interaction=nonstopmode -output-directory="$1" "$source" > "$1/$name-$pass.txt"
    done
    if grep -E 'Overfull|Missing character|undefined references' "$1/$name.log"; then exit 1; fi
    final="${source%.tex}.pdf"
    gs -q -dBATCH -dNOPAUSE -sDEVICE=pdfwrite -dCompatibilityLevel=1.6 \
        -dSubsetFonts=true -dCompressFonts=true -sOutputFile="$final" "$1/$name.pdf"
    test "$(wc -c < "$final")" -le 65536
    pdfinfo -url "$1/$name.pdf" > "$1/$name-before.urls"
    pdfinfo -url "$final" > "$1/$name-after.urls"
    cmp "$1/$name-before.urls" "$1/$name-after.urls"
    pdftoppm -scale-to 1100 -png "$final" "$1/$name"
done
