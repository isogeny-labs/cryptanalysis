# Track 26 two-large-prime S3 gain-graph independent replay protocol

**Status:** frozen before compilation, target generation, or measured execution on 2026-12-11. All outcomes and numerical statements from this study are `[pcc:unverified]`.

## 1. Question and scope

Independently replay the Track 26 two-large-prime (2-LP) Semaev `S_3` signed gain-graph result before changing any schedule or algorithm. Then compare the existing 0-LP, 1-LP, two-stage 2-LP, target-embedded 2-LP, and strong same-target Pollard-rho implementations on one fresh public-target panel under one resource envelope.

This is a public synthetic toy-curve benchmark, not an attack on a production key. No tuning of `B`, `L1`, `L`, summation-polynomial evaluation, graph reduction, LA, or descent is permitted in this task. No universal lower bound and no cube-root ECDLP claim is permitted. In particular, any model-specific `3/4` statement remains confined to the model in which it was derived.

## 2. Frozen source and historical evidence

- Integrated base commit: `4243f4d4080ea2eba3ee2d27eeb45791501ba3df`.
- Original C engine: `research/prime_ecdlp_cuberoot_ic_20261209/src/phase6_42bit_montgomery_2lp_ic.c`, SHA-256 `d062f6301b3eb8c8552146ac1beef85e893dcc18dfe3c2bc422849ec6346a923`.
- Original arithmetic/LA header: `research/prime_ecdlp_cuberoot_ic_20261209/src/ec_wiedemann_core.h`; its digest is pinned in `FREEZE.json`.
- Original curve registry: `research/prime_ecdlp_cuberoot_ic_20261209/src/ordinary_curves_phase6.h`; its digest is pinned in `FREEZE.json`.
- Historical rows: `research/prime_ecdlp_cuberoot_ic_20261209/data/track26_42bit_2lp_pure_ic.jsonl`, SHA-256 `8c74b04aa17c59c4c00f1e1adae11cc994e245960a596c694298ffe1314f5dc0`.
- Baseline requirement: `research_notes/prime_field_relation_execution_20261210/baseline_inventory.md`, section 4 item 2.
- Strong rho: the repository C library's `ca_rho_solve`, with its parallel Teske adding walk, negation map, distinguished-point table, batched inversion, cycle handling, and exact scalar replay. The source digest and linked executable digest are pinned in the run receipts.

The fresh harness may add input/output, per-phase timers, resource receipts, external target-coordinate input, and failure capture. It must include the original C translation unit without changing its algorithmic functions. Existing target-descent worker selection is preserved and reported; every arm has the same 12-worker maximum envelope.

## 3. Instances and arms

Use all 26 entries of `ORDINARY_CURVES_P6`, spanning the original 16–42-bit panel, in registry order. Five fresh targets are generated for every curve. Target indices are `0..4` everywhere.

| Arm | Original engine / reference | Original applicability retained |
|---|---|---|
| `0lp` | `PureIC_S3_FullFB_Baseline`, mode 0 | run only when `n <= 35,000,000` and the original schedule constructs a base |
| `1lp` | `PureIC_S3_1LP_GainGraph`, mode 1 | run only when `n <= 9,000,000,000` and the original schedule constructs a locus |
| `2lp` | `PureIC_S3_2LP_GainGraph`, mode 2 | all curves where the original schedule constructs a locus |
| `embed2lp` | `PureIC_Cold_2LP_TargetEmbed` | all curves where the original schedule constructs a locus |
| `rho` | `ca_rho_solve` | all curves and targets |

An original applicability skip is recorded as `not_applicable`, not as a success, failure, or zero cost. No arm is silently dropped. The 0-LP and 1-LP schedules are not extrapolated beyond their original limits.

For `0lp`, `1lp`, and `2lp`, locus construction, G-only relation collection, graph compression, final LA, core-log verification, LP back-substitution, and compact known-scan construction are performed once per curve/arm. Each of the five targets then has a separate online descent and scalar replay. For `embed2lp`, the locus is reusable, but the target-embedded graph, compressed matrix, LA, and recovery are rebuilt for every target. Rho is run independently on every target with no cross-target DP table or other shared collision work.

## 4. Fresh public targets and randomness

