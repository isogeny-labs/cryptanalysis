# Unified differential and linear cryptanalysis for hash functions

This note documents the revamp of the suite's hash differential/linear
analysis. The code lives in
`suite/src/cryptanalysis/sym_techniques/hash/diff_linear/`, the CLI entry
point is `ca-suite hash-diff-linear` (also reachable as
`crax hash-diff-linear`), and `sym_ir::primitives::md4_compress` adds MD4 as a
structural target alongside the existing MD5, SHA-1, SHA-256, SHA-512,
BLAKE2s and BLAKE2b compression descriptions.

## What was fragmented before

* **Differential:** SHA-256/SHA-512 characteristic search, local collisions,
  structured SAT SFS and Keccak trails existed, but MD4 had no IR
  description or differential propagation path; MD5 and SHA-1 had standalone
  scripts (`md5_chosen_prefix`, `sha1_differential`, `md5_differential`) with
  no common generalized-condition engine; the generic `hash-auto` differential
  measurement was a byte-match heuristic.
* **Linear:** block-cipher trail search (`trails/linear.rs`),
  zero-correlation, and exact addition correlation / differential-linear
  sampling (`arx/diff_linear.rs`) existed, but there was no linear trail
  engine for hash compression functions.
* **Coverage:** only SHA-2/Keccak had structural hash code; no unified report
  covered all unkeyed hash adapters.

## Architecture

`hash/diff_linear/` has four parts:

| file | role |
|---|---|
| `circuit.rs` | `HashCircuit::compile` turns a reduced or full ARX compression `Primitive` (rounds, `Independent`/`Nonlinear` key schedule, feed-forward) into a word-level SSA gate DAG (`Const`, `Xor`, `And`, `Add`, `Rotl`, `Shr`). `fix_block` marks the chaining value as fixed constants and runs constant propagation through the DAG. |
| `differential.rs` | Generalized-condition (`GcWord`) forward propagation gate by gate (`gc_xor`, `gc_and`, `gc_add`, rotations/shifts), contradiction detection, output condition summaries, single-bit difference scans (key side at the standard IV; block side as an equal unknown chaining value), and concrete-pair containment checks. |
| `linear.rs` | Backward linear-mask trail search from output block masks through the gate DAG. Linear gates and constants propagate masks deterministically (constant masks become sign bits); modular addition branches over candidate input-mask pairs scored by the exact carry-transducer correlation `lin_corr_add_words(w,u,v,t)` and `lin_corr_add_const(w,u,v,c)` up to 64-bit words; AND branches per active bit with correlation `±1/2` per active bit. A bounded beam keeps the best partial states. |
| `empirical.rs` | Circuit-level sampled differential bit probabilities and parity correlation (random or fixed-IV block), plus bit-level full-hash differential and linear-parity scans over every unkeyed `HashFunction` adapter with fresh-sample confirmations for selected top candidates. |

`--rounds` counts IR rounds (one ARX step for MD4/MD5/SHA-1/SHA-2, so
`--rounds 4` is four steps of the 48/64/80-step compression functions; BLAKE2
rounds are full rounds of 10/12).

`mod.rs` wires the unified serializable `HashAnalysisReport`,
`DiffLinearOptions`, dispatch by normalized hash name, Markdown/JSON
rendering, and the `hash-diff-linear` command. Keccak/SHA-3 reports use the
existing `keccak_trails` two-round kernel differential summary (3200
one-orbital `a_1` states) plus the full-hash empirical scans.

## Coverage matrix

| hash family | structural differential | structural linear | full-hash empirical |
|---|---|---|---|
| MD4, MD5, SHA-1, SHA-256, SHA-512, BLAKE2s, BLAKE2b | generalized conditions on the ARX circuit (fixed IV for canonical/key-side scans) | mask trails on the fixed-IV circuit with exact addition correlation | bit differential + parity scan |
| SHA-3-224/256/384/512 (Keccak-f[1600]) | `keccak_trails` two-round kernel summary | existing `trails::linear` engine is separate; not part of this ARX report | bit differential + parity scan |
| SHA-224/384, SHA-512/224/256, BLAKE3, Skein-256/512/1024, SM3, RIPEMD-160, Streebog-256/512, Whirlpool, Tiger/Tiger2, SHAKE128/256, cSHAKE128/256 | empirical only in this report | empirical parity scan | bit differential + parity scan |

`unkeyed_hash_by_name` in `hash_attacks.rs` exposes the same 30 unkeyed hash
adapters used by `hash-auto` to the empirical layer.

## Command

```sh
# reduced-step structural report + full-hash empirical scan
ca-suite hash-diff-linear --hash md5 --rounds 4
ca-suite hash-diff-linear --hash sha256 --rounds 16 --scan-output-bits 4
# full compression function (`--rounds 0` means all IR rounds)
ca-suite hash-diff-linear --hash md4 --rounds 0
# JSON report
ca-suite hash-diff-linear --hash sha3-256 --json
# empirical-only hash
ca-suite hash-diff-linear --hash ripemd160
# same command through the unified CLI
crax hash-diff-linear --hash md5 --rounds 4
```

Flags control the structural empirical samples (`--samples`, `--seed`),
linear beam width (`--beam-width`), differential scan width
(`--scan-input-bits`), linear output masks scanned (`--scan-output-bits`),
and the full-hash empirical scan (`--hash-message-bytes`,
`--hash-empirical-samples`, `--hash-confirm-samples`, `--hash-input-bits`).
The default is a fast reduced-step report (4 rounds, 2 output-bit masks); the
report records every option's effective sample counts and search counters.

## Controls and tests

The new tests in `hash/diff_linear/tests.rs` and
`sym_ir/primitives/md4_compress.rs` cover:

* MD4 IR primitive: RFC 1320 KATs, 1000 random full compressions and every
  reduced step count `1..=48` against the reference implementation.
* Circuit fidelity: all seven ARX hash prefix circuits reproduce
  `sym_ir::eval` on random inputs; GC propagation from exact pairs and from
  XOR differences contains the actual output pairs for every family.
* MD5 Wang published pair (block 0 intermediate IHV difference and block 1
  equal output) is evaluated by the circuit and accepted by the GC
  propagation.
* Exact correlation: `lin_corr_add_words` and `lin_corr_add_const` checked
  against exhaustive enumeration for widths `1..=6`, against the existing
  `arx::diff_linear::lin_corr_add`, and exact 64-bit identity cases.
* Toy ARX zero-weight trails (XOR, rotation mask direction, addition LSB
  parity, AddConst sign, AND weight) and a fixed-IV constant-absorption test.
* The 4-step MD5 linear relation: output bit 0 vs message word 0 bit 25,
  found by the trail search with weight ~1.263, predicted correlation ~0.4166,
  and matched by 16,384 fixed-IV empirical samples within 3 standard errors.
* Registry coverage: all 30 unkeyed hash names construct and digest, and
  `analyze_hash` succeeds for every name with a tiny budget (including all
  three coverage classes).

Nothing here claims a full-round collision, key recovery or a security
result. The structural sections are reduced-round models unless
`--rounds 0` is used; GC propagation is sound but not complete; linear trail
weights are piling-up estimates with a candidate-limited mask pool; empirical
scans select on noise and report fresh confirmations for their top candidates.
