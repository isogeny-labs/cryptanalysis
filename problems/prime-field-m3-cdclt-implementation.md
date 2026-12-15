# Prime-field arity-three CDCL(T) production implementation

- **Status:** `open`, narrowed by the passing native development oracle and the dev-scale F_p trail propagator (2026-12-13)
- **Kind:** implementation, certificate and validation gap
- **Affected work:** [`experiments/prime-field-m3-cdclt-20261031`](../experiments/prime-field-m3-cdclt-20261031/README.md), [`crypto#3096`](https://github.com/isogeny-labs/crypto/pull/3096)
- **Next action owner:** prime-field IC execution lane
- **Last updated:** 2026-12-13

## Problem

The corrected `m=3`, `s=6..14` screen still cannot freeze or execute because
there is no source-bound production `F_p` external propagator, independent
theory-explanation/UNSAT proof checker, canonical backend exporter, complete
stage instrumentation or frozen analysis/power source.

The earlier generator/oracle gap is partially resolved: the experiment now
contains a native deterministic development oracle that binds abscissae and
signs, verifies the lift identity including `t=0`, compares exact full and
two-window model sets, tests the selected exactly-one encoding and rejects
four semantic mutations. It is not a production generator and cannot be used
to generate held-out cells.

## Evidence and uncertainty

- **Observed implementation evidence:**
  [`development_oracle.cpp`](../experiments/prime-field-m3-cdclt-20261031/development_oracle.cpp)
  passes on `E/F_7: y^2=x^3+3`, prime whole-group order 13. It checks 96
  quadratic-extension candidate triples, obtains five exact projected models,
  and agrees byte-for-byte at the projected-model-set level with the exact
  two-window oracle.
- **Observed implementation evidence (2026-12-13):** the dev-scale
  source-bound `F_p` trail propagator landed at
  [`experiments/prime-field-m3-cdclt-20261031/fp_trail_propagator/`](../experiments/prime-field-m3-cdclt-20261031/fp_trail_propagator/README.md)
  (CaDiCaL 3.0.1 pin, compile receipt; Q1421 lifecycle-shell port; protocol
  predicate: disjoint windows, rational-lift signs, chained S3, guarded
  inversion, exact signed replay). Verified exhaustively on three disclosed
  development fixtures against an independent Rust ground truth
  (`suite/src/cryptanalysis/prime_fp_trail_truth.rs`, `ca-icx fp-trail-truth`):
  p=7 oracle parity (5 projected models, 96 FP2 candidates), p=11 (1 model),
  p=61 (131 models); every emitted explanation clause is satisfied by every
  ground-truth model expansion (both target signs); explanation, model,
  overlapping-window and out-of-range-word mutation controls all rejected;
  two independent runs deterministic; ASan/UBSan build clean. No held-out
  data, no exponent claims.
- **Observed implementation evidence (2026-12-13, continuation lead 1):** the
  typed canonical IR + seeded generator + disclosed census landed at
  `suite/src/cryptanalysis/prime_fp_m3_ir.rs` (`ca-icx fp-m3-ir`) and
  `experiments/prime-field-m3-cdclt-20261031/fp_trail_propagator/run_census.py`
  (PR #2762). Typed IR: parse/type-check/byte-identical emit of the
  `prime-field-m3-ir/v1` format bound to the protocol predicate (9/9 unit
  tests incl. oracle-parity round-trip and malformed rejection). Generator:
  SplitMix64, recorded dev seed manifest (protocol-hash derivation at
  freeze), three semantic classes. Disclosed census: 3 primes x 3 classes x
  2 instances = 18 instances, ALL agreeing with the independent exhaustive
  ground truth (model sets under both target-sign expansions, explanation
  soundness of up to 15,623 clauses per instance, completed UNSAT
  enumeration, planted-witness membership); artifacts + seed manifests
  committed under `fp_trail_propagator/census/`, summary in
  `census_receipt.json`. No held-out data, no exponent claims.
- **Observed source capability:** the Q1421 CaDiCaL 3.0.1 source remains an
  `F_{2^n}` API precedent only. Current inspected cvc5 finite-field source head
  `02f77af402b4be82f27e5cc00b86b265a90dea3d` returns no proof checker, so
  QF_FF is not presently an UNSAT-certifying decision candidate.
- **Derived accounting:** with setup `2^(a s)` and online query `2^(e s)`,
  collection costs `2^(a s)+2^((e+1)s)` before polynomial factors. At `m=3`
  the necessary gates are `a<1.5` and `e<0.5`.
- **Resource fact:** selected Sinz one-hot at `s=27` has 805,306,365 Boolean
  variables and 1,207,959,543 exactly-one clauses before theory auxiliaries.
  This is a structural size, not a measured OOM or impossibility result.
- **What remains unknown:** whether a faithful CDCL(T)/`F_p` implementation
  completes the initial natural panel, what its two exponents are, and whether
  a compact continuation representation preserves solver behavior.

## What would unblock the initial screen

- [x] Native development semantics for disjoint abscissa windows, rational-lift
  signs, signed replay, lambda discriminant, `t=0`, compact range predicates,
  selected exactly-one encoding and exact two-window agreement.
- [ ] Production typed IR/generator with protocol-hash seeds, canonical bytes,
  all chart branches and exact agreement across a wider disclosed fixture census.
- [ ] Pinned CaDiCaL external `F_p` propagator with independently replayed
  explanations for every propagation/conflict and checked Boolean-plus-theory
  proof logs for UNSAT.
- [ ] Identical F4 and pure-CNF exporters; QF_FF remains diagnostic unless a
  source-bound, independently checked finite-field UNSAT certificate appears.
- [ ] Non-overlapping cold/setup/online/verification instruction and byte
  ledgers whose stages reconcile to the cold total.
- [ ] Frozen natural-only complete-panel analysis, power calculation, runtime/
  memory preflight and immutable held-out manifest.

Satisfying these conditions makes the initial experiment executable; it does
not predetermine either slope.

## Continuation obstruction and next discriminating steps

The initial one-hot bundle has no admitted `s=15..27` continuation. Pursue two
implementation leads in order:

1. **Production `F_p` trail theory.** *Dev-scale trail theory landed
   2026-12-13 (PR #2756); typed IR + seeded generator + disclosed census
   landed 2026-12-13 (PR #2762); checked Boolean+theory UNSAT proof-log
   machinery landed 2026-12-13 (PR #2764).* Remaining for this lead: the
   freeze-time production wiring (protocol-hash seed derivation replacing the
   recorded dev seed, immutable held-out manifest, runtime/memory preflight).
2. **Compact selector equivalence.** After the initial exporter exists, build a
   binary or lazy multi-valued selector that projects to the identical signed
   model set. Compare it with Sinz one-hot on every development cell, then
   preflight setup exponent, serialized bytes and peak RSS before proposing a
   continuation amendment.

Stop either lead on a model-set mismatch, unchecked lemma, unsupported chart,
non-reconciling cost ledger or failed mutation control. A resource stop informs
the representation ceiling and remains distinct from a solver-exponent result.

## Resolution and history

- 2026-10-31: problem opened; no prime-field generator or propagator existed.
- 2026-11-01: native development oracle and exact representation sizing landed;
  production solver, certificate, exporter, accounting and analysis gaps remain.
- 2026-12-13: dev-scale source-bound `F_p` trail propagator plus independent
  exhaustive verification landed (PR #2756; CaDiCaL 3.0.1 pin, three disclosed
  fixtures, mutation controls, sanitizer-clean).
- 2026-12-13: typed canonical IR + seeded 3-class generator + disclosed
  18-instance census landed (PR #2762; all instances agree with the
  independent exhaustive ground truth).
- 2026-12-13: checked Boolean+theory UNSAT proof-log machinery landed
  (PR #2764; text DRAT + structured lemma log + extended-CNF dump; drat-trim
  offline verification; independent Rust lemma replay; proof/lemma mutation
  controls; three UNSAT fixtures, overall PASS). The problem remains open for
  the freeze-time production wiring, canonical exporters, stage
  instrumentation and frozen analysis/power gaps.