`seed_manifest.json` is part of this freeze. The master seed is exact-width hexadecimal `0xA1C0512AB7A9BDEF`, generated before outcomes. SHA-256 is the stable KDF; SplitMix64 is used only by the original C fixture/solver streams. The manifest records every logical stream and all derived seeds.

For each `(curve, target_index)`, the evaluator derives a target stream by SHA-256 over the manifest's versioned domain string, curve name, and target index. The first eight digest bytes are interpreted little-endian as the SplitMix64 initial state. One SplitMix64 output gives the synthetic scalar `d = output mod (n-2) + 1`; the evaluator constructs `Q=[d]G`. Only `(curve identity, target index, Q.x, Q.y)` enter `public_targets.jsonl` and solver inputs. The scalar is retained only in evaluator custody for fixture verification and is never compared by the solver.

The original G-only relation seeds and original Wiedemann seeds are unchanged. Original two-stage descent streams are reproduced by advancing the original mode-specific `seed_q` schedule while discarding its historical scalar fixture; the externally supplied fresh `Q` is the only target input. Target-embedded relation streams retain the original formula with challenge indices `0..4`. Rho receives an independent SHA-256-derived per-target walk seed. A/A repetitions intentionally reuse the full public input and algorithm seed; they are repeatability checks, not independent samples.

## 5. Controls, order, and reproducibility

1. **Historical replay:** compile and run the unmodified original engine through 42 bits. Compare row coverage, applicability, embedded scalar assertions, operation/wall scaling, and failures with the historical rows. The unchanged JSONL omits target coordinates and recovered scalars, so independent coordinate-only replay is supplied by the fresh harness rather than falsely attributed to historical rows. Integer relation counts need not match bitwise where the original parallel early-stop schedule is nondeterministic; this is declared in advance.
2. **Fresh panel:** all arms consume exactly the same five public points per curve. No target is rerolled or excluded after an outcome.
3. **Positive fixture control:** the evaluator checks every target on-curve, in the order-`n` subgroup, and equal to its custodial `[d]G`; every solver answer is independently replayed as `[x]G=Q` using coordinates only.
4. **A/A control:** repeat fresh `2lp` and `rho` on `nist_a3_L30` with identical points and seeds. Report paired wall and CPU deltas as repeatability/noise evidence, not independent replication.
5. **Order:** fresh cells are counterbalanced by curve parity. Even registry indices use `rho,0lp,1lp,2lp,embed2lp`; odd indices use the reverse. Applicable cells that fail or time out remain in place. The A/A repeat follows the first corresponding cell.
6. **Replay check:** at least `nist_a3_L30` for every applicable arm is rerun with the frozen manifest. Mathematical answers and public target coordinates must match exactly; operation counts are compared and any parallel early-stop difference is reported. Timing is not required to match bitwise.

## 6. Resource envelope and admission

- Host: the shared Linux host named in `hardware.json`; one exposed NUMA node.
- Affinity: logical CPUs `0–11` for every measured process. This controls placement but does not reserve cores.
- Worker cap: 12 for every arm. Existing IC worker-selection policy and actual rho/IC worker counts are recorded.
- Per-fresh-cell wall timeout: 300 seconds. The complete unchanged-source historical replay has a 3600-second outer timeout.
- Address-space limit: 12 GiB per process; no swap or OOM is converted into a zero cost.
- Compiler: originally Clang `-O3 -Wall -Wextra -Werror -pthread`, no fast-math, with `-lm`; pre-outcome `AMENDMENT-20261211.md` substitutes the available GCC 15.2.0 with identical flags because Clang is absent. The C rho library uses the frozen Release configuration recorded in the receipts.
- No warmup targets and no target sharing between rho solves. Original replay precedes fresh measurements. Fresh cell order is fixed as above. `[pcc:unverified]`
- This shared, non-isolated host earns only **L0 exploratory CPU diagnostics**. No Tier 0/Tier 1 or qualified wall-time speedup is claimed. Operation counts and correctness checks are reported separately. `[pcc:unverified]`

`hardware.json` records CPU, caches, kernel/OS, virtualization, cgroups, memory technology as unknown unless independently exposed, affinity, NUMA, throttling, co-runner limits, tool versions, GPU inventory, and the explicitly CPU-only execution status. Each cell receipt records wall time, process user/system CPU time, peak RSS, workers, exit/timeout status, command, source/executable hashes, and output hashes.

