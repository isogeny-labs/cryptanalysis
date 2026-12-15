#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
tmp=$(mktemp -d)
trap 'find "$tmp" -depth -delete' EXIT
python3 -B -c 'import search,sys; search.write(sys.argv[1],57,[])' "$tmp/cover.cnf"
(cd "$tmp";sha256sum cover.cnf)
cadical -q "$tmp/cover.cnf" "$tmp/proof" || test $? = 20
drat-trim "$tmp/cover.cnf" "$tmp/proof" >"$tmp/audit"
tr '\r' '\n' <"$tmp/audit" |grep '^s VERIFIED'
