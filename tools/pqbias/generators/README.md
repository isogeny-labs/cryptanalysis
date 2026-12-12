# Generator contract

Each library under test has a directory `generators/<name>/` with an
executable `run.sh`. `pqbias` discovers every `generators/*/run.sh` and calls
it with one of three subcommands. `run.sh` builds its program on first use
(into a `build/` or `target/` directory inside its own folder, which is
git-ignored), then runs it. If the library or toolchain is missing it exits
non-zero with a one-line reason on stderr, and `pqbias` skips that source.

Parameter sets are named `ML-KEM-512`, `ML-KEM-768`, `ML-KEM-1024`,
`ML-DSA-44`, `ML-DSA-65`, `ML-DSA-87`. An unsupported set exits non-zero.

## `run.sh info`

One JSON object on stdout:

```json
{"source": "aws-lc-rs-1.19.0", "algs": ["ML-KEM-768", "ML-DSA-65"]}
```

`source` names the library and its exact version.

## `run.sh gen <ALG> <N>`

N lines of JSON on stdout, one fresh key pair each. All byte fields are
lowercase hex.

```json
{"source": "...", "alg": "ML-DSA-65", "pk": "...", "priv": "...", "msg": "...", "sig": "..."}
```

- `pk`: the raw public key (FIPS 203 `ek` or FIPS 204 `pk`), with no SPKI wrapper.
- `priv`: what the library's **default** private-key export produces. PKCS#8
  DER if the library has a PKCS#8 export; otherwise the bytes of its native
  export call (seed or expanded key). Do not convert between forms.
- `msg`, `sig` (ML-DSA only): 32 random bytes and the signature from the
  library's **default** signing call: no explicit "deterministic" or
  "hedged" option unless the API forces a choice, pure ML-DSA (no pre-hash),
  empty context string.

Use the library's default key generation entry point and its own RNG.

## `run.sh probe <ALG>`

Reads probe cases as JSON lines on stdin and answers each on stdout:

```json
{"id": "k2", "op": "encap", "pk": "..."}
{"id": "d2", "op": "verify", "pk": "...", "msg": "...", "sig": "..."}
{"id": "p3", "op": "import_priv", "priv": "..."}
{"id": "k4", "op": "import_pub", "pk": "..."}
```

```json
{"source": "...", "alg": "ML-KEM-768", "id": "k2", "result": "accept"}
```

| op | meaning | `accept` when |
|---|---|---|
| `import_pub` | parse the raw public key with the library's import call | import succeeds |
| `encap` | import the raw public key and encapsulate to it (ML-KEM) | a ciphertext is produced |
| `verify` | verify `sig` over `msg`, pure ML-DSA, empty context | verification succeeds |
| `import_priv` | import `priv` with the library's private-key import. A DER SEQUENCE goes to the PKCS#8 import; other bytes go to the native raw import whose length matches (seed or expanded key) | import succeeds |

`result` is `accept`, `reject` (the library returned an error or raised), or
`unsupported` (the public API has no such operation, or no import for that
form). Never crash on a malformed case: answer `reject`. Answer cases in
input order, one output line per input line.
