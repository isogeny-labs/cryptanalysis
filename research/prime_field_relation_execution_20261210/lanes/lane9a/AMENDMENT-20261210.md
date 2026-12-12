# Pre-outcome amendment A1: Rust plumbing only

Date: 2026-12-10. This amendment is written after the first build and before any
`results.json` or other outcome row existed.

The frozen command `CARGO_TARGET_DIR=/tmp/opencode/lane9a-target cargo build
--release --manifest-path
research/prime_field_relation_search_20261210/lanes/lane9a/Cargo.toml` failed
with exit code 101. The lane crate did not compile; the suite and dependencies
compiled. Retained compiler diagnostics:

```text
error[E0599]: no method named `mod_floor` found for reference `&BigInt`
help: trait `Integer` which provides `mod_floor` is implemented but not in scope

error[E0369]: cannot add `&[u8; 1]` to `Vec<u8>`
note: `Vec<u8>` does not implement `std::ops::Add<&[u8; 1]>`

warning: unused import: `Value`
```

A1 adds the existing `num-integer` dependency and imports its `Integer` trait,
removes the unused `serde_json::Value` import, and replaces vector addition with
`push(b'\n')`. No curve, point, prime-selection rule, relation limit, prediction,
classification rule, control, or output semantics changes. `FREEZE.json` is
re-hashed for the two changed source files and names this amendment. The failed
build remains part of the evidence; it is not a mathematical negative result.
