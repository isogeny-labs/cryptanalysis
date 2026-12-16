#!/usr/bin/env bash
# Run from suite/ after building both the example and the chosen checker.
set -euo pipefail
checker=${1:?supply the path to the host or CUDA checker}
generator=${2:-target/release/examples/net_131}
for curve in ECC2K-130 ECC2-130 ECCp-130; do
    "$generator" "$curve" | "$checker"
done

expect_status() {
    local expected=$1 actual=0
    printf '%s\n' "$2" | "$checker" || actual=$?
    if [[ $actual != "$expected" ]]; then
        echo "Expected status $expected, received $actual for $2" >&2
        exit 1
    fi
}

# One-row launches exercise the partial final block and both input aliases.
expect_status 0 'ECC2-130 1 1 1 1 -128 127 10 10'
expect_status 0 'ECCp-130 1 1 1 1 127 -128 10 10'
echo 'Checking expected failures (mismatch, invalid encoding and framing)' >&2
expect_status 1 'ECC2K-130 1 1 1 1 1 0 1 0'
expect_status 1 'ECCp-130 1 0 1 1 1 0 0 0'
expect_status 2 'ECC2K-130 1 800000000000000000000000000000000 1 1 1 0 1 invalid'
expect_status 2 'ECCp-131 1 1 1 1 1 0 48e1d43f293469e33194c43186b3abc0b 0'
expect_status 2 'ECC2-131 1 1 1 1 128 0 1 1'
expect_status 2 'ECC2K-130 1 1 1 1 1 0 1'
expect_status 2 'ECC2-131 1 1 1 1 0 0 0 0 extra'
expect_status 2 'ECC2K-131 1 1 1 1 0 0 0 0'
echo "All checks passed for $checker"
