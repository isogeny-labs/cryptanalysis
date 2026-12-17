#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
test "$(cat lean-toolchain)" = leanprover/lean4:v4.35.0
lean --version | grep -F 'commit eb6cafb7290e8bd5f2937522d8d804f58f02bafc'
tmp=$(mktemp -d)
trap 'rm -f "$tmp/Fields.olean" "$tmp/axioms.txt"; rmdir "$tmp"' EXIT
lean -DwarningAsError=true -o "$tmp/Fields.olean" Fields.lean | tee "$tmp/axioms.txt"
diff -u fields-axioms.txt "$tmp/axioms.txt"
LEAN_PATH="$tmp" leanchecker --fresh -v Fields
