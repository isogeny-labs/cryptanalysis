# F5 plane-quartic Picard transfer custody

This directory mirrors the four deterministic F5 records produced by
`isogeny-labs/crypto@7050a0c72d49c900ca04cabe79bb08d0f4042931` for the
degree-two map

```text
C: V^4 = X^3 Z + Z^4  -->  E: y^2 = x^3 + 1
                 (x,v) |-> (x,v^2).
```

The target bindings are `EC1P3Cfphe20cb33f3186` and
`ICV1:fp-5:0:6:0:unk:unk:r:0388b21e05d1`. The canonical compact-JSON digest
of the result is
`59402cba0714679ee82ba9b5759bfab1524b36cedbbb67f0a716cf641e52afc6`.

## Run the custody checker

From the repository root:

```sh
python3 experiments/plane-quartic-picard-transfer/check_fixture_custody.py
python3 experiments/plane-quartic-picard-transfer/check_fixture_custody.py --self-test --json
cargo +1.87.0 clippy \
  --manifest-path experiments/plane-quartic-picard-transfer/module-harness/Cargo.toml \
  --lib -- -D warnings
```

The first command requires the exact fixture bytes and selected semantic
bindings. The second also requires byte drift, duplicate JSON keys, map, curve
identity, infinity, unsupported-status, source-digest, verification-digest,
certificate-overclaim, conditionally disabled module, and path-redirected
module mutations to fail closed.
The small Cargo harness imports the exact mirrored files and lints only that
surface at Rust 1.87. Whole-suite Clippy is not used as a proxy because the
unrelated main-branch files carry strict-Clippy debt; the workflow separately
compiles the real suite and requires exactly 14 Picard and 10 transfer tests
before running both focused test sets under pinned Rust 1.98.

## Exact fixture custody

| File | Raw SHA-256 |
|---|---|
| `fixtures/f5-sweep-request.json` | `cb44477e474a07d4ad682829a2da85cff89b9af004dc4f77419d3c7c2c83d44c` |
| `fixtures/f5-sweep-result.json` | `93650a2ea8329cb9ea099d0358165bcffb7253248f740eb39114b6fe833800ed` |
| `fixtures/f5-sweep-verification.json` | `152c3282d2972217e5b19383a27cd91cb2a0fece4e212232b1007afa32da8401` |
| `fixtures/identity-certificate.json` | `227d6352a9ad1f938e9a3976d78bb7e1b4a2b51a2054fc479d73403ce0f3ffc3` |

The checker also binds the mirrored Rust sources and their compile-time test
fixtures:

| Repository path | Required SHA-256 |
|---|---|
| `suite/src/cryptanalysis/plane_quartic_pic.rs` | `8dedccaa260bcc6304a469c0d89b93d2650a443b5463c2912d896c3ed628c0b9` |
| `suite/src/cryptanalysis/plane_quartic_transfer.rs` | `875b88dc6b29b6e21a0cfae04d016d4f1ab3fa0ee56d671db160825a5a0339a7` |
| `suite/research/ghs_cubic_genus3_build_20261012/results/run-20261013T0320Z.jsonl` | `d66aa9a65b87969fb289272724792dac47c8f500d3d96c79474c3fa6a06998a9` |
| `suite/research/quartic_pic_canonical_20261018/results/v4_dump_q5.jsonl` | `be21ac07f7c5372b0ccb184df8a7fbced64d61791330e74db7eae9325c059344` |
| `suite/research/quartic_pic_canonical_20261018/results/v4_dump_q7.jsonl` | `3f3367ccc9eb63bc0cda0758ab640bbad2755bb32b5109dee67a843a8aba31f5` |
| `suite/research/quartic_pic_canonical_20261018/results/v4_dump_q11.jsonl` | `ea6f7e8df29940a1e30d32968f70adaadd2fdbb8d7dc65bf29bcdf509e617b9a` |

For separation from the historical norm-projection experiment, the checker
also pins the unchanged files
`suite/src/cryptanalysis/bielliptic_quartic.rs` at
`5deecdb536ea3dc359f92e952c1661d1bc020ff6da473db3b82f30052dccaf23`
and `suite/src/bin/quartic_ic.rs` at
`0f71936014b3ff54dacc9dc6b642c88bea60b70a658f6e42c467aab73f11a069`.
That historical lane certifies line sections and performs linear algebra only
after elliptic norm projection; its passing tests do not establish canonical
plane-quartic Picard arithmetic or arbitrary divisor-class transfer.

## Evidence boundary

This is exact same-implementation custody. It is not an independent
plane-quartic divisor-map oracle. The identity certificate retains
`proof: null` and records 32 seeded evaluations; the checker validates its
custody and boundary but does not promote it to a formal proof. The retained
push-pull composition is provenance replay, not arbitrary-support decoding.
This focused mirror does not import crypto's full registry-backed
`curve-transfer-sweep` binary or its standalone package.
The raw public `PicClass` enum assumes values came from the backend and does
not expose an all-input validator for caller-forged conic matrices or
off-curve exceptional points; `TransferClass` prevents that forgery by keeping
its fields private.
Nothing here establishes characteristic-two or extension-field support,
family-wide subgroup preservation, cryptanalytic advantage, a complete
Jacobian index-calculus solver, or nonexistence after a bounded failed search.
