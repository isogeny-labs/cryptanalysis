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

COMPLETE LOCALLY at commit `6721d04f2f5ab5cb69417408b4d29d499fd9f310` on
branch `research/prime-field-relation-lane-4-20261210`. All artifacts use the
corrected execution root. `REPORT.md`, editable `LOCATOR.svg`, seven-page
`REPORT.pdf`, `SUMMARY.{md,json}`, `EVIDENCE.json`, raw initial/amended runs and
replays, validation logs, and
`research_notes/prime_field_relation_execution_20261210/lane4.md` are committed.
The amended run and replay are byte-identical (SHA-256
`e4aca268d4874d24ae7258cbf1250ce8431da79c30f37577d5c7fb7774b43019`).
Four unit tests and scoped clippy pass; prose lint has zero findings; PDF has
zero out-of-page text blocks. Exact sub-cubic locator not found: full cascade
has `S3+degenerate=B*generic_probes` in all 12 cells; small-x is hit-only and
loses natural coverage. Rank prefixes are ambiguous/ambiguous/verified d=17.
Natural collision batches 0/15 have R=(21,66), (100,53)/(73,61), and d=17
verified by u64 and BigUint. Conductor `coord_start_work(attach_to=T-173)` was
attempted with lane-only scopes but returned internal error 500; no valid
lease was obtained. No PR, branch push, docs/ACTIVE edit, PCC claim, paid
cloud job, or other-lane edit was made.

## Next steps

1. Return commit `6721d04f2f5ab5cb69417408b4d29d499fd9f310`, the report/raw
   evidence, and the coordination limitation to the parent session.
2. Next discriminating research action (not launched): implement a
   circuit-aware `(D2,G,w)` target-intersection operator that avoids both the
   cubic triple eliminant and quartic pair grid. Require exact misses below
   `B*C(B,3)`, complete fresh witness-set equality, and the same information
   and scalar gates. Do not repeat the unchanged small-x filter.
3. Push this final checkpoint and leave no runs in flight.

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
