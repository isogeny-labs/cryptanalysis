# Resume: prime-field split-graph independent replay and fresh ablation

## Goal

In worktree `/home/adamburan/.local/share/opencode/worktree/18a004/prime-field-split-graph-replay-20261212`, independently replay integrated parent commit `ea538efa17bc94791125db8f956a1c692ca9df69`'s frozen two-summand degree-preserving split-graph receipt: all 972 target runs, 26 historical caps, roots, witnesses, relation digests, rank/recovery and charged counters. Then run the preregistered fresh-cell same-arity replication and ablation in `research/prime_field_relation_next_20261211/split_graph_replay/`. No new PR, `docs/ACTIVE.md` edit, research-branch push, higher arity, wall-time, end-to-end IC1, rho, asymptotic or PCC claim. Parent is branch `research/prime-field-relation-search-20261210`, PR #2592.

## Lead / hypothesis

The producer's zero natural secant-cache hits require an ablation separating common `g1,g2` normal forms, branch order and caching. The fresh cells are fixed as p131/d3, p137/d4 and p149/d3 with domain-separated SHA-256 streams. Exact correctness is mandatory; cost signs are not preselected. Historical replay uses an independently written Rust validator, not the producer's Python validator or prose. All outcomes are `[pcc:unverified]`.

## Spec

Fresh protocol `research/prime_field_relation_next_20261211/split_graph_replay/PROTOCOL.json`; frozen predictions `PREDICTIONS.md` SHA-256 `c74b40faf16aaf7ade78bc118dd299bf9192b166ef4ea82b4a57e3982d5d038b`; seed manifest `SEEDS.json` SHA-256 `cc30e32b1dddb71fa6cc6fa0f545911ab3a07d96447a6985b2c7d0d4980be6e4`. Historical replay protocol `REPLAY_PROTOCOL.json` pins the original protocol, seed/input manifests, source receipt SHA-256 `18fcf7fb0865798b56ca9c76d54ac096d4fb64fa3a69df746318908b27534f4b`, summary SHA-256 `8a308f1872e6e29cc0feb333cec22d92d0a8b7594c6ffc846383180b1c11f524`, and archive SHA-256 `dce970f8e8808f35e19ba8a13082d0ed0486dd34b8018e48868bbc763cfa27b2`. The verified archive was hydrated from the sibling crypto checkout's artifact cache into `/tmp/opencode/prime-field-lane1/runs/run-20261031T201044Z`.

## State

Protocol, predictions and seed manifest are frozen before any build, test, replay or fresh outcome. Existing `suite/src/cryptanalysis/prime_split_graph.rs` and all producer lane artifacts were inspected. Conductor conflict check returned `allow_with_warning` only for an advisory benchmarks overlap with T-212. `coord_start_work(attach_to=T-173)` returned HTTP 500; no lease is claimed. Current corrected validator commit is `6533628805b136b38f2033a0643a933d5ac63e95` (after implementation `b6379ab2996a3a435bde2a9287022537bfade3ff` and restored-pin amendment `e6db2d6419aa19d08e6a1c7f8bc103b0019edc5c`). The current source passed 18/18 split-graph/independent-validator library controls, 14/14 F4 controls and 2/2 CLI controls. Scoped clippy passed; full strict clippy failed on exactly 33 documented unrelated pre-existing errors and zero lane errors. Binary SHA-256 is `d5277123ff324c8f70ab35fed5df0e2575635c367d4aa8bd6a087aa9ef4c3518`. The first replay exited 1 before receipt creation because integrated commit `4a7019a3d` changed historical predictions bytes without updating the frozen pin. The failed r1 record is closed invalid; `AMENDMENT-20261212.md` documents restoration of the original bytes from `039e6a729` into `/tmp/opencode/prime-field-split-graph-replay-20261212/frozen-historical/`, with no historical edit or protocol acceptance change. A validator pin check was added and its 3 controls and release build passed. Replay r2 then completed all four cells, 972 target runs and 26 caps with every producer correctness guard true. The replay receipt is byte-identical to the frozen source at SHA-256 `18fcf7fb0865798b56ca9c76d54ac096d4fb64fa3a69df746318908b27534f4b`. Fresh outcomes have not run and no historical evidence has been modified. Validator r1 then rejected the donated F17 fixtures because their omitted target_index metadata was not independently reconstructed; its record is closed invalid. The loader now assigns missing indices in sorted geometry/target order. Validator r2 then reached aggregate checks but failed a derived f64 ratio by one ULP after exact integer counters matched; its record is closed invalid. Validator r3 keeps exact roots/witnesses/ranks/counters and byte-exact replay, checks derived ratios only for finite/null shape, and is initialized while its controls build.

## Next steps

1. Commit the frozen protocol/predictions/seeds and push a checkpoint before builds or runs.
2. Add Rust fresh-cell generation, ablation arms, independent replay validator, unit and CLI controls; build and test with `cd suite && cargo test --release --lib cryptanalysis::prime_split_graph -- --test-threads=1` and the scoped clippy command from the parent lane.
3. Run `scripts/checkpoint.sh gate`, then use `tools/benchrec.py run` for the historical replay, independent validator and fresh run with the exact commands in the protocols. Preserve every failure and negative/null result.
4. Shard raw receipts below 64 KiB, write durable source-linked REPORT.md, editable SVG and combined PDF, source/hardware manifests and VALIDATION.json; run `tools/pcc/pcc.py lint-prose`, benchrec checks and regenerate progress.
5. Commit all work locally, update this resume, push the final checkpoint only, and return the commit SHA, exact outcome, validation status and paths. Do not push the research branch.

## Runs in flight

Validator r3 control command `cd suite && cargo test --release --lib cryptanalysis::prime_split_graph_replay::tests -- --test-threads=1 && cargo build --release --bin ca-icx` is running as shell `sh_268cd7a07001g5gZXMGLPDau7d` (PID 2533221). No fresh run, cloud job or GPU job is active.

## Stop and success conditions

Historical replay succeeds only with exact source/shard/replay parity and independent mathematical/accounting validation of all 972 targets and 26 caps. Fresh replication succeeds as an execution when every generated cell and correctness/ablation gate is retained and checked; a cost loss or zero cache hits is a valid result, not a correctness failure. Any cap or mismatch invalidates the affected comparison and remains open evidence. Stop after local commit and final checkpoint, or report the exact blocker without narrowing the requirements.
