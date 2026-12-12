# Protocol — native wave-3 representation follow-ups

**Status:** prospective protocol, no outcomes. [pcc:unverified]

## 1. Questions and falsifiers

### B11-CERT — UNSAT/DRAT receipts

**Question:** can matched RCB and Jacobian encodings produce independently checkable UNSAT certificates for `exclude_k`, while their SAT controls still recover scalars that pass the coordinate gate?

- **Success:** every preregistered `exclude_k` instance is UNSAT and its DRAT proof is accepted by `drat-trim`; every positive SAT control passes the appropriate coordinate-only gate; proof, core, command, and hash receipts are retained.
- **Falsification:** any false UNSAT, rejected proof, model that fails its gate, or missing/corrupt proof artifact.
- **Scope:** certification of the exact toy encodings, not a solve-time or cryptographic-scale claim.

### B11-VHARD — diagnose before optimizing

**Question:** is the historical single-scalar RCB `vhard` timeout explained primarily by clause size, propagation/search behavior, solver choice, or seed sensitivity?

- **Success:** a complete matched matrix records clauses, conflicts, decisions, propagations, memory, SAT/UNSAT/timeout, and correctness for RCB and Jacobian on the same `vhard` input. A candidate `madd`/window arm is admitted only after this baseline diagnosis and must preserve all coordinate gates and structural counts.
- **Falsification of a proposed fix:** no robust within-instance improvement over the frozen RCB baseline, any wrong answer, or an improvement that depends on changing the instance/resource boundary. [pcc:unverified]
- **Scope:** solver-stage diagnosis. No end-to-end ECDLP or matched-rho speedup is inferred.

### B12-MULT — valid-domain multiplicative ladder

**Question:** does LadderPrime Theorem 4 eq. 7 reduce encoding cost on nonzero-x base points while preserving the complete scalar census?

- **Success:** zero mismatches for every scalar on the valid-domain fixtures, explicit rejection/failure on the x=0 negative control, and a measured structural reduction against additive eq. 6 on identical inputs. CNF is measured only if the word-level structure improves. [pcc:unverified]
- **Falsification:** any valid-domain mismatch, any attempt to claim the x=0 case as supported, or a word-level reduction that disappears or reverses under the matched CNF encoder.
- **Scope:** representation/encoding cost only; x-only solutions remain `{d,r-d}` and are never relabeled as exact full-point recovery.

## 2. Frozen public fixtures

No new curve or target generation is required.

| use | p | a | b | base P | order r | public Q | scalar purpose |
|---|---:|---:|---:|---|---:|---|---|---|
| B12 valid domain | 97 | 73 | 68 | (4,6) | 48 | derived evaluator-side only | nonzero x; even-order control |
| B12 valid domain / B11-CERT easy | 251 | 177 | 162 | (21,29) | 79 | (3,59) | nonzero x; `d=40`, `exclude_k=41` |
| B11-CERT small | 509 | 446 | 410 | (242,299) | 179 | (321,19) | `d=22`, `exclude_k=23` |
| B11-VHARD | 8191 | 7950 | 5470 | (1810,2381) | 2693 | (4302,2423) | `d=2291`, `exclude_k=2292` |
| B12 negative domain | 101 | 94 | 68 | (0,13) | 31 | (71,12) | x=0; multiplicative form must not be claimed valid |

The D-bench source manifest is pinned in crypto's historical study at `research/ecdlp_sat_smt_wave3_20261210/sources/bench/manifest.json`, SHA-256 `500b1c0663ba64fd45c9bef7eebd68d487a94fb9db1036cfba5d7527b524ab01`. The p=97/p=101 fixtures are pinned by the frozen historical source `bcommon.py`, SHA-256 `01946bbbce3614de26d2ce1f1d67fa3b948f1e0b500c13c74fe9547ca50eaf90`.

Known `d` values above are evaluator-side fixture witnesses, never solver inputs. Solvers receive only curve parameters, public base/target coordinates, scalar width, and explicit `exclude_k` where applicable. Full-point verification is `[k]P == Q`; x-only verification is `x([k]P) == Q.x` with the on-curve predicate.

## 3. Existing native capabilities and missing implementation

- Reuse the RCB formula semantics in `suite/examples/p256_isogeny_native_bench.rs` for native reference parity.
- Reuse the model-existence and matched-instance controls documented in `experiments/curve-representation-controlled-20261118/`; do not reuse its Python/SymPy execution path for new measurements.
- `suite/` search found no LadderPrime encoder or DRAT-producing CNF encoder. The implementation task is a new `suite/src/cryptanalysis/representation_sat.rs` with unit controls and a thin `ca-icx`/example CLI, not another Python harness.
- Use external native CaDiCaL and `drat-trim`; record exact binary versions and hashes before outcomes. CaDiCaL model extraction must use `--modelalllits=true`.

