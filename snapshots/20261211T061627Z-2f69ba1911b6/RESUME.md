# Resume: cryptanalysis @ research/prime-field-relation-lane-3-20261210

## Goal
Research lane 3 of parent T-171: build the smallest exact translation-stable
Boolean `Report_T`/support-selector primitive for the Dickson signed-pair
incidence problem, or establish a clearly scoped lower bound in a named
algebraic-batch model. Preserve the required `Otilde(n+h)` boundary; do not
substitute a supply census, make a PCC claim, edit `docs/ACTIVE.md`, open a PR,
or push the task branch. Deliver local commit, research notes, source-linked
REPORT, editable SVG and combined PDF.

## Lead / hypothesis
The explicit addition-law predicate is exact but quadratic. A constructive
zero/one-hit template may prove an `Omega(n^2/w)` lower bound in the named
APB(w) pair-predicate batch model for arbitrary duplicate-permitting lists,
without claiming a lower bound for cross-cell resultant/SAT methods or the
restricted E2 rectangle. The same explicit interface should support a common
translated list and exact eight-label witness replay on the frozen public toy
fixture.

## Spec
Lane directory:
`research/prime_field_relation_search_20261210/lanes/lane3/`.
Read `PROTOCOL.md` and `PREDICTIONS.md` there before any run. Frozen files:
`inputs.json` SHA-256
`dfba0e416f790338e2c98c916469aac94b7c60cdfd124b2a19efba1ea4a74dfc`;
`seed_manifest.json` SHA-256
`6ac05bf01ebead2aef5082383768caac9f43b5e452c30a65946641e6dbbdc3f6`.
No randomness or PRNG is used. Public E40/F8191, D512, 18 base points,
residual `(2228,404)`, held target `(2823,3685)`, all n=2/3 query masks.
Expected first report: 576 cells, 50 hits. Each translated report: 256 cells.
Model certificates: 32 at n=2 and 2304 at n=3. Existing compressed census is
only an expected-row reference; do not run a new supply census.

## State
Worktree created from parent `0ec8a6ce0` at
`/home/adamburan/work/wt-prime-field-relation-lane-3-20261210`.
Conductor conflict check was called before edits. Exclusive lane scopes were
blocked by the parent's broad T-171 scope; isolated-worktree
`speculative_write` received `allow_with_warning`. After the coordination
correction, `coord_start_work(attach_to="T-173")` was attempted with only the
lane scopes; the stale T-171 overlap still prevented a valid lease (including
one HTTP 500 and repeated check/claim races), so this is recorded rather than
hidden. Research-kb status revision
`d47bbc4827ae4884b5df841f6110b2f2` was queried with positive and negative
forms. Primary internal reports and Semaev/PKM sources were read. The recent
crypto two-selector SAT result is a bounded negative, not a general lower
bound. Protocol, predictions, inputs and seed manifest are frozen; no
candidate experiment source or scientific run has started.

## Next steps
1. Commit the frozen protocol package locally, then run
   `scripts/checkpoint.sh push` and `scripts/checkpoint.sh gate`.
2. Implement the standalone Rust correctness crate in the lane directory;
   use `cargo test --offline` and `cargo clippy --offline --all-targets -- -D warnings`.
3. Implement and build the Lean APB(w) construction with the pinned
   crypto-lean toolchain; run `#print axioms` and reject holes/custom axioms.
4. Decompress the pinned public census only to `/tmp/opencode/lane3-census.json`,
   verify its hash, and run the frozen Rust correctness panel once. Preserve
   failures and do not expand targets or turn it into a census.
5. Replay one deterministic case, write compact evidence, notes, REPORT,
   editable SVG and combined PDF. Commit locally and return SHA, evidence and
   next discriminating action. Push a final checkpoint.

## Runs in flight
None. No cloud job, solver, background process, paid resource, or benchmark is
running. Planned execution is local CPU correctness only on this Linux host;
logs and compact receipts will live in the lane directory. No PID or instance
ID exists.

## Stop and success conditions
Stop after the frozen correctness/model/Lean panels and artifacts are checked,
or upon a concrete dependency/authorization blocker after reasonable local
alternatives are recorded. Success is either the actual fully charged
`Otilde(n+h)` reporter (not predicted) or the exact APB(w) lower bound plus
explicit translation/eight-label controls, with all limitations named. A
correct quadratic scan alone is not success; a timeout is inconclusive; a
failed mutation or truth comparison is a negative implementation result.
