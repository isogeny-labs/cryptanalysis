# Certicom elliptic-net normalization

This checker compares supplied rank-two net samples with a Rust reference.
It accepts the three curve names below. The Rust example also accepts the
aliases and emits the canonical name. [pcc:unverified]

| Curve | Alias | Representation |
| --- | --- | --- |
| ECC2K-130 | | Binary polynomial basis |
| ECC2-131 | ECC2-130 | Binary polynomial basis |
| ECCp-131 | ECCp-130 | Prime residue |

Binary bit i is the coefficient of z^i modulo z^131 + z^13 + z^2 + z + 1.
Convert normal-basis values before use. The prime modulus is
`0x48e1d43f293469e33194c43186b3abc0b`. The parameter sources are
[`certicom.rs`](../../src/ecc/certicom.rs) and
[the ECC2K-130 fixture](../../docs/ic/params/ecc2k130-fixed.json).
[pcc:unverified]

From `suite/`, with a CUDA toolkit targeting a Blackwell workstation GPU,
run the following commands. Select the intended GPU with
`CUDA_VISIBLE_DEVICES` on multi-GPU machines. [pcc:unverified]

```bash
set -eo pipefail
cargo test --locked --release --lib net_131
cargo build --locked --release --example net_131
nvcc -std=c++17 -arch=sm_120 cuda/net_131/check.cu -o target/net131-device
bash cuda/net_131/test.sh target/net131-device
```

For a CPU replay, build the same checker with
`c++ -O2 -std=c++17 -DNET131_HOST -x c++ cuda/net_131/check.cu -o target/net131-host`
and use `target/net131-host` in the test command. [pcc:unverified]

The header gives the curve name and decimal row count. Each row contains
`a b c m n value expected`. The anchors a, b and c are W(1,0), W(0,1)
and W(1,1). Field values are hexadecimal without a prefix. Indices are
signed decimal bytes. The expected result is `invalid` for any zero
anchor. A zero sample with valid anchors has result zero. The checker
rejects out-of-range encodings, incomplete input and trailing data.
[pcc:unverified]

The example first checks a rescaled W(2,0) from the curve's published
generator, then emits deterministic arithmetic cases. The Rust API is
`net_131::Normalizer`. It accepts supplied entries and applies the same
quadratic scaling as the GF(16) example. It does not construct a net,
check its recurrences, or use the separate GPU walker. [pcc:unverified]
