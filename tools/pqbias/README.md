# pqbias

Source attribution for ML-KEM (FIPS 203) and ML-DSA (FIPS 204) keys and
signatures, modelled on [RSABias](https://github.com/crocs-muni/RSABias).

RSABias answers "which library made this RSA key?" by measuring biases that
each library's prime-generation code leaves in the public modulus. pqbias runs
the same pipeline (labelled datasets from real libraries, categorical
features, grouping of sources that cannot be told apart, naive Bayes over the
groups) on the post-quantum standards.

## What it finds [pcc:unverified]

The headline result is negative, and it is the expected one.

**Public keys carry no library fingerprint.** In ML-KEM and ML-DSA the whole
key pair is a deterministic function of a 64- or 32-byte seed, expanded with
SHAKE. There is no library-specific sampling loop whose choices reach the
public key, which is what RSA prime generation gave RSABias. Every conforming
library draws from the same distribution, and the measurements agree across
14 to 17 sources per parameter set: all sources land in one group, source
accuracy sits at chance for single keys and for batches of 50, and a random
forest on the raw key bytes does no better. Numbers are in
[results/report.md](results/report.md).

The test is not blind. A planted one-bit bias in the public seed `rho` is
separated and classified perfectly at batch size 50 (see
`test_grouping_has_power_and_respects_null`).

**What does identify a source:**

| Signal | Who can see it | Separates |
|---|---|---|
| Signature length and which verifier accepts it | anyone | CRYSTALS-Dilithium round 3 from ML-DSA |
| Private-key encoding: PKCS#8 `seed`, `expandedKey` or `both`, or a raw seed or raw expanded key | holder of the key file | 3 to 4 groups for ML-KEM, 7 for ML-DSA |
| Seed-to-key derivation: FIPS final or round 3 | holder of the seed | pre-standard Kyber/Dilithium keygen from ML-KEM/ML-DSA |
| Signing mode: deterministic or hedged | holder of the private key | RustCrypto `ml-dsa`, the only source here whose default `sign` is deterministic |
| Answers to malformed and unusual inputs (`pqbias probe`) | anyone who can call the library | 9 to 12 groups for ML-KEM, 10 for ML-DSA; see [results/probe.md](results/probe.md) |

**What the probe found.** Every library rejects the four malformed-signature
cases, so ML-DSA verification gives no fingerprint; the split comes from
which private-key encodings a library imports and which redundant fields it
cross-checks. Two sources encapsulate to an ML-KEM public key whose
coefficients are not reduced mod q, which FIPS 203 requires an implementation
to reject: PQClean through the `pqcrypto-mlkem` crate, and libgcrypt 1.12.4
through `gcry_kem_encap`. That is a statement about the call path each driver
uses, not a claim that no checked path exists in those libraries.

**The application can change the answer.** Node's `crypto` runs on OpenSSL
4.1.0 and exports seed-only PKCS#8, while the OpenSSL command line exports
the `both` form. The private view attributes a key to the exporting
application's choice, not to the arithmetic underneath.

**What stays invisible:** a round-3 Kyber public key, or its expanded private
key, is byte-for-byte a valid ML-KEM key. Without the seed nothing tells them
apart. Two OpenSSL versions are indistinguishable in every view, as are any
two libraries that share an export format, a signing default and the same
import behaviour.

## Use

From `tools/pqbias/`:

```bash
uv venv && uv pip install -e '.[dev]'
```

Attribute a key with the bundled model:

```bash
pqbias classify --private key.pem
```

```bash
pqbias classify --public pub.pem --sig sig.bin --msg msg.bin
```

Build your own datasets and model from the libraries on your machine:

```bash
pqbias gen --alg ML-DSA-65 -n 500 --out data/ML-DSA-65.jsonl
```

```bash
pqbias evaluate data/*.jsonl --report results/report.md --model models/default.json
```

Send malformed and unusual inputs to every library and group the answers:

```bash
pqbias probe --report results/probe.md --json results/probe.json
```

Check a population of keys for duplicates, shared public seeds and
non-conforming records (the analogue of a batch-GCD sweep):

```bash
pqbias audit data/ML-KEM-768.jsonl
```

## Sources

`pqbias gen` and `pqbias probe` use whatever they find, each through its
default keygen, default private-key export and default signing call:

- built in: the OpenSSL CLI (every distinct version on the machine that
  supports ML-KEM), pyca/cryptography, and kyber-py / dilithium-py in FIPS
  mode and in round-3 mode (a known pre-standard source)
- one driver per directory under `generators/`, each following the contract
  in [generators/README.md](generators/README.md): the Go standard library,
  RustCrypto, AWS-LC, BoringSSL, libcrux, the `fips203`/`fips204` crates,
  PQClean, liboqs, noble, Node's `crypto`, wolfSSL and libgcrypt

A driver whose toolchain or library is missing is skipped. To add a library,
add a directory with a `run.sh` that implements the contract.

## Method

1. **Features.** All categorical. Public: validity of the encoding, small
   masks of `rho` and of the first and last `t` coefficients, a bucketed
   coefficient mean; for signatures the length, which verifier accepts, and
   masks of `c~`, `z` and the hint weight. Private: container, encoding
   choice, PKCS#8 details, internal consistency, seed derivation, signing mode.
2. **Grouping.** For each pair of sources, a chi-square homogeneity test per
   feature, Bonferroni-corrected over features and pairs, alpha 0.01. Groups
   are the connected components of "not distinguishable".
3. **Classifier.** Naive Bayes with Laplace smoothing over groups, trained on
   half the data and scored on the other half at batch sizes 1, 10 and 50.
4. **Controls.** Chi-square of `rho` bytes against uniform per source, and a
   200-tree random forest on raw public-key bytes with 5-fold cross-validation.

## Limits

- The model knows only the libraries and versions present when it was built.
  Group labels are lower bounds: a library not in the dataset may share a group.
- Private-view features describe defaults. An application can re-encode a key
  or ask for deterministic signing, and the attribution follows the
  application's choice.
- A signature that fails the pure, empty-context verifier is reported as
  `fail`. It may be a valid HashML-DSA or non-empty-context signature.
- `pqbias probe` needs a library you can call. It says nothing about a key
  or signature found in the wild.
- No side channels.

## Evidence for the bundled reports

`results/report.md`, `results/probe.md`, `results/probe.json` and
`models/default.json` come from one run on 2026-12-11 (UTC) on macOS arm64,
500 keys per source and parameter set. Sources: OpenSSL 4.1.0 and 3.6.5,
pyca/cryptography 51.0.1, Go 1.27.4, RustCrypto `ml-kem` 0.3.7 and `ml-dsa`
0.1.3, aws-lc-rs 1.19.0, BoringSSL through `boring` 5.6.1, libcrux 0.0.13,
`fips203`/`fips204` 0.5.0, PQClean through `pqcrypto-mlkem` 0.1.1 and
`pqcrypto-mldsa` 0.1.2, liboqs 0.13.0, noble-post-quantum 0.8.0, Node
v26.13.0, wolfSSL 5.9.4, libgcrypt 1.12.4, kyber-py 1.2.0 and dilithium-py
1.5.1.

Gaps:

- Bouncy Castle has no driver. Fetching its jar was refused in the session
  that built the others.
- libgcrypt 1.12.4 is ML-KEM only here. Its ML-DSA cannot sign or verify
  with an empty context, so it cannot produce a pure FIPS 204 signature.
- BoringSSL, Go and pyca/cryptography do not offer ML-KEM-512.
- libcrux's ML-DSA API takes the signing randomness from the caller. The
  driver passes fresh operating-system randomness, so "hedged" there is the
  driver's choice.

One of the 96 per-source uniformity tests on `rho` came out at p = 0.001
(BoringSSL, ML-KEM-768), which is about what 96 tests produce by chance. A
rerun on 4000 fresh BoringSSL keys gave p = 0.395.

The datasets hold throwaway private keys, total 503 MB, and are not in Git or
the artifact store. Their SHA-256 digests:

| file | sha256 |
|---|---|
| `ML-DSA-44.jsonl` | `abe501cad0345f53609fe4ecc705996fd767a0614da0d1bdc8ac048a6831fd5d` |
| `ML-DSA-65.jsonl` | `a1f5cd3e44479a24b499e4d717ad0404279437663e24b25f955ede13840a1dbe` |
| `ML-DSA-87.jsonl` | `7a67fbd80569bc0839e7b373df651fa9ca92994b469c90f06330c9b5f063984d` |
| `ML-KEM-1024.jsonl` | `c15817a81e61f1a7c204f31fd70341c14221779e8e6b6b808431890c3d8c9eb0` |
| `ML-KEM-512.jsonl` | `93e12f4f530aa3f1990b1c88afd7752b4a401e707a4670e45923d42d392f3162` |
| `ML-KEM-768.jsonl` | `1b527d9a80bd92d5ce0720c5694e3f8fb53a32b6cb077b9f51ab67b50541eb20` |

The libraries draw from the operating system's entropy source and take no
seed, so a rerun gives fresh keys and the same conclusions, not the same
bytes. The train/test split and the random forest use fixed seed 1. The probe
is deterministic: every case is built from one fixed reference key.
