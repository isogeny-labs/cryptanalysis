# Lane 1 successor: degree-preserving four-branch sharing

**Status: completed; the frozen two-summand candidate discriminator passes at F83/d3, F101/d4 and F127/d5. `[pcc:unverified]`.** This is an exact deterministic field-operation component result, not a wall-time speedup, end-to-end IC1 result, Pollard-rho comparison, asymptotic claim, higher-arity result, or new PCC claim.

## Question and frozen scope

The [prior lane](../../prime_field_relation_execution_20261210/lanes/lane1/REPORT.md) formed `h^2-L^2` and lost to same-base dense at F83 and F101, with a scoped win only at F127. This successor shares only the common `g1,g2` normal forms and duplicate secant work across the four original branches. It never forms `h^2-L^2` or another product of sign equations. Higher arity and the Boolean-offset successor were not attempted.

The [protocol](PROTOCOL.json), [predictions](PREDICTIONS.md), [seed manifest](SEEDS.json), [input pins](inputs.json), [source lock](source-lock.json), and [hardware manifest](hardware.json) were frozen before the measured run. The input manifest is byte-identical to lane 1 and pins the same F17 diagnostic, all 78 F83/d3, 96 F101/d4 and 138 F127/d5 finite targets, and all 26 historical cap controls. The checkpoint was pushed before any build, test, or experiment run and again immediately before the measured run.

## Implementation

[prime_split_graph.rs](../../../suite/src/cryptanalysis/prime_split_graph.rs) now has an explicit `degree-preserving-four-branch-sharing` arm alongside unchanged dense, original-four-branch, and prior sign-blind-product comparators. For each base/target it:

1. parses all four original systems and requires identical `g1,g2`, curve, target, oriented interpolant and signed base;
2. computes the complete common `g1,g2` DRL F4 basis once, with pair cap 32 and no early staircase stop;
3. completes each branch separately from that basis followed by its remaining original generators in saved order, without adding variables or multiplying sign equations;
4. extracts each branch separately, verifies every root against every original branch generator, and requires exact equality with that branch's frozen historical root set; `[pcc:unverified]`
5. reconstructs and group-replays secant witnesses, caching by the full root `(x,z,m)` only within that validated four-branch group; and
6. charges common-basis work, all four completions, misses, original-generator verification, noncached witness work, setup, RREF and recovery.

The existing triangular extractor, deterministic Cantor–Zassenhaus shifts, exact FGLM projection and independent affine group replay are reused. No coordinate-cube enumeration or pair-table recovery is present.

## Exact roots, witnesses, rank and replay

All **972** target runs completed with all four arms. Every degree-preserving branch matched its own frozen root set; every root satisfied the original generators; every witness group-replayed; all four arms had identical ordered relation-set digests within each geometry; all semantic replays matched exactly; and every arm recovered full column rank with consistent logs and passing scalar replay. Recomputed dense, original and product candidate totals matched the frozen r3 accounting controls exactly. `[pcc:unverified]`

All **26/26** historical capped saved bases again completed the separate extraction test. Their historical records remain `censored_unknown_root_extraction_assignment_cap` and were not modified. Sources: [result summary](results-r1-summary.json), [aggregate arm shard](results-r1-summary-evidence/aggregate-arms.json.xz), [historical cap shard](results-r1-summary-evidence/historical-caps.json.xz), and [storage validation](VALIDATION.json).

## Complete charged natural-relation cost

`charged_field_ops` is exactly field additions + field multiplications + inversion markers. It includes the same frozen construction and rejected proposals, all misses, common normal forms, four branch completions, extraction, original-generator verification, witness recovery before deduplication, RREF and recovery. Hash/group/integer counters remain separate. Ratios below are derived from exact integer counts. `Degree` means degree-preserving four-branch sharing; `Product` is the prior sign-blind `h^2-L^2` arm.

