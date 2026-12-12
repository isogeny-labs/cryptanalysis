# Split-graph independent replay and fresh same-arity ablation

**Status: historical replay passed; fresh execution completed; all outcomes `[pcc:unverified]`.** This is a two-summand exact field-operation component study, not a wall-time speedup, end-to-end IC1 result, Pollard-rho comparison, sub-rho claim, asymptotic law, or higher-arity result.

## Frozen scope and inputs

The [replay protocol](REPLAY_PROTOCOL.json), [fresh protocol](PROTOCOL.json), [predictions](PREDICTIONS.md), [seed manifest](SEEDS.json), and [hardware manifest](hardware.json) were committed/checkpointed before the measured runs. The historical source archive was hydrated from the sibling checkout's verified artifact cache after its SHA-256 matched `dce970f8e8808f35e19ba8a13082d0ed0486dd34b8018e48868bbc763cfa27b2`. No historical evidence file was edited. `[pcc:unverified]`

The fresh cells are fixed as p131/d3, p137/d4, and p149/d3, with domain-separated SHA-256 streams and all affine targets of each newly selected public toy curve. The fixed and reversed no-cache arms isolate branch-completion ordering; fixed/reversed cached arms isolate full-root secant reuse. Common normal-form, branch-completion, witness, rank, setup, hash, group, and cache counters are retained separately. `[pcc:unverified]`

## Independent historical replay

The source receipt and fresh replay were byte-identical at SHA-256 `18fcf7fb0865798b56ca9c76d54ac096d4fb64fa3a69df746318908b27534f4b`. The independent Rust validator reconstructed 66 shards and checked **972** target runs and **26** historical caps. It did not execute the producer's Python validator. `[pcc:unverified]`

The validator independently checked expected root sets, original-generator vanishing, curve membership, signed secant witnesses, affine group replay, ordered relation digests, exact RREF rank/recovery, representative replay rank maps, public-generator scalar replay, aggregate counter identities, and exact replay of charged counters. The 26 historical records remain censored and unchanged. This is local independent replay evidence, not a signed PCC verdict. `[pcc:unverified]`

| Cell | Geometry | Dense | Original | Degree-preserving | Degree/dense | Degree/original | Rank |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: |
| toy-p17-d2 | candidate | 104540 | 86668 | 83884 | 0.802411 | 0.967877 | 4 |
| toy-p17-d2 | control | 92886 | 152719 | 148463 | 1.598336 | 0.972132 | 4 |
| fp83-d3 | candidate | 982449 | 785701 | 739259 | 0.752466 | 0.940891 | 6 |
| fp83-d3 | low-x | 999533 | 1708361 | 1615109 | 1.615864 | 0.945414 | 6 |
| fp83-d3 | hash-x | 1025824 | 1682115 | 1588221 | 1.548239 | 0.944181 | 6 |
| fp101-d4 | candidate | 3192250 | 2103012 | 1989350 | 0.623181 | 0.945953 | 8 |
| fp101-d4 | low-x | 3119579 | 4712761 | 4523693 | 1.450097 | 0.959882 | 8 |
| fp101-d4 | hash-x | 3165332 | 4779282 | 4594894 | 1.451631 | 0.961419 | 8 |
| fp127-d5 | candidate | 8967524 | 5185184 | 4910984 | 0.547641 | 0.947119 | 10 |
| fp127-d5 | low-x | 8756587 | 12250513 | 11840156 | 1.352143 | 0.966503 | 10 |
| fp127-d5 | hash-x | 8794169 | 12296921 | 11886592 | 1.351645 | 0.966632 | 10 |

The table reads the digest-pinned aggregate shard. Complete integer totals, stage counters, roots, witnesses, ranks, logs, and relation digests are in [replay-r1-summary.json](replay-r1-summary.json) and its deterministic evidence shards. `[pcc:unverified]`

## Fresh-cell outcomes

Fresh execution completed 3 cells and recorded 1326 target runs. Correctness=True; relation parity=True; scalar replay=True; ablation identities=True. `[pcc:unverified]`