Required pre-outcome checks:

```sh
cd suite
cargo build --release --bin ca-icx
cargo test --release --lib representation_sat
cargo clippy --release --lib --bin ca-icx --test icx -- -D warnings
```

No run is authorized by this document alone. Repository checkpoint/admission, source freeze, and artifact routing must succeed first.

## 4. Experimental matrix and controls

### B11-CERT

For RCB and Jacobian independently:

1. Encode easy and small with `k = exclude_k` as the only excluded scalar; require UNSAT and emit DRAT.
2. Run `drat-trim <instance.cnf> <proof.drat>`; retain exit code, core/clause counts, proof bytes/hash, and verifier stdout/stderr.
3. Run the corresponding positive SAT instance; extract only with the corrected literal-index helper and verify coordinates.
4. Include a deliberately wrong exclusion as a negative harness control: if the excluded value is not the true scalar, the instance must not be reported as a valid UNSAT certificate.

Stop immediately on any SAT/UNSAT contradiction or model-index mismatch. Do not pool SAT and UNSAT timings.

### B11-VHARD

Stage A, baseline diagnosis:

- Arms: unchanged RCB and unchanged Jacobian on identical `vhard` CNF semantics.
- Solvers: CaDiCaL 3.1.0 and Kissat 4.0.3-2, or a dated pre-outcome amendment naming replacements.
- Three independent solver-seed replicates from `seeds.json`, shared between arms for each solver/instance/replicate.
- Primary observations: clauses, conflicts, decisions, propagations, memory, terminal status, and coordinate gate. Wall/CPU are secondary and require the repository's isolation and A/A rules.
- Preserve all timeouts at the historical 300-second cap; do not increase it selectively for RCB.

Stage B, only after Stage A:

- Candidate 1: specialized fixed-base RCB `madd` with formula-level parity checks.
- Candidate 2: windowed T-table encoder, with precomputation charged and identical scalar bound.
- Compare candidates against the frozen RCB baseline on identical inputs/seeds/resources. At least five interleaved A/B rounds are required for any wall-time statement; structural counts do not need a timing claim.

### B12-MULT

1. Transcribe additive eq. 6 and multiplicative eq. 7 in native Rust and cross-check random projective inputs against the reference semantics.
2. Exhaust every `k in [0,r]` on p=97 and p=251, including neutral points, and compare against mapped Weierstrass references.
3. Run p=101 as the negative x=0 domain control. Record failure honestly; never special-case it into an apparent pass.
4. Build matched QF_BV encoders only after the census passes. Compare DAG nodes, depth, ITE/Bool nodes, base-field operations, and coordinate gates.
5. Only if multiplicative wins structurally, generate matched CNF and compare clauses and solver outcomes with the same seed schedule and `--modelalllits=true`.

## 5. Randomness and paired execution

`seeds.json` uses policy `isogeny-labs/experiment-seeds/v1`, a 256-bit master seed, and SHA-256 domain-separated child streams. Fixtures are fixed and consume no PRNG. Solver seeds are shared between compatible A/B arms; workload identity excludes the arm. Solver PRNG implementation/version is pinned before outcomes, and any version change requires a dated pre-outcome amendment.

The manifest distinguishes:

- `B11-CERT`: deterministic certification, solver seed 1 only;
- `B11-VHARD`: three independent replicates per solver, shared by RCB/Jacobian;
- `B12-MULT`: three independent replicates per instance for any subsequent CNF timing, shared by additive/multiplicative arms.

Repeated seeds are repeatability checks, not independent samples. Retain every failure, timeout, and replay; never reroll after seeing results.

## 6. Accounting, evidence, and stop conditions

Structural counts are primary. Wall time is a secondary stage diagnostic and remains exploratory unless the repository's isolation, A/A, interleaving, and uncertainty gates are met. Do not convert these toy solver-stage ratios into an IC/rho or end-to-end claim.

For each cell retain source/binary hashes, exact command, public input hash, seed/stream IDs, raw stdout/stderr, CNF/proof hashes, terminal status, resource use, and coordinate gate. Upload raw evidence to `s3://clyde-frog/store` with the repository artifact tool and commit the generated manifest. Each rerun gets a new evidence directory; no earlier attempt is overwritten.

Stop a protocol on any wrong answer, invalid proof, missing seed/source custody, or failed coordinate gate. A timeout is censored evidence, not impossibility. If native implementation or checkpoint admission is missing, record that blocker and leave the experiment unexecuted.

## 7. Publication boundary

This PR contains only the prospective plan and visual. It adds no benchmark record, PCC claim, canonical scoreboard/leaderboard change, or new mathematical theorem. Lean formalization is not applicable to this planning-only change; any later new mathematical result needs its own proof map and feasible Lean obligations.
