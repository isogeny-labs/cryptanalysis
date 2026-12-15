# Dev-scale F_p trail propagator (Item D first step)

Source-bound external theory propagator for CaDiCaL, implementing the fixed
semantic predicate of the prime-field arity-three CDCL(T) protocol
(`../PROTOCOL.md`, hardened **draft**). This is implementation + disclosed
development-fixture validation only: **no held-out data, no exponent
estimates, no protocol freeze**.

## Provenance

- API lifecycle shell ported in pattern from the source-bound binary-field
  precedent Q1421 (`../../compact-s3-m4-20261003/q1421_work_counted/
  theory_solver.cpp`, SHA-256
  `0a0d2c673e9484f4b217917ee306e7663140e4d4618d8bb0ed8dc91947d08bc6`), per
  DEC-20261031-b51282 (crypto-autoresearcher:ledger/decisions/). The F_p
  field layer and the semantic predicate are new.
- CaDiCaL pin: **3.0.1** from `arminbiere/cadical` tag `rel-3.0.1`
  (same version as the Q1421 receipt; header SHA-256
  `b7111690c61935b9c096d3701be59b3c3d26c555eab8e070f19eb2a97dc5d38c` is
  byte-identical to the Q1421 pin). `compile_receipt.json` pins every input.
- Independent ground truth: the Rust suite module
  `suite/src/cryptanalysis/prime_fp_trail_truth.rs` (`ca-icx fp-trail-truth`)
  mirrors the landed native oracle (`../development_oracle.cpp`) without
  sharing code with it. Prior-art boundary: KB
  `source:78e48e1851f89c3ba725a5196f494134` (IDEA-20260905-24d827) — no
  internal record encodes the prime-field PDP for a SAT/SMT solver.

## Predicate bound (per PROTOCOL.md)

Disjoint abscissa windows with Sinz sequential exactly-one + at-least-one;
each summand is (window, x, rational-lift sign), sign 0 binding the smaller
square root of f(x) (oracle `point_sign` convention); unsigned range
predicates; guarded inversion (the lambda chart's `t=0` exceptional branch
is a guarded branch, never a division by zero); a rational lift exists
exactly when f(x) is a nonzero square; two chained S3 relations through the
intermediate point T = P0 + P1 (`S3(x0,x1,xT)=0`, `S3(xT,x2,xQ)=0`); final
curve membership and exact signed group replay `P0+P1+P2 == (tsgn ? -Q : Q)`.
Every emitted propagation/conflict carries a replayable Boolean explanation
clause; every theory call, field operation, explanation literal and replay
failure is counted (JSON receipt).

## Build and check

```sh
make check            # build (receipted) + exhaustive verification
make check-sanitize   # ASan/UBSan build + the same verification
```

`build_binaries.py --check` re-verifies the compile receipt against the
current files. `run_verification.py` regenerates the fixtures from the Rust
truth module (byte-compare = determinism), runs the propagator, and checks:
oracle parity on p=7; model-set agreement (target sign 0 and negated
target-sign-1 expansions) against the independent exhaustive ground truth;
explanation soundness of every emitted clause against every model expansion;
mutation controls (corrupted explanation clause, corrupted model sign,
overlapping-window fixture, out-of-range-word fixture — plus the four
instance-level mutations inside the ground-truth receipt); determinism of
two independent runs; and that the theory was actually exercised.

## Seeded development census (continuation lead 1)

`run_census.py` drives the typed-IR generator (`ca-icx fp-m3-ir census`,
module `suite/src/cryptanalysis/prime_fp_m3_ir.rs`) over the disclosed
census: three development primes x three semantic classes (planted /
natural / exact-UNSAT), two instances per cell, seed manifest recorded in
each census directory. Per instance it checks model-set agreement under both
target-sign expansions, explanation soundness, completed UNSAT enumeration,
and planted-witness membership. The protocol is a draft: no frozen protocol
hash, no held-out data; the dev seed derivation is recorded in the manifest
and replaced by the protocol-hash derivation at freeze.

## Checked UNSAT proof logs (continuation lead 1, PR #2764)

`run_proof_check.py` implements the protocol requirement that "an UNSAT row
additionally requires a proof log whose Boolean steps and admitted theory
lemmas both replay". For each UNSAT fixture the solver is run with
`--proof-log` (text DRAT via CaDiCaL 3.0.1 `trace_proof`, `binary=0`),
`--lemma-log` (structured JSONL: every emitted lemma with kind, emission
parameters and clause) and `--extended-cnf` (the exact skeleton + admitted
lemma formula solved). Then:

1. **Boolean steps**: `drat-trim` (independent verifier codebase) verifies
   the written DRAT offline against the extended CNF — "s VERIFIED", rc 0.
2. **Theory lemmas**: `ca-icx fp-m3-ir proof-replay` re-checks every lemma
   against the fixture semantics, independent of the C++ solver: a non-lift
   lemma must have a candidate with no rational lift and exactly the clause
   `[-sel(w,j)]`; a blocking lemma must record a combination where the
   predicate fails and exactly the implied blocking clause. Any corruption
   of inputs or clause is rejected (unit-tested).
3. **Mutation controls**: deleting one proof addition line makes drat-trim
   fail; flipping one clause literal makes the replay fail.

Measured drat-trim tolerance (recorded, not hidden): deletion of a
non-occurring clause and of non-core lemmas is tolerated (warning / still
VERIFIED), which is why the proof mutation control deletes an addition line
(reliably rejected) rather than flipping a deletion polarity.

Fixtures: `fixtures/fixture_p7_unsat_nonlift.txt` (x=0 has no rational lift),
`fixtures/fixture_p7_unsat_rich.txt` (all lifts present; 16 combination
lemmas from the group law), plus a census exact-UNSAT instance. Summary:
`proof_check_receipt.json`.

## Development fixtures (disclosed, not held-out)

| prime | curve | order | windows | FP2 candidates | projected models |
|------:|-------|------:|---------|---------------:|-----------------:|
| 7 | y^2=x^3+3 (landed oracle fixture) | 13 | 3,2,2 | 96 | 5 |
| 11 | y^2=x^3+x+5 | 11 | 4,4,3 | 384 | 1 |
| 61 | y^2=x^3+2 | 61 | 21,20,20 | 67200 | 131 |

Fixtures and ground truth are committed under `fixtures/` and regenerated
deterministically; the verification receipt (`verification_receipt.json`,
sanitize variant alongside) records every check.

## Still open (production scope — do not read this as done)

Per `problems/prime-field-m3-cdclt-implementation.md`: production typed
IR/generator with protocol-hash seeds, canonical backend exporters (F4,
pure CNF, QF_FF diagnostic), the checked UNSAT proof-log machinery, exact
cold/setup/online/verification stage instrumentation, frozen
analysis/power source, runtime/memory preflight and the immutable held-out
manifest. The s=15..27 continuation admission gate is untouched.