| Cell | Geometry | Dense | Original | Product | Degree | Degree / dense | Degree / original | Rank |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| toy-p17-d2 | candidate | 104540 | 86668 | 129256 | 83884 | 0.802411 | 0.967877 | 4 |
| toy-p17-d2 | control | 92886 | 152719 | 153787 | 148463 | 1.598336 | 0.972132 | 4 |
| fp83-d3 | candidate | 982449 | 785701 | 1249631 | 739259 | 0.752466 | 0.940891 | 6 |
| fp83-d3 | low-x | 999533 | 1708361 | 1507190 | 1615109 | 1.615864 | 0.945414 | 6 |
| fp83-d3 | hash-x | 1025824 | 1682115 | 1498263 | 1588221 | 1.548239 | 0.944181 | 6 |
| fp101-d4 | candidate | 3192250 | 2103012 | 3200267 | 1989350 | 0.623181 | 0.945953 | 8 |
| fp101-d4 | low-x | 3119579 | 4712761 | 3924054 | 4523693 | 1.450097 | 0.959882 | 8 |
| fp101-d4 | hash-x | 3165332 | 4779282 | 3813506 | 4594894 | 1.451631 | 0.961419 | 8 |
| fp127-d5 | candidate | 8967524 | 5185184 | 8079722 | 4910984 | 0.547641 | 0.947119 | 10 |
| fp127-d5 | low-x | 8756587 | 12250513 | 9410900 | 11840156 | 1.352143 | 0.966503 | 10 |
| fp127-d5 | hash-x | 8794169 | 12296921 | 9680238 | 11886592 | 1.351645 | 0.966632 | 10 |

The prospective candidate margins versus dense are **−243,190** at F83, **−1,202,900** at F101 and **−4,056,540** at F127. The F127 gain is therefore retained and is larger than the prior product arm's −887,802 margin in this exact accounting. Degree-preserving sharing is also below the original four-branch candidate by **46,442**, **113,662** and **274,200** operations respectively. These are scoped component improvements, not a new end-to-end baseline. `[pcc:unverified]`

### Candidate stage decomposition

| Cell | Setup | Degree solve | Degree witness | Rank/recovery | Degree UNSAT | Degree max cols | Common F4 / branch completions | Secant cache hits |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| toy-p17-d2 | 0 | 81066 | 1984 | 834 | 34 | 15 | 18 / 72 | 0 |
| fp83-d3 | 2706 | 728432 | 5448 | 2673 | 216 | 25 | 78 / 312 | 0 |
| fp101-d4 | 22671 | 1950596 | 11088 | 4995 | 222 | 48 | 96 / 384 | 0 |
| fp127-d5 | 187539 | 4696412 | 19820 | 7213 | 328 | 83 | 138 / 552 | 0 |

Dense solve work was 100006, 968586, 3142632 and 8743452 in those cells. Setup and rank/recovery are identical between dense and degree-preserving arms; witness work is identical to the original four-branch arm. The common `g1,g2` phase retained two basis polynomials per target and built no critical-pair matrices (`common_max_rows = common_max_cols = 0`), but its normalization/interreduction work is charged and is not zero. Total F4-call diagnostics for the degree arm are 166, 582, 806 and 1150, including common calls and recursive extraction; the original arm has 148, 504, 710 and 1012. Thus the improvement is not reported as a reduction in call count. `[pcc:unverified]`

There were **zero natural full-root secant cache hits in every geometry**. Cache entries equal root occurrences (56 at toy, 132 at F83, 240 at F101 and 380 at F127), so the natural-panel saving comes from common normal forms and the resulting branch completions, not from duplicate secant replay. A separate positive unit control proves that a repeated checked root is reused with zero second-pass field operations. `[pcc:unverified]`

## Decision and limits

The frozen acceptance rule is met: exact correctness and replay pass, and the degree-preserving candidate total is strictly below same-base dense at F83 and F101 while retaining a strict F127 win. The old product arm's quotient-expansion obstruction is overcome for these three candidate cells by not forming the products. This does **not** prove a scaling law or establish that every degree-preserving implementation will win. `[pcc:unverified]`