| Cell | Geometry | Dense | Original | Common fixed/no cache | Common fixed/cache | Common/dense | Common/original | Cache hits |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| fresh-p131-d3 | candidate | 1517392 | 1407049 | 1321298 | 1321298 | 0.870769 | 0.939056 | 0 |
| fresh-p131-d3 | low-x | 1481969 | 2782355 | 2614737 | 2614737 | 1.764367 | 0.939757 | 0 |
| fresh-p131-d3 | hash-x | 1490784 | 2791801 | 2622738 | 2622738 | 1.759301 | 0.939443 | 0 |
| fresh-p137-d4 | candidate | 3843670 | 2956639 | 2788208 | 2788208 | 0.725403 | 0.943033 | 0 |
| fresh-p137-d4 | low-x | 3822341 | 6170728 | 5901678 | 5901678 | 1.543996 | 0.956399 | 0 |
| fresh-p137-d4 | hash-x | 3817343 | 6146970 | 5876100 | 5876100 | 1.539317 | 0.955934 | 0 |
| fresh-p149-d3 | candidate | 1644804 | 1657036 | 1552015 | 1552015 | 0.943587 | 0.936621 | 0 |
| fresh-p149-d3 | low-x | 1669634 | 3273928 | 3069265 | 3069265 | 1.838286 | 0.937487 | 0 |
| fresh-p149-d3 | hash-x | 1670549 | 3292682 | 3088209 | 3088209 | 1.848619 | 0.937901 | 0 |

Every fresh row is reported, including nongraph controls and any negative/null cost result. A positive ratio above one is a loss against dense; zero cache hits are a valid null result. No fresh-cell sign is promoted to a scaling or end-to-end claim. `[pcc:unverified]`

| Fresh cell | Curve slug | Order | Targets | Curve/graph attempts | Generated systems SHA-256 |
| --- | --- | ---: | ---: | ---: | --- |
| fresh-p131-d3 | icv1-fp8-tm7-dcf71302 | 139 | 138 | 39/4 | `6089769c4279ba86555b8ada275280947cd8cb8013bd6d2945a36c9f95078c11` |
| fresh-p137-d4 | icv1-fp8-tm1-f34282e5 | 139 | 138 | 10/3 | `0afc86cabe112f903906855cc4b1a7729323577a70c3fe1f8137f664742f036d` |
| fresh-p149-d3 | icv1-fp8-tm17-a9931dc8 | 167 | 166 | 13/1 | `e7450f6f682b0be41c7dd7238443ce58b8a787280a1eb8641225d116c698fd9d` |

All three selected curves differ from the historical curves and use fresh target populations. Construction failures would remain visible in this table and the raw receipt. `[pcc:unverified]`

| Candidate cell | Common normal forms | Branch completions/extraction | Witness | Rank/recovery | Fixed total | Cache hits |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| fresh-p131-d3 | 12274 | 1218426 | 5448 | 2430 | 1321298 | 0 |
| fresh-p137-d4 | 13386 | 2691644 | 11328 | 4631 | 2788208 | 0 |
| fresh-p149-d3 | 16094 | 1455473 | 5712 | 2010 | 1552015 | 0 |

### Ablation accounting

For each geometry, the receipt compares fixed versus reversed no-cache totals, fixed/reversed cache identities, and fixed versus reversed cached totals. The common-normal-form and branch-completion operation objects are stored per target and aggregated per arm. The exact cache effect is required to equal the witness-operation difference; any failure invalidates the affected comparison. `[pcc:unverified]`

## Validation, commands, and failures

The exact measured commands are recorded under `benchmarks/records/`: the successful replay is `20261212T0507Z-prime-split-graph-independent-replay-r2.json`, with independent validator `20261212T0550Z-prime-split-graph-independent-validator-r3.json` (validator r1/r2 are preserved as invalid F17-index and derived-f64 comparison failures) and fresh run `20261212T0429Z-prime-split-graph-fresh-ablation-r1.json`. The earlier `20261212T0429Z-prime-split-graph-independent-replay-r1.json` is preserved as an invalid pre-receipt hash-pin failure. The [source lock](source-lock.json) pins source files, binary, toolchain, checks, and preserved development failures. The [fresh storage validation](FRESH_VALIDATION.json) checks lossless shard reconstruction only; mathematical guards come from the Rust receipt. `[pcc:unverified]`

The initial development build failed on two type errors and was corrected before the accepted run. A broad rustfmt check exposed unrelated pre-existing formatting drift; those unrelated edits were reverted. Direct AWS access lacked credentials, so the archive was obtained through the verified local artifact cache. Any later failure is retained in the source lock rather than hidden. `[pcc:unverified]`

## Limits and next action

No higher-arity, wall-time, end-to-end IC1, Pollard-rho, sub-rho, asymptotic, leaderboard, or canonical attack-graph claim is made. The next decision is limited to whether the parent integrates this independently checked replay and fresh ablation evidence; no promotion is authorized by this report. `[pcc:unverified]`

The editable [split_graph_replay.svg](split_graph_replay.svg) and combined [REPORT.pdf](REPORT.pdf) contain the same scoped comparison. `[pcc:unverified]`
