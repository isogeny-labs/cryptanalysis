# Track 26 two-large-prime S3 gain-graph independent replay

**Outcome: CONFIRMED (broad replay criteria).** All numerical results are `[pcc:unverified]`. Wall-time ratios are L0 exploratory on a shared host, not admitted speedups. No universal `3/4` floor or cube-root ECDLP claim is made.

## Question and frozen design

Replay the unchanged Track 26 engine, then compare existing 0-LP, 1-LP, two-stage 2-LP, target-embedded 2-LP, and strong same-target rho on 26 public synthetic curves and five fresh public points per curve. The original algorithmic translation unit is included unchanged; the harness adds coordinate input, accounting, and receipts only. No `B,L1,L` tuning was performed.

Base commit: `4243f4d4080ea2eba3ee2d27eeb45791501ba3df`. Public panel: 130 targets, SHA-256 `e51f16229c0adf596e6b97ab501df9ff495b979bb2e8872037e0693e89cdadb5`. Protocol, predictions, seed manifest, candidate IDs, workload IDs, and hardware are linked from this directory.

Benchrec record: `benchmarks/records/20261212T0225Z-track26-two-lp-replay.json`; 556 raw files are indexed there and in the compressed `RAW_MANIFEST.json.xz`. The record closed as measured and the benchrec gate passed, but this metadata does not verify mathematical claims.

Large JSON evidence is stored as `candidate_manifests.json.xz`, `analysis.json.xz`, `RAW_MANIFEST.json.xz`, and `seed_manifest.json.xz`. `ARTIFACT_LOCATIONS.json` pins both original and compressed SHA-256 values. Restore with `xz -dc FILE.xz > FILE` before running the existing analysis scripts. No measurement was changed by this packaging step.

## Coverage and correctness

| Arm | Expected completed targets | Actual completed targets |
|---|---:|---:|
| 0lp | 75 | 75 |
| 1lp | 105 | 105 |
| 2lp | 130 | 130 |
| embed2lp | 130 | 130 |
| rho | 130 | 130 |

Historical unchanged replay: 88 rows versus 88 historical rows; applicability coverage equal = `True`. Its embedded assertions checked 576 targets, but the unchanged JSONL omits coordinates/scalars and therefore is not independent coordinate-only evidence.

Fresh/A/A/replay evaluator scalar mismatches: **0**. Failed or invalid cells: **0**. Every fresh completed row also carries the C coordinate-only `[x]G=Q` check; the evaluator compared the recovered scalar to its custodial fixture after execution.

## Fitted cold-multiplication slopes

OLS is `log2(cost) = intercept + slope log2(n)`, with one mean per curve. Intervals are normal-approximation 95% intervals, not proof of asymptotics. Fresh charged totals add post-LA and scalar-replay counts; locus and DSU-internal modular operations remain incompletely counted, so these are not complete operation-count upper bounds.

| Arm | Historical reference, bits≥20 | Unchanged replay, bits≥20 | Fresh panel, bits≥20 |
|---|---|---|---|
| 0lp | 1.0281 [0.8778,1.1784]; R²=0.9574; n=10 | 0.9754 [0.8612,1.0896]; R²=0.9722; n=10 | 1.0691 [1.0070,1.1313]; R²=0.9930; n=10 |
| 1lp | 0.8477 [0.8180,0.8773]; R²=0.9956; n=16 | 0.8521 [0.8298,0.8743]; R²=0.9975; n=16 | 0.8573 [0.8338,0.8808]; R²=0.9973; n=16 |
| 2lp | 0.7568 [0.7478,0.7658]; R²=0.9993; n=21 | 0.7626 [0.7534,0.7719]; R²=0.9993; n=21 | 0.7598 [0.7513,0.7683]; R²=0.9994; n=21 |
| embed2lp | 0.7496 [0.7403,0.7589]; R²=0.9992; n=21 | 0.7542 [0.7451,0.7633]; R²=0.9993; n=21 | 0.7528 [0.7436,0.7620]; R²=0.9993; n=21 |

