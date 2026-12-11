# Resume: cryptanalysis @ research/prime-field-relation-lane-4-20261210

## Goal

Research lane 4 only: seek a coordinate-specific six-term multi-output 3+3
locator with sub-cubic table and exact-miss work, and require rank-valid
residual batches that actually determine the target scalar. Use public/toy
inputs, existing Rust arithmetic, no paid cloud, no PCC claim, no docs/ACTIVE
edit, no PR and no branch push. Deliver local commit, notes, REPORT, editable
SVG and combined PDF under
`research/prime_field_relation_execution_20261210/lanes/lane4/`.

## Lead / hypothesis

The generic 3+3 route materializes and scans Θ(B^3) signed triples. The
candidate replaces the triple table with an S3/pair-table coordinate cascade;
a small-x variant admits only intermediate x coordinates bounded by the
largest factor-base x. Predictions frozen before outcomes: the full cascade is
exact but quartic on misses; the small-x filter loses completeness and cannot
certify misses. One/two fixed-sum residual batches leave d ambiguous; three
non-collinear descriptor rows remove only that obstruction, with actual RREF
and `[d]G=Q` deciding acceptance. A naturally detected same-residual,
different-beta collision with witnesses in both batches is the only exception.

## Spec

Frozen files:
- `research/prime_field_relation_execution_20261210/lanes/lane4/PROTOCOL.md`
- `research/prime_field_relation_execution_20261210/lanes/lane4/INPUTS.json`
- `research/prime_field_relation_execution_20261210/lanes/lane4/SEED_MANIFEST.json`
- implementation `suite/examples/prime_coordinate_locator_lane4.rs`

Parent commit `0ec8a6ce0578426ecbdac91cdeababeeb54aaec1`. Controls: exhaustive
signed witness-set equality on F_101/B8; all-positive rank prefixes on
F_101/B35; three seeded 12-bit curves at B=12,20,28 with eight shared natural
residuals per cell; an unselected 24-residual F_101 special-collision panel.
Raw output is aggregated JSONL below 64 KiB where feasible. No wall-time or
benchmark claim.

## State

Worktree `/home/adamburan/work/wt-prime-field-relation-lane-4-20261210`, branch
`research/prime-field-relation-lane-4-20261210`, local commit `b0108e1ca`.
Artifacts were moved to the corrected execution root; no old search path is
used. Four unit tests pass. The first full frozen run exited 0 with
`controls_valid=true`; raw output is
`research/prime_field_relation_execution_20261210/lanes/lane4/raw.jsonl`
(33,469 bytes). Generic and full-cascade witness sets match everywhere. The
rank control has ranks 34/35/36 for one/two/three batches, target ambiguity
true/true/false, and verified d=17 only at three descriptors. Full-cascade S3
counts are about B times the generic probes (quartic misses). Small-x is
hit-only: strong on F_101 but nearly empty on the 12-bit natural panel; one
B28 cell has descriptor rank 3 but no unique scalar. The unselected collision
panel found batches 0 and 15 with different beta, witnesses in both, and d=17
verified by u64 and BigUint. No report, SVG, PDF, replay, or final commit yet.
Conductor `coord_start_work(attach_to=T-173)` still returns internal error 500;
no valid lease has been obtained. No other lane has been touched.

## Next steps

1. Push the first-result checkpoint, then replay from repository root into
   `research/prime_field_relation_execution_20261210/lanes/lane4/raw_replay.jsonl`
   with the same cargo command. Require semantic JSON equality; this is a
   repeatability check, not an independent replicate.
2. Generate `SUMMARY.json`/`SUMMARY.md` from raw rows and inspect every cell,
   including small-x subset and rank/scalar exceptions. Preserve the initial
   S3 test failure and the pre-existing library clippy baseline separately
   from algorithmic outcomes.
3. Write `REPORT.md`, editable `LOCATOR.svg`, combined `REPORT.pdf`, and
   `research_notes/prime_field_relation_execution_20261210/lane4.md` with exactly the three
   assigned key-question sections. Include negative/inconclusive outcomes and
   a proof map or no-new-theorem statement.
4. Validate PDF text/pages and visually inspect the SVG/PDF rendering. Commit
   all lane artifacts locally, record SHA and raw/report hashes, update this
   checkpoint, and return evidence plus the next discriminating action.

## Runs in flight

None. No cloud job, background process, paid compute, PR, branch push, or
benchmark record has been started.

## Stop and success conditions

Stop after all frozen cells and one semantic replay are inspected, or preserve
any concrete timeout/OOM/implementation failure with partial rows. Success for
the research question requires exact sub-cubic table and miss work plus the
information and scalar gates. A full-cascade/generic mismatch is an
implementation bug. A small-x zero is `unknown_filtered`, not a miss. Negative
or inconclusive results are valid lane outcomes and must not be promoted to a
universal impossibility or PCC claim.
