# Resume: cryptanalysis @ research/prime-field-relation-lane-9b-mw-basis-20261211

## Goal

Continue global lifting lane 9b from integrated commit `4243f4d4080ea2eba3ee2d27eeb45791501ba3df`. Compute a certified low-height Mordell–Weil basis for the interpolated coordinate-only family and test an independent target-link relation with explicit coefficient and height bounds. Require the target column outside the auxiliary column space, exact arbitrary-public `(E,G,Q)` specialization, and coordinate-only scalar recovery before promotion. If unavailable, record the precise obstruction without a planted relation. Deliver local notes, REPORT.md, editable SVG, combined PDF, deterministic raw results/replay, and a local commit. No docs/ACTIVE.md edit, PR, ordinary research push, or PCC claim.

## Lead / hypothesis

The lane 9b interpolation supplies sections `S=(2,12+u)` and `T=(34,40)` on `y^2=x^3+A(u)x+B(u)` over `F_43(u)`, with exact specialization to the public toy `(E,G,Q)`. Certified Shioda/E8 lattice data may bound low-height relations but need not select the target scalar. Pre-outcome predictions are frozen in `research/prime_field_relation_next_20261211/mw_basis/PREDICTIONS.md`; no target scalar is available to the solver.

## Spec

Frozen protocol: `research/prime_field_relation_next_20261211/mw_basis/PROTOCOL.md`. Pre-outcome amendment `AMENDMENT-20261211-A1.md` requires explicit infinity-fibre classification and, for the predicted I0* case, exact Shioda local corrections and a rank-4/determinant-1/4 full-basis certificate. Predictions: `PREDICTIONS.md`; deterministic seed manifest: `seed-manifest.json`; exact public inputs and source hashes: `inputs.json`. The frozen height window is all integral sections with `deg x<=2`, `deg y<=3`, intended heights `H<=2` under the valid fibre certificate. The primary relation family is every verified low-height-section-minus-certified-basis relation, with support-<=3 sign relations as controls. The selector gate is exact `rank_F31(Aux) < rank_F31([Aux|target])`. Rust only for mathematics; no Sage installation or checked launcher is available in this Linux worktree, so no Sage job is planned.

## State

The frozen Rust enumeration and replay are complete. The discriminant is squarefree of degree 6; infinity is I0*, giving geometric rank 4. Exhaustion of 79,507 abscissas gives 18 sections and a verified rank-3 submodule with basis `{S,T,U}`, Gram I3, max coefficient 1, max squared L2 norm 2, and height bound 2. A full MW basis is not certified: arithmetic rank is 3 or 4 and Frobenius-fixed-lattice/saturation evidence is missing. The 89 verified frozen relations give aux rank 15 and augmented rank 15 over F31, so the target column is dependent and no scalar is recovered. All final controls pass; results.json and results-replay.json are byte-identical with SHA256 15818dcfb0663e2b200178c50a68a4a3d2b7c0897818a4b717b8437013d6e0fb. Invalid pole-accounting and self-relation implementations are preserved. REPORT.md, mapping.svg, five-page REPORT.pdf, notes, Bounds.lean and VALIDATION.txt are written. Direct Lean build passes with standard axioms only. Conflict check returned allow; two T-173 attachments failed with internal error 500, so no lease is claimed. All results are [pcc:unverified].

## Next steps

1. Wait for the already-running fresh `leanchecker --fresh Bounds` command; record its actual exit status and do not infer success from an empty receipt.
2. Regenerate final hashes, rerun JSON/SVG/PDF/link/diff checks, commit all successor artifacts locally, and push the final append-only checkpoint. Do not push the research branch or open a PR.
3. Return the final SHA, rank-3-submodule/full-basis obstruction, dependent-target outcome, and evidence pointers to the parent for T-173 integration.
4. Next discriminating research action: compute the rank-4 geometric MW basis with its Frobenius action (or equivalent NS/zeta certificate), extract and saturate the fixed arithmetic lattice, then refreeze any higher-height target-relation test.

## Runs in flight

No Rust experiment or cloud job is in flight. One Lean fresh-kernel replay is running in the current session: `ELAN_TOOLCHAIN=leanprover/lean4:v4.35.0 lake --dir /home/adamburan/work/crypto-lean env bash -c 'export LEAN_PATH=research/prime_field_relation_next_20261211/mw_basis:$LEAN_PATH; leanchecker --fresh Bounds'`, shell id `sh_26813996b001RfI9Cv5zQkPmaZ`, PID 1957680, receipt `research/prime_field_relation_next_20261211/mw_basis/leanchecker-bounds.txt`. It was moved to the background after the 600-second foreground limit; do not start a duplicate. Collect the harness completion notification and record the actual exit code.

## Stop and success conditions

Stop after the complete frozen enumeration and selector test plus deterministic replay, or preserve the exact failed certificate/dependency and partial evidence. A full basis requires the valid minimality/fibre hypotheses of amendment A1, rank 4, determinant 1/4, and exact group-law verification of every enumerated low-height section's integral basis coordinates. Independent scalar recovery requires the strict modular rank increase and `[d]G=Q`; a toy result does not establish arbitrary-public promotion. Failure at height H=2 covers only that window and is not impossibility. Never substitute a planted global relation, extend the window after zero yield, or use the archived grading scalar.