### Fresh wall and rho slopes (separate units)

| Arm | Cold wall slope, bits≥20 | Online wall slope, bits≥20 | Rho group-op slope, bits≥20 |
|---|---|---|---|
| 0lp | 0.8018 [0.6689,0.9347]; R²=0.9459; n=10 | 0.5305 [0.3280,0.7330]; R²=0.7672; n=10 | — |
| 1lp | 0.5927 [0.5296,0.6558]; R²=0.9603; n=16 | 0.4904 [0.4325,0.5483]; R²=0.9516; n=16 | — |
| 2lp | 0.5478 [0.4973,0.5983]; R²=0.9597; n=21 | 0.4970 [0.4620,0.5320]; R²=0.9761; n=21 | — |
| embed2lp | 0.5401 [0.4931,0.5871]; R²=0.9639; n=21 | 0.5761 [0.5548,0.5974]; R²=0.9933; n=21 | — |
| rho | — | 0.3477 [0.3031,0.3922]; R²=0.9248; n=21 | 0.4326 [0.4108,0.4545]; R²=0.9875; n=21 |

## Same-target online comparison

For each IC target the ratio is `rho_online_ms / IC_online_ms`; values above 1 would mean lower IC wall time, and values below 1 mean lower rho wall time. These are unqualified L0 observations, not a speedup claim. `[pcc:unverified]`

| IC arm | Paired targets | Geometric mean rho/IC | Minimum | Maximum |
|---|---:|---:|---:|---:|
| 0lp | 75 | 2.3737 | 0.2422 | 150.5280 |
| 1lp | 105 | 1.9906 | 0.0575 | 271.3527 |
| 2lp | 130 | 1.7307 | 0.0299 | 526.5204 |
| embed2lp | 130 | 0.0304 | 0.0005 | 11.2393 |

### Supplementary cold IC versus same-target rho

`IC_cold_ms / rho_cold_ms` is the fully charged one-target cold distance; values above 1 favor rho. This prevents reusable two-stage setup from disappearing behind the online metric.

| IC arm | Paired targets | Geometric mean IC cold/rho | Minimum | Maximum |
|---|---:|---:|---:|---:|
| 0lp | 75 | 51.7862 | 1.4046 | 630.1981 |
| 1lp | 105 | 39.3421 | 0.2585 | 1378.8751 |
| 2lp | 130 | 49.3683 | 0.2327 | 2177.7439 |
| embed2lp | 130 | 47.4245 | 0.1148 | 2069.7154 |

The two-stage online advantage on some cells coexists with a geometric-mean fully charged cold cost 49.3683× rho; this is not a sub-rho cold result.

## Supplementary cold IC-vs-IC comparison

Ratios below 1 favor the numerator arm. Setup is charged once per single-target cold row, never divided across the five-target panel.

| Comparison | Curve points | Geometric mean | Minimum | Maximum |
|---|---:|---:|---:|---:|
| 2lp_over_0lp | 15 | 0.1386 | 0.0426 | 0.4308 |
| 2lp_over_1lp | 21 | 0.6570 | 0.2611 | 1.3099 |
| embed2lp_over_1lp | 21 | 0.6200 | 0.2133 | 1.1777 |
| embed2lp_over_2lp | 26 | 0.9249 | 0.7684 | 1.2917 |

The improvement is not uniform: 2-LP/1-LP reaches 1.3099 and embedded/two-stage 2-LP reaches 1.2917, so some paired curves regress. `[pcc:unverified]`

## Fully charged phase accounting

Each row is the mean at that arm's largest applicable rung. `relation` includes every S3 evaluation, failed probe, graph construction/compression, and compressed matrix construction. `post-LA` includes log verification/back-substitution/scan preparation. Online includes scalar replay. Peak RSS is the maximum observed among the five target rows.

