# Resume: cryptanalysis @ research/prime-field-split-graph-sharing-20261211

## Goal

Continue prime-field PDP lane 1 with the exact degree-preserving discriminator: share the common `g1,g2` DRL normal forms and duplicate secant reconstruction/group replay across the four original sign branches without forming `h^2-L^2`. Reuse the frozen F83/d3, F101/d4, F127/d5 cells, the F17 diagnostic, and all 26 historical cap controls. Require exact roots, witnesses, relation rank/recovery and replay, plus strictly lower charged candidate totals than same-base dense at F83 and F101 while retaining the strict F127 gain. Otherwise record the scoped obstruction. Do not promote to higher arity. Deliver lane-local notes, source-linked REPORT.md, editable SVG, combined PDF, raw evidence and a local commit. No PR, research-branch push, PCC claim, paid cloud, or docs/ACTIVE.md edit; the parent owns tracking.

## Lead / hypothesis

The prior lane-1 product arm formed degree-doubling sign-blind equations and lost to dense at F83 and F101 but won at F127. The successor computes one complete common `g1,g2` basis per base/target, completes each original branch separately from that basis and its remaining saved generators, verifies roots against every original generator, and caches secant work only by full `(x,z,m)` after cross-branch metadata equality checks. Predictions are frozen in `research/prime_field_relation_next_20261211/split_graph/PREDICTIONS.md`: exact parity is mandatory; common-work reduction below original is predicted; strict candidate wins over dense at all three prospective cells are predicted but remain an unfalsified acceptance gate. Zero secant cache hits is valid. All results are `[pcc:unverified]`.

## Spec

Frozen protocol: `research/prime_field_relation_next_20261211/split_graph/PROTOCOL.json`. Predictions: `PREDICTIONS.md` beside it, SHA-256 `0503fd30c71f0162ee50853d90a78b77184d32ec0d45eb998605d3a78c4abe22`. Seed manifest: `SEEDS.json`, SHA-256 `653215fc6e64322efa71520ee23c8a561207abecf0b31c9c7e2839792740ede1`; deterministic historical seed 315 is provenance only, with no PRNG or new sampling. Exact input manifest: `inputs.json`, SHA-256 `5c6b83767bc68fa7c41638f51b8dfb5d2a3b0e2a30bedf4d6c99c9335ac7c0dd`, byte-identical to lane 1. Frozen run root: `/tmp/opencode/prime-field-lane1/runs/run-20261031T201044Z`. Prior r3 summary SHA-256 is `5baf3a2cfd78031b0261cdfcc683b74fa6f020f0ff61767040edf52fabe620a7`. Implementation is `suite/src/cryptanalysis/prime_split_graph.rs`; base revision is integrated commit `4243f4d40`.

## State

Pre-outcome: protocol, predictions, seed manifest and copied input pins are frozen. The Rust successor is formatted and built; all 12 lane controls, 14 existing F4 controls and the CLI control pass. Scoped clippy passes; full strict clippy fails only on the same 33 unrelated pre-existing errors, with zero lane errors. Development compile/fixture/clippy failures are preserved in `source-lock.json`. Binary SHA-256 is `293d3ceecfeacd22140d6ad5d1c8f81e9c19ecf7df6f7d1bd273be90c72526a3`; source hashes are in `source-lock.json`. No scientific panel outcome exists. The separate worktree is `/home/adamburan/work/wt-prime-field-split-graph-sharing-20261211` on local branch `research/prime-field-split-graph-sharing-20261211`. Conductor conflict checks with only the successor scopes returned `allow`; `coord_start_work(attach_to=T-173)` returned internal errors, as in the prior lane, so no valid lease is claimed. This is an administrative gap, not a mathematical result. Bench record `benchmarks/records/20261212T0234Z-prime-split-graph-degree-preserving-r1.json` is initialized and open; no measured command has run.

## Next steps

1. Completed before the panel: targeted rustfmt, 12 lane controls, 14 existing F4 controls, the CLI control, scoped clippy and release build. Full strict clippy retains 33 unrelated pre-existing errors. Source/binary hashes are in `source-lock.json`.
2. Execute the exact planned command in `PROTOCOL.json` under `tools/benchrec.py run` with record `benchmarks/records/20261212T0234Z-prime-split-graph-degree-preserving-r1.json`, one worker, 3600-second timeout and 4-GiB address-space limit. Raw output is `/tmp/opencode/prime-field-split-graph-sharing-20261211/results-r1.json`; never overwrite it. Any retry requires a new output and record.
3. Inspect all cells and guards. Shard the raw receipt with storage-only glue adapted from lane 1, retaining every target and all 26 cap records in deterministic xz shards below 64 KiB plus a summary. Add raw files and exact count/ratio/rank metrics to benchrec, close the record measured only if the command succeeds, and regenerate progress files. Record L0 non-isolated CPU status and no wall-time claim.
4. Write `research_notes/prime_field_relation_next_20261211/split_graph.md`, `research/prime_field_relation_next_20261211/split_graph/REPORT.md`, editable `split_graph.svg`, and combined `REPORT.pdf`. State per-cell candidate/dense/original/product totals, stage costs, cache counts, exact roots/witness/rank/replay status, and the precise obstruction if any acceptance inequality fails. Commit locally and push a final checkpoint; return SHA, outcome and next action to the parent.

## Runs in flight

No process, cloud job, GPU job, or experiment is in flight. No measured run has started. The only planned measured launcher is the `tools/benchrec.py run` command frozen in `PROTOCOL.json`; its output and log paths are listed there and above.

## Stop and success conditions

Success requires all four frozen cells and all 26 cap controls to execute; every arm's roots, witnesses, relation sets, rank, recovered logs and semantic replay to pass; historical r3 candidate accounting controls to match; and degree-preserving candidate charged totals strictly below same-base dense at F83/d3, F101/d4 and F127/d5. Any failure, undetermined case or mismatch invalidates the affected comparison and is retained. If an inequality fails, stop this variant with the exact per-cell/stage obstruction and do not promote it. Stop after notes, SVG, combined PDF, evidence, bench record and local commit are complete and a final checkpoint is pushed. No higher-arity run, operational target, paid cloud, PR/branch push, or PCC claim is authorized.
