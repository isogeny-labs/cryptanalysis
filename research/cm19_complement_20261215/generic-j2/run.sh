#!/bin/bash
set -eu
out=/workspace/scratch/cm19-j2
deps=/workspace/scratch/cm19-target/release/deps
run_capture() {
    local label=$1
    shift
    local code=0
    "$@" >"$out/$label.stdout" 2>"$out/$label.stderr" || code=$?
    echo "$code" >"$out/$label.status"
    return "$code"
}
sha256sum -c "$out/inputs.sha256"
run_capture compile rustc --edition=2021 --test -O -D warnings suite/tests/cm19_certificates.rs -L dependency="$deps" --extern serde_json="$deps/libserde_json-018262d725dcdb3d.rlib" -o "$out/test-j2"
sha256sum "$out/test-j2" >"$out/elf.sha256"
run_capture tests timeout 120s prlimit --as=2147483648:2147483648 -- "$out/test-j2" --exact symbolic::cm19_generic_graph_certificate --test-threads=1 --nocapture
sha256sum -c "$out/elf.sha256" -c "$out/inputs.sha256"