| Arm | Curve | Locus ms | Relation ms | LA ms | Post-LA ms | Descent ms | Replay ms | Online ms | Cold ms | Peak RSS KiB | Workers (relation/online) |
|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| 0lp | mont_c25519_L27 | 16.045 | 303.204 | 8.858 | 0.601 | 0.683 | 0.002 | 0.685 | 329.400 | 3192 | 12/1 |
| 1lp | mont_c25519_L36 | 447.408 | 2467.986 | 1.639 | 0.673 | 22.629 | 0.005 | 22.634 | 2940.349 | 3660 | 12/12 |
| 2lp | 42-bit mean (2 curves) | 1373.252 | 39583.481 | 0.092 | 51.937 | 348.668 | 0.007 | 348.675 | 41357.450 | 82556 | 12/12 |
| embed2lp | 42-bit mean (2 curves) | 1455.905 | 34510.132 | 0.098 | 0.079 | 0.000 | 0.007 | 34510.315 | 35966.233 | 76580 | 12/12 |
| rho | 42-bit mean (2 curves) | 0 | 101.689 (rho solve) | — | — | — | 0.004 | 101.694 | 101.915 | 51824 | 12/12 |

## Failures, A/A, and replay

- No failed, timed-out, OOM, invalid, or evaluator-mismatched cell was recorded. Original applicability skips are not failures and remain visible in raw rows.

A/A rows: 10; scalar equality `True`, coordinate equality `True`. Replay rows: 20; scalar equality `True`, coordinate equality `True`. Repeated seeds are repeatability checks, not independent samples.

## Interpretation and limits

- The fits concern this finite toy panel and the original implementation/model. A model-specific `3/4` statement is not a universal lower bound on prime-field PDP, and no cube-root behavior is claimed.
- IC field multiplications and rho group operations are different units and are never mixed. Wall ratios are exploratory because CPUs were affined but not reserved, frequency was not fixed, and co-runners were uncontrolled.
- Locus/base construction and all requested phases are charged in wall time. Existing counters omit some locus and DSU-internal modular operations; the report does not convert the partial multiplication total into a complete operation bound.
- Target-embedded online cost includes its target-dependent relation graph, compressed matrix, LA, verification, and scalar replay. Two-stage online cost includes descent and replay only after reusable logs exist; supplementary cold cost includes all setup.
- No canonical graph source was modified. The historical Track 26 tables/graph claims were checked as producer evidence; this new finite replay adds only this directory's REPORT.svg/PDF and does not rewrite historical figures.
- No result is promoted by a benchrec record or by this producer-side replay. All remain `[pcc:unverified]`.

## Exact next action

Open a new, separately frozen paired protocol for `B,L1,L` tuning; do not treat this replay itself as tuning or as evidence of sub-rho performance.

## Sources checked

- Local primary source/data: `research/prime_ecdlp_cuberoot_ic_20261209/` and `research_notes/prime_field_relation_execution_20261210/baseline_inventory.md` §4 item 2.
- Research KB catalog revision `d47bbc4827ae4884b5df841f6110b2f2` (last refresh 2026-11-20, predating Track 26): `source:e3470db840e3ebe4e73b1c96564f3dc5` (`crypto-autoresearcher:ledger/proposals/IDEA-20261011-6bdbe2.yaml`, evidence_level none) and `source:4599364b40231216372d4d14a5c619bb` (`crypto:docs/ic/IC_TECHNIQUE_INTEGRATION_20261012.md`). These informed controls but do not verify Track 26. Searches included the negative form `no matched same target rho two LP S3`; a catalog miss is not evidence of absence.
- Strong rho implementation: `src/rho.c`, `include/cryptanalysis/ca_rho.h`; exact executable/library hashes are in `FREEZE.json` and cell receipts.

## Reproduction

```sh
python3 derive_seeds.py
python3 generate_panel.py
python3 make_manifests.py
# Build commands and per-cell commands are pinned in raw/*/receipt.json and FREEZE.json.
python3 run_panel.py --stage historical-r0
python3 run_panel.py --stage fresh-r0
python3 run_panel.py --stage replay-r1
python3 analyze.py
python3 report.py
```
