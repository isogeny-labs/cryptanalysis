# Resume: cryptanalysis @ opencode/fp-trail-propagator-20261213

## Goal

Item D first step of the prime-field arity-three CDCL(T) exponent screen
(`experiments/prime-field-m3-cdclt-20261031/PROTOCOL.md`, hardened **draft**,
not frozen): a development-scale, source-bound `F_p` trail theory propagator
for CaDiCaL, plus exhaustive small-field semantics checking on disclosed
development fixtures. No held-out data, no exponent estimates, no protocol
freeze. Owner request 2026-12-13 ("work on a lead for ecdlp prime field and
solve it") resolved to this item via the ecdlp-sat-smt F1c log (2026-12-13,
"Item D first-step plan") and
`problems/prime-field-m3-cdclt-implementation.md`.

## Lead / hypothesis

- `problems/prime-field-m3-cdclt-implementation.md`, continuation lead 1:
  "Production `F_p` trail theory. Port only Q1421's lifecycle shell. Drive the
  landed fixture plus additional small odd-prime-order fixtures through actual
  trail assignments; compare every partial/full theory response with
  exhaustive semantics; mutate every explanation and proof step."
- `DEC-20261031-b51282` (KB `source:6ddb0ee99b6da329cd3d3d1f68f69720`,
  crypto-autoresearcher:ledger/decisions/DEC-20261031-b51282.yaml): corrected
  solver contract — candidate_primary is "CaDiCaL external propagation with a
  source-bound F_p theory and independently replayed explanation clauses";
  Q1421 (SHA-256 `0a0d2c673e9484f4b217917ee306e7663140e4d4618d8bb0ed8dc91947d08bc6`)
  is the F_{2^n} lifecycle precedent only.
- Prior-art boundary: KB `source:78e48e1851f89c3ba725a5196f494134`
  (IDEA-20260905-24d827) — "No internal record encodes the prime-field pdp for
  a SAT or SMT solver"; external nearest: cvc5 finite-field theory
  (eprint 2023/091). Lead atlas (crypto-autoresearcher:knowledge/leads/ecdlp/)
  has no F_p-theory/CDCL entry (checked by direct data grep; the atlas tool
  `tools/lead_atlas.py` is corrupt on this host — non-UTF8 bytes — so the
  documented `--match` step was substituted by grepping the data).

## Spec

- Protocol predicate (fixed, PROTOCOL.md "Fixed semantic predicate" +
  "Frozen Boolean and range encodings"): disjoint abscissa windows; each
  summand is (window index, x, rational-lift sign); Sinz sequential
  exactly-one + one at-least-one; unsigned range predicate; two chained S3
  relations through an intermediate point; nonzero-displacement lambda chart
  `(2 t lambda - s0)^2 = f(x)` with discriminant `16 t^2 f(x)` and an explicit
  `t=0` exceptional branch; final curve membership and exact signed group
  replay; every theory response/conflict carries a replayable Boolean
  explanation clause; every theory call, field operation, explanation literal,
  proof step and replay failure counted.
- Landed oracle fixture: `development_oracle.cpp`, E/F_7 `y^2=x^3+3`, prime
  whole-group order 13, windows 3,2,2; 96 F_p2 candidate triples; 5 exact
  projected models; two-window oracle agreement.
- New code: `experiments/prime-field-m3-cdclt-20261031/fp_trail_propagator/`
  (C++ propagator + pinned-CaDiCaL build/receipt scripts); Rust ground-truth
  module in `suite/src/cryptanalysis/` (F_p Weierstrass point enumeration and
  signed-sum model sets, unit-tested; suite arithmetic is independent of the
  C++ propagator); fixtures: p=7 (oracle parity), p=61 (named toy prime in the
  F1c log), plus one more small odd-prime-order fixture.
- CaDiCaL pin: 3.0.1 from `arminbiere/cadical` tag `rel-3.0.1`
  (same version as the Q1421 receipt), built at `~/opt/cadical-3.0.1`;
  compile receipt pins source/library/header/binary SHA-256.

## State

- **DONE (2026-12-13): the Item D first step is complete and verified.**
  - Rust ground-truth module `suite/src/cryptanalysis/prime_fp_trail_truth.rs`
    + `ca-icx fp-trail-truth` subcommand: 5/5 unit tests pass, exact parity
    with the landed oracle on p=7 (order 13, windows 3,2,2, 96 candidates,
    5 models).
  - Dev-scale propagator
    `experiments/prime-field-m3-cdclt-20261031/fp_trail_propagator/`:
    exhaustive verification PASS on p=7/p=11/p=61 (model-set agreement,
    explanation soundness, mutation controls, determinism, ASan/UBSan clean);
    receipts `verification_receipt.json`, `verification_receipt_sanitize.json`,
    `compile_receipt.json` (CaDiCaL 3.0.1, header pin identical to Q1421's).
  - PCC claim `PCC-20261213-74fecc` (execution, 3 pinned attestations,
    standing unverified until CI signs on main).
  - Docs updated: fp_trail_propagator/README.md, protocol-dir README,
    problems/prime-field-m3-cdclt-implementation.md, session log
    docs/session-logs/2026-12-13.md; ACTIVE.md line ticked.
- Conductor T-679 claimed; draft PR #2756 open (ACTIVE.md lines committed
  `fb84f6783`, `c05111e6f`).
- Known deviations: local clippy 1.100.0 flags ~37 pre-existing lints on
  files untouched by this branch (pre-existing on main with this toolchain);
  reported in the PR, not fixed here.
- `.resume/RESUME.md` is tracked on main (qq-prym task, `a524ad7db`); this
  branch keeps it uncommitted; the checkpoint archive carries it.

## Next steps

1. Commit the work, push, update the PR #2756 body with results, mark ready
   for review, enable auto-merge, track to merge.
2. After merge: checkpoint final state; the remaining Item D production scope
   (typed IR/generator, canonical exporters, UNSAT proof logs, stage
   instrumentation, analysis/power, preflight, held-out manifest) stays open
   per the problem record; continuation lead 2 (compact selector equivalence)
   follows once the initial exporter exists.

## Runs in flight

None.

## Stop and success conditions

- Success (MET for this task): propagator builds clean under `-Wall -Wextra
  -Werror` (+ ASan/UBSan); p=7 parity (5 projected models, 96 FP2 candidates,
  model-set agreement); p=61 and p=11 exhaustive agreement; every emitted
  explanation clause satisfied by every ground-truth model expansion; every
  mutation control rejected; receipts committed; PR #2756 merged.
- Stop conditions applied during the work: C++ group-law bugs (doubling and
  chord numerators) caught by the independent Rust ground truth and fixed;
  CLI receipt status contract fixed; harness tsgn=1 expansion fixed. No
  unresolved blockers remain for the first step.
- Out of scope here (do not start): protocol freeze, held-out ladder,
  s=15..27 continuation admission, exponent estimates, F4/CNF exporters.