Nongraph low-x and hash-x remain above their same-base dense arms on every ladder cell, despite improving over their original four-branch controls. They are reported separately and were not pooled with candidate. The toy nongraph control is also above dense. No matched Pollard-rho or wall-time ratio was measured; distance to rho is not established by this study. No canonical scoreboard, attack graph, lead atlas, historical cap record, or higher-arity configuration was changed.

## Validation and reproducibility

The accepted command is recorded in [the r1 bench record](../../../benchmarks/records/20261212T0234Z-prime-split-graph-degree-preserving-r1.json). It exited 0 under one Rayon/OpenMP worker, a 3600-second outer timeout and a 4-GiB address-space limit. The host is L0 non-isolated; its 11.179-second launcher duration is operational metadata only and is not a timing result. GPU devices are empty and no paid cloud was used.

The unsharded receipt has SHA-256 `18fcf7fb0865798b56ca9c76d54ac096d4fb64fa3a69df746318908b27534f4b` and 12,227,792 bytes. Complete evidence is retained as the 53,529-byte [summary](results-r1-summary.json) and **66** deterministic xz JSON shards, each below 64 KiB (maximum 8,192 bytes). [validate_evidence.py](validate_evidence.py) reconstructed every target run, replay, aggregate arm and all 26 cap records exactly and checked every digest. An initial storage validator failed because shard geometry order differed from raw order; the validator was corrected to restore the frozen order, and the final validation passed without changing any result bytes.

Twelve lane controls, fourteen existing F4 controls and the CLI control pass. Scoped clippy passes with the prior lane's documented pre-existing lint categories allowed. Full strict clippy still fails on 33 unrelated pre-existing errors and zero lane errors; no unrelated file was edited. The release binary SHA-256 is `293d3ceecfeacd22140d6ad5d1c8f81e9c19ecf7df6f7d1bd273be90c72526a3`. See [source-lock.json](source-lock.json) for source hashes and preserved development failures.

## Proof map and sources checked

No new mathematical theorem is claimed, so no new Lean declaration is owed. The implementation reuses the ideal-generation fact that replacing `g1,g2` by their Gröbner basis leaves each branch ideal unchanged; exact original-generator evaluation, frozen root equality, group replay and full-panel relation/rank parity are the executable controls. Cost statements are measurements, not theorems. `[pcc:unverified]`

Research-kb catalog `d47bbc4827ae4884b5df841f6110b2f2` was queried with `prime field split graph shared sign normal form secant`, `prime field relation lane 1 sign branches h squared L squared`, `degree preserving sharing common normal forms secant`, and the negative form `prime split graph no shared normal form`. Those specific searches returned no relevant prior mechanism; this is not evidence of absence. The exact atlas query found `source:abae5c25dda31ef721a7d9e56490c7c3`, `crypto-autoresearcher:knowledge/leads/ecdlp/ic-prime/LEAD-ICP-split-graph-secant-presentation.yaml`, with `claim_status=published`, `authority=internal-analysis`, `evidence_level=none`, and `superseded=false`; its full source was read and its score was treated only as relevance.

Primary files read: the prior lane's [protocol](../../prime_field_relation_execution_20261210/lanes/lane1/PROTOCOL.json), [report](../../prime_field_relation_execution_20261210/lanes/lane1/REPORT.md), [r3 summary](../../prime_field_relation_execution_20261210/lanes/lane1/lane1-results-r3-summary.json), and the atlas lead above. The earlier crypto sources named in the frozen protocol remain `SECANT_GRAPH.md` and `parallel_20261031/RESULTS.md`.

## Next action

The parent should integrate the local commit and independently replay the frozen receipt before treating the component improvement as verified. If this lane continues, preregister a **same-arity** fresh-cell replication with an ablation that separately charges common tail normal forms, branch-completion ordering and the secant cache; the zero natural cache hits make that separation necessary. Do not promote this result to higher arity. `[pcc:unverified]`

The editable [split_graph.svg](split_graph.svg) and combined [REPORT.pdf](REPORT.pdf) contain the same comparison and scope limits.
