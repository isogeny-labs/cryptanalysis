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

- Conductor task T-679 claimed (2026-12-13); conflict check returned allow.
- Worktree `~/work/wt-cryptanalysis-fp-trail-propagator-20261213`, branch
  `opencode/fp-trail-propagator-20261213` off origin/main `3a363305e`.
- `docs/ACTIVE.md` line committed (`fb84f6783`) + PR ref (`c05111e6f`);
  draft PR #2756 open.
- CaDiCaL 3.0.1 download + build in flight (`~/opt/cadical-rel-3.0.1`).
- No propagator code written yet; no results yet.
- Note: `.resume/RESUME.md` is tracked on main (from the qq-prym task, commit
  `a524ad7db`); this file deliberately stays uncommitted so the branch carries
  no unrelated change. The checkpoint archive carries it.

## Next steps

1. Finish the CaDiCaL 3.0.1 build; write the build script + compile receipt
   (pin tarball/library/header/source/binary SHA-256, compiler version).
2. Implement `fp_trail_propagator` (C++17/20, -Werror): counted F_p field
   layer with inversion guards; instance/fixture loader; Sinz exactly-one +
   sign/target-sign variable map; CaDiCaL `ExternalPropagator` lifecycle
   (trail, backtracking, external explanation clauses, model check) ported in
   pattern from Q1421; predicate evaluation (lift existence via Legendre,
   sign binding, chained S3 via the computed intermediate point, lambda-chart
   consistency including the t=0 branch, membership, exact signed replay);
   JSON counter receipt.
3. Rust ground-truth module (suite) + `cargo test`: exact F_p Weierstrass
   arithmetic, whole-group enumeration, exhaustive signed model sets, S3
   cross-checks; unit test must reproduce the landed oracle's p=7 numbers
   (96 candidates, 5 models) — independent-code parity.
4. Exhaustive verification harness per fixture: enumerate every Boolean
   assignment (window selectors x signs x target sign); compare propagator
   accept/reject and every emitted explanation clause against ground truth;
   blocking-clause runs to show every ground-truth model is reachable;
   mutation controls (corrupt one explanation, one proof step, one sign, one
   coefficient, one out-of-range word, shared abscissa) all rejected;
   ASan/UBSan build.
5. Receipts in the `VALIDATION.md` style; session log
   `docs/session-logs/2026-12-13.md`; update
   `problems/prime-field-m3-cdclt-implementation.md` evidence and the
   protocol-dir README execution-status rows honestly (propagator + dev-scale
   explanation checking done; production typed IR, exporter, proof logger,
   instrumentation, analysis remain open).
6. PCC claim (kind execution, receipts pinned) via
   `python3 tools/pcc/pcc.py claim new`; run
   `python3 tools/prepush_research_gate.py`; push; mark PR #2756 ready for
   review; enable auto-merge; track to merge.

## Runs in flight

- CaDiCaL 3.0.1 `configure` + `make -j8` in `~/opt/cadical-rel-3.0.1`
  (background shell; collect output into the compile receipt).

## Stop and success conditions

- Success: propagator builds clean under `-Wall -Wextra -Werror` (+ sanitizer
  build); p=7 parity with the landed oracle (5 projected models, 96 F_p2
  candidates, model-set agreement); p=61 and the additional fixture agree with
  exhaustive ground truth on every assignment; every emitted explanation
  clause is satisfied by every ground-truth model; every mutation control is
  rejected; receipts committed; PR #2756 merged.
- Stop conditions (record in problems/ + session log, keep the requirement
  open, mark the PR draft): model-set mismatch, unchecked lemma, unsupported
  chart branch, failed mutation control, sanitizer finding, or any inability
  to build the pinned CaDiCaL (fall back to apt libcadical-dev 2.1.3 with the
  deviation recorded, or stop and record the blocker).
- Out of scope here (do not start): protocol freeze, held-out ladder,
  s=15..27 continuation admission, exponent estimates, F4/CNF exporters.
