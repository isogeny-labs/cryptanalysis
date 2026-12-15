#!/usr/bin/env bash
# Run from any directory in a checkout with the pinned artifacts present.
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
root=$(cd "$here/../.." && pwd)
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
mkdir "$tmp/suite"
ln -s "$root/experiments" "$tmp/experiments"
cd "$tmp/suite"
ln -s "$root/suite/src/cryptanalysis/quartic_order.rs" .
ln -s "$root/suite/src/cryptanalysis/quartic_order" .
cp "$here/../p224_jets_20261213/replay.lock" Cargo.lock
cat >Cargo.toml <<'MANIFEST'
[package]
name="qo"
version="0.1.0"
edition="2021"
[dependencies]
num-bigint="0.4"
serde_json="1"
sha2="0.10"
[lib]
path="lib.rs"
[[bin]]
name="replay"
path="main.rs"
MANIFEST
echo 'pub mod quartic_order;' >lib.rs
cat > main.rs <<'RUST'
use qo::quartic_order::{contact, triples, jets, sign_audit, gradient};
fn main() {
    match std::env::args().nth(1).as_deref() {
        Some("contact") => contact::replay(),
        Some("triples") => triples::replay(),
        Some("jets") => jets::replay(),
        Some("sign") => sign_audit::replay(),
        Some("gradient") => gradient::replay(),
        _ => panic!("unknown step"),
    }
}
RUST
cargo test --release --locked --lib
for step in contact triples jets sign gradient; do
    case "$step" in
        contact) reference="$here/../p224_contact_20261213/expected.txt" ;;
        triples) reference="$here/../p224_quotient_20261213/triples.txt" ;;
        jets) reference="$here/../p224_jets_20261213/expected.txt" ;;
        sign) reference="$here/../p224_sign_audit/expected.txt" ;;
        gradient) reference="$here/expected.txt" ;;
    esac
    cargo run --release --locked -- "$step" >"$step.txt"
    diff -u "$reference" "$step.txt"
    echo "$step matched"
done
tail -n 2 jets.txt
