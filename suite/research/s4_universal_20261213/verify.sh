#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
sha256sum -c inputs.sha256
tmp=$(mktemp -d)
trap 'rm -f "$tmp"/{check,output,axioms} "$tmp"/s4_menu_20261213/{main.rs,panel.csv} "$tmp"/run/{main.rs,menu.csv}; rmdir "$tmp"/{run,s4_menu_20261213} "$tmp"' EXIT
mkdir "$tmp"/{run,s4_menu_20261213}
cp main.rs "$tmp/run/"
cp ../s4_menu_20261213/main.rs "$tmp/s4_menu_20261213/"
xz -dc ../s4_graph_20261213/results.csv.xz >"$tmp/s4_menu_20261213/panel.csv"
xz -dc ../s4_menu_20261213/results.csv.xz >"$tmp/run/menu.csv"
exp build -- lean Universal.lean >"$tmp/axioms"
diff -u lean-axioms.txt "$tmp/axioms"
exp build -- rustc --edition=2021 -C opt-level=1 -C overflow-checks=yes --test "$tmp/run/main.rs" -o "$tmp/check"
exp compute -- "$tmp/check" --exact universal --nocapture | tee "$tmp/output"
grep -E '^mask,|^[0-9]+,' "$tmp/output" | diff -u <(xz -dc results.csv.xz) -
grep -E '^(MISS|WIN|REJECT|TOTAL) ' "$tmp/output" | diff -u <(xz -dc search.txt.xz) -
