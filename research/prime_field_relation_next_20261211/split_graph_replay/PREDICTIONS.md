# Frozen predictions: independent split-graph replay and fresh-cell ablation

Frozen on 2026-12-12 before any replay, build, test, fresh-cell generation, or fresh outcome in this worktree. Every result remains `[pcc:unverified]`; no PCC identifier is requested.

## Part A: independent historical replay

The frozen degree-preserving receipt at `../split_graph/results-r1-summary.json` and its 66 shards will be checked against a fresh execution of the already frozen `../split_graph/PROTOCOL.json`. The source receipt must have SHA-256 `18fcf7fb0865798b56ca9c76d54ac096d4fb64fa3a69df746318908b27534f4b`; the archive must have SHA-256 `dce970f8e8808f35e19ba8a13082d0ed0486dd34b8018e48868bbc763cfa27b2`.

The independent Rust validator, not the producer's Python validator or report prose, must reconstruct every shard and require semantic equality between the source and replayed receipts. It must independently check all 972 target records, all 26 historical cap records, expected root sets, original-generator vanishing, signed secant witnesses, affine group replay, ordered relation digests, exact RREF rank/recovery, scalar replay, aggregate counter identities, and exact charged operation counters. Any mismatch invalidates the replay. Exact replay is a repeatability check, not independent random replication and not signed PCC verification.

## Part B: fresh same-arity replication

Three public toy cells are fixed before outcomes: `fresh-p131-d3`, `fresh-p137-d4`, and `fresh-p149-d3`. Each uses a new prime field absent from the historical panel, the frozen cell seed in `SEEDS.json`, the first admissible nonsingular nonanomalous prime-order curve under the specified hash search, the first complete degree-`d` graph under the specified bounded search, and every affine point of that fresh curve as a target. Low-x and hash-x nongraph controls use the same fresh curve and target population. No historical target or saved expected root set is reused.

All arms are two-summand only. Dense, original four-branch, and degree-preserving controls must recover exactly the independently enumerated public group-reference roots and witnesses, with identical ordered relation sets, full rank, recovered logs, and scalar replay. Failure, cap exhaustion, an undetermined root extraction, or a correctness mismatch is retained and invalidates the affected comparison.

## Ablation and predictions

For every fresh base/target, the following variants share identical generated systems and deterministic solver streams:

1. `original`: four independent original branches, fixed `(++),(+-),(-+),(--)` order, no common normal forms and no cache.
2. `common-fixed-no-cache`: one common `g1,g2` normal-form computation, four completions in fixed order, no secant cache.
3. `common-reversed-no-cache`: the same computation with completion order `(--),(-+),(+-),(++)`; this isolates branch-completion ordering.
4. `common-fixed-cache`: fixed order plus a full-root secant cache; compared with variant 2, this isolates cache work.
5. `common-reversed-cache`: reversed order plus the cache; this checks order/cache interaction and per-run invariance.

Common normal-form operations, branch-completion operations, witness operations, cache entries/hits, and all other counters are reported separately. Setup and final relation RREF are charged identically within a geometry. The fixed and reversed no-cache arms are predicted to have identical mathematical outputs and charged totals. Adding the cache must not change roots, witnesses, relation sets, rank, or recovered logs; its entire charged effect must be the difference in witness operations, with zero hits a valid null result. Common sharing is predicted to reduce solve work relative to the original four branches, but no margin is predicted. Whether the degree-preserving candidate beats dense on any fresh cell is deliberately not preselected as a success condition; positive, negative, and null cost outcomes are all retained. `[pcc:unverified]`

## Limits and falsification

No higher arity, wall-time ratio, end-to-end IC1 result, Pollard-rho comparison, sub-rho claim, asymptotic law, leaderboard change, or canonical attack-graph promotion is permitted. The measurements are deterministic exact field-operation diagnostics on an L0 non-isolated CPU. A bounded construction or extraction failure is not impossibility evidence. A fresh-cell cost sign does not generalize beyond that cell. `[pcc:unverified]`
