# Resume: cryptanalysis @ research/prime-field-relation-lane-3-20261210

## Goal
Research lane 3 of integration parent T-173: build the smallest exact translation-stable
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
`research/prime_field_relation_execution_20261210/lanes/lane3/`.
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
Conductor conflict check was called before edits. After the artifact-root
correction, the new lane scopes returned `allow`. Repeated
`coord_start_work(attach_to="T-173")` attempts with only those scopes still
failed to create a valid lease (HTTP 500 or check/claim race), so this tooling
limit is recorded rather than hidden. Only the agent-owned artifacts were
moved to the corrected execution paths. Research-kb status revision
`d47bbc4827ae4884b5df841f6110b2f2` was queried with positive and negative
forms. Primary internal reports and Semaev/PKM sources were read. The recent
crypto two-selector SAT result is a bounded negative, not a general lower
bound. Protocol, predictions, inputs and seed manifest were frozen and
checkpointed before execution. Final Rust panel: 4 tests pass; first reporter
576 cells/50 hits; residual 18 translated hits/1 exact row; held target 17
translated hits/2 exact rows; 2336 APB certificates pass. Evidence and replay
are bitwise identical at SHA-256
`ae7c4ca4d417ed607dfd5b1dcf1732386431d08142d8f201abcefac0d73181b8`.
Lean 4.35.0 builds all three declarations with standard axioms only. REPORT,
editable SVG, five-page combined PDF, notes and validation receipts are
written. Prose lint has zero findings. General near-linear Report_T remains
open; the result is scoped to APB(w).

## Next steps
1. Run final `git diff --check`, verify artifact hashes and commit only the
   corrected lane paths plus the lane notes; do not commit `.resume/RESUME.md`.
2. Run `scripts/checkpoint.sh push` and `scripts/checkpoint.sh gate`, then
   return the local commit SHA, evidence, limitations and next action to the
   integration parent.
3. Next research candidate (not launched here): freeze a cross-cell
   resultant/product-tree miss certificate with recoverable child selectors
   on the actual signed-pair rectangle and translated lists. Require exact
   empty/planted output and fully charged `o(n^2)` work; do not run another
   supply census or repeat the closed two-selector SAT representation.

## Runs in flight
None. No cloud job, solver, background process, paid resource, or benchmark is
running. All execution was local CPU correctness on this Linux host; compact
receipts live in the lane directory. No PID or instance ID exists.

## Stop and success conditions
Stop after the frozen correctness/model/Lean panels and artifacts are checked,
or upon a concrete dependency/authorization blocker after reasonable local
alternatives are recorded. Success is either the actual fully charged
`Otilde(n+h)` reporter (not predicted) or the exact APB(w) lower bound plus
explicit translation/eight-label controls, with all limitations named. A
correct quadratic scan alone is not success; a timeout is inconclusive; a
failed mutation or truth comparison is a negative implementation result.