## 7. Charged accounting boundaries

All phase timers use monotonic wall time. Process CPU and peak RSS supplement rather than replace wall time.

For two-stage IC:

- `setup_ms`: curve/harness setup charged to cold cost.
- `locus_ms`: complete algebraic locus/base construction and lookup allocation.
- `relation_ms`: all query initialization, failed probes, every `S_3` evaluation, EC stepping, large-prime graph insertion, signed DSU compression, incremental rank/matrix-row construction, and worker drain. Locus time is excluded to avoid double counting.
- `la_ms`: final sparse/Wiedemann LA.
- `post_la_ms`: all core-log verification, LP back-substitution, LP spot checks, known-mask/log arrays, and compact scan construction.
- Per-target `descent_ms`: all target-dependent query generation, failed probes, `S_3` evaluations, and descent until a scalar is recovered.
- Per-target `replay_ms`: independent `[x]G` and coordinate equality check.

For each target, `online_ms = descent_ms + replay_ms`. Supplementary one-target cold cost is `setup + locus + relation + la + post_la + online`; shared setup is not divided by five. A separate five-target warm total may be reported only as supplementary and never as the headline single-target result.

For target-embedded 2-LP, `online_ms = relation + la + post_la/recovery + replay` for one target, with all failed probes and graph/matrix work included; `cold_ms = setup + locus + online`. There is no zero-cost descent field: target recovery is in the embedded LA column.

For rho, the online interval starts immediately before target-dependent `ca_rho_solve` setup and ends after independent scalar replay. Group setup and public input decoding are outside the timer. `group_ops`, DP entries, table bytes, restarts, threads, library-reported seconds, and replay operations are retained. No multi-target or precomputation rho reference is substituted.

Existing `fp_muls`, `fp_invs`, `fn_muls`, EC additions, trials, `S_3` evaluations, hit classes, graph merges/pins/cycles, row counts, and LA counts are retained. If an existing counter omits DSU or another operation class, that omission is explicitly marked; wall time still charges the complete phase. A missing phase makes a total unknown, never zero.

## 8. Outcomes, fits, and decision

Preserve every raw row, applicability skip, failed command, assertion abort, timeout, OOM, invalid scalar, and A/A delta. Do not replace failed cells with smaller instances.

For each IC arm, fit OLS `log2(cold_total_fp_muls) = a + alpha log2(n)` on completed verified curve means, both over all available points and over the original asymptotic `bits >= 20` subset. Also fit cold and online wall slopes, marking them L0 exploratory. Fit rho group-operation and online-wall slopes separately; do not mix field multiplications with group operations. Report point counts, slope, standard error, 95% normal-approximation interval, and `R^2`, with small-sample limitations. Missing counter coverage is stated beside any fit. `[pcc:unverified]`

The historical replay supports the original result only if all reported recovered scalars pass coordinate replay and both 2-LP asymptotic-20+ cold-multiplication slopes lie in the preregistered broad replay interval `[0.70, 0.80]`. The fresh panel separately tests whether that behavior persists on fresh targets. Any correctness failure blocks confirmation. A slope outside the interval is a regression/inconclusive replay, not a license to tune in this task.

Report per-target `rho_online_ms / IC_online_ms` only as an unqualified L0 ratio, with failures retained and no speedup claim. Report each IC arm's distance to rho on identical points. Neither a model-specific `3/4` floor nor a cube-root assertion is a conclusion of this study. `[pcc:unverified]`

## 9. Artifacts and exact next action

The protocol, predictions, seed manifest, public targets, source pins, candidate/workload manifests, hardware manifest, raw receipts, analysis, `REPORT.md`, `REPORT.svg`, and `REPORT.pdf` live under this directory. Durable notes go to `research_notes/prime_field_relation_next_20261211/two_lp_replay.md`. Benchmark execution is wrapped by `tools/benchrec.py`; its record and regenerated progress output are retained as required. Raw files larger than repository limits go to the artifact store with manifests rather than Git.

After the replay, the exact next action is selected by the frozen decision: if correctness and the broad slope criterion survive, open a **new** paired protocol for `B,L1,L` tuning; otherwise repair or isolate the replay discrepancy and do not tune the unreplicated schedule. This task stops before tuning.
