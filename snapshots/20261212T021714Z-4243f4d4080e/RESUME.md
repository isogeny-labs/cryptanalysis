# Resume: cryptanalysis @ research/prime-field-relation-lane-9b-mw-basis-20261211

## Goal

Continue global lifting lane 9b from integrated commit `4243f4d4080ea2eba3ee2d27eeb45791501ba3df`. Compute a certified low-height Mordell–Weil basis for the interpolated coordinate-only family and test an independent target-link relation with explicit coefficient and height bounds. Require the target column outside the auxiliary column space, exact arbitrary-public `(E,G,Q)` specialization, and coordinate-only scalar recovery before promotion. If unavailable, record the precise obstruction without a planted relation. Deliver local notes, REPORT.md, editable SVG, combined PDF, deterministic raw results/replay, and a local commit. No docs/ACTIVE.md edit, PR, ordinary research push, or PCC claim.

## Lead / hypothesis

The lane 9b interpolation supplies sections `S=(2,12+u)` and `T=(34,40)` on `y^2=x^3+A(u)x+B(u)` over `F_43(u)`, with exact specialization to the public toy `(E,G,Q)`. Certified Shioda/E8 lattice data may bound low-height relations but need not select the target scalar. Pre-outcome predictions are frozen in `research/prime_field_relation_next_20261211/mw_basis/PREDICTIONS.md`; no target scalar is available to the solver.

## Spec

Frozen protocol: `research/prime_field_relation_next_20261211/mw_basis/PROTOCOL.md`. Pre-outcome amendment `AMENDMENT-20261211-A1.md` requires explicit infinity-fibre classification and, for the predicted I0* case, exact Shioda local corrections and a rank-4/determinant-1/4 full-basis certificate. Predictions: `PREDICTIONS.md`; deterministic seed manifest: `seed-manifest.json`; exact public inputs and source hashes: `inputs.json`. The frozen height window is all integral sections with `deg x<=2`, `deg y<=3`, intended heights `H<=2` under the valid fibre certificate. The primary relation family is every verified low-height-section-minus-certified-basis relation, with support-<=3 sign relations as controls. The selector gate is exact `rank_F31(Aux) < rank_F31([Aux|target])`. Rust only for mathematics; no Sage installation or checked launcher is available in this Linux worktree, so no Sage job is planned.

## State

Protocol, predictions, seed manifest, public inputs, and initial literature notes are frozen before any mathematical run. Pre-outcome amendment A1 freezes the actual I0* infinity-fibre route. The self-contained Rust driver `mw_basis.rs` is implemented and compiles with `rustc --edition=2021 -O`; the initial borrow error is retained in `build.txt`, and `build-success.txt` is empty on success. research-kb revision `d47bbc4827ae4884b5df841f6110b2f2` was queried, including negative forms, and the best internal sources were read. Conflict check returned `allow` for the successor scopes. Two T-173 `coord_start_work` attachments failed with internal error 500, so no lease is claimed. No enumeration, group-law, lattice, specialization, or scalar result exists yet. Worktree is `/home/adamburan/work/wt-prime-field-relation-lane-9b-mw-basis-20261211`; branch is local only.

## Next steps

1. Push this frozen pre-run checkpoint through the append-only checkpoint transport; do not run the experiment unless it succeeds.
2. Implement the frozen exact polynomial, function-field group, height-Gram, basis, relation, specialization, and modular-rank checks in `research/prime_field_relation_next_20261211/mw_basis/mw_basis.rs`. Build and run with a 10-minute/4-GiB cap, retain receipts, then replay to byte-identical JSON.
3. Inspect all controls and zero-yield cells. Write notes and source-linked REPORT.md/mapping.svg/REPORT.pdf, including negative or inconclusive outcomes and a Lean proof map bounded to existing Construction/Interface declarations unless a new checked theorem is added.
4. Commit locally, push a final append-only checkpoint, and return the SHA, outcome, obstruction, and next discriminating action to the parent. Do not push the research branch or open a PR.

## Runs in flight

None. No build, experiment, Sage job, cloud job, or background process has started. Planned command after checkpoint: compile the self-contained Rust driver with `rustc` and execute it on the sole frozen public toy cell; exact command and binary/source hashes will be recorded before the run receipt is finalized.

## Stop and success conditions

Stop after the complete frozen enumeration and selector test plus deterministic replay, or preserve the exact failed certificate/dependency and partial evidence. A full basis requires the valid minimality/fibre hypotheses of amendment A1, rank 4, determinant 1/4, and exact group-law verification of every enumerated low-height section's integral basis coordinates. Independent scalar recovery requires the strict modular rank increase and `[d]G=Q`; a toy result does not establish arbitrary-public promotion. Failure at height H=2 covers only that window and is not impossibility. Never substitute a planted global relation, extend the window after zero yield, or use the archived grading scalar.
