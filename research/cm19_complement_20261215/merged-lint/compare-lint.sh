#!/usr/bin/env bash
# Both complete stderr files are retained. Initial dependency progress and
# checkout roots differ. Compare the entire error sequence without editing it.
set -euo pipefail
cd "$(dirname "$0")"
for path in stable-base stable-head; do
    test "$(cat "$path/clippy.status")" = 101
    grep -q '^error:' "$path/clippy.stderr"
    sed -n '/^error:/,$p' "$path/clippy.stderr" | sha256sum
done
cmp stable-base/clippy.argv stable-head/clippy.argv
cmp stable-base/rustc.txt stable-head/rustc.txt
cmp <(sed -n '/^error:/,$p' stable-base/clippy.stderr) \
    <(sed -n '/^error:/,$p' stable-head/clippy.stderr)
