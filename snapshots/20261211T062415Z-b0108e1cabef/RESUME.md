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
`research/prime-field-relation-lane-4-20261210`. Protocol, inputs, seed
manifest and Rust implementation are written. `cargo check --manifest-path
suite/Cargo.toml --example prime_coordinate_locator_lane4` passed before the
last two warning-only cleanups. No experiment, unit-test run, raw outcome,
report, SVG, PDF, or local commit exists yet. Conductor conflict checks were
made. `coord_start_work(attach_to=T-173)` with only lane scopes was attempted
after the parent's correction but returned internal error 500; no valid lease
has been obtained. T-171's stale broad scopes still produce warnings. Continue
as the explicitly assigned lane without touching other lanes.

## Next steps

1. Review `git diff`, run `cargo fmt --manifest-path suite/Cargo.toml --
   --check` (or format only the new example), and commit the frozen protocol,
   inputs, seed manifest and implementation locally.
2. Push this checkpoint with `CHECKPOINT_TRANSPORT=git
   scripts/checkpoint.sh push`; require `scripts/checkpoint.sh gate` to pass
   before any test or experiment.
3. Run unit controls: `cargo test --release --manifest-path suite/Cargo.toml
   --example prime_coordinate_locator_lane4` and the scoped clippy command.
4. Run from repository root: `cargo run --release --manifest-path
   suite/Cargo.toml --example prime_coordinate_locator_lane4 -- --out
   research/prime_field_relation_execution_20261210/lanes/lane4/raw.jsonl`.
   Preserve failures; do not reroll seeds. Replay once for semantic equality.
5. Inspect actual counts and rank/scalar results. Write `REPORT.md`, editable
   `LOCATOR.svg`, combined `REPORT.pdf`, and
   `research_notes/prime_field_relation_execution_20261210/lane4.md` with exactly the three
   assigned key-question sections. Include negative/inconclusive outcomes and
   a proof map or no-new-theorem statement.
6. Commit all lane artifacts locally, record SHA and raw/report hashes, update
   this checkpoint, and return evidence plus the next discriminating action.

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
