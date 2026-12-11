# Lane 1: split-graph shared-branch triangular/FGLM extraction

**Status: completed exact CPU operation-count discriminator; [pcc:unverified].** The shared arm is not a general improvement: it is below same-base dense only at F127/d5, while the frozen all-three-prospective-cells rule fails. No wall-time, asymptotic, leaderboard, higher-arity, or PCC claim is made.

## Question and frozen scope

The implementation in [prime_split_graph.rs](../../../../suite/src/cryptanalysis/prime_split_graph.rs) forms `(h-L)(-h-L) = -(h^2-L^2)` for each ordinate coordinate, solves one sign-blind system, and recovers signed witnesses from the secant line. It uses exact linear back-substitution, deterministic Cantor–Zassenhaus splitting, and an FGLM-style quotient multiplication projection when no univariate generator is present. There is no coordinate-cube or pair-table recovery path. Two summands only; higher arity and Boolean-offset successors remain out of scope. `[pcc:unverified]`

The [protocol](PROTOCOL.json), [seed manifest](SEEDS.json), [exact input pins](inputs.json), [pre-rerun amendment](AMENDMENT-20261211.md), [source lock](source-lock.json), and [hardware manifest](hardware.json) were committed before the accepted r3 run. The run used one CPU worker, no GPU, no paid cloud, and is **L0 non-isolated exact-count evidence**, not a timing result.

## Exact root sets, witnesses, rank and recovery

All **972** target runs completed. Every arm matched its frozen historical root set (or the union of four branch sets), every returned witness group-replayed, all relation-set hashes matched within each geometry, all semantic replays matched, and every full-rank recovery passed scalar replay. All **26/26** historical capped saved bases completed the separate extraction test; their historical records remain censored and unchanged. Sources: [r3 summary](lane1-results-r3-summary.json), [aggregate arm shard](lane1-results-r3-summary-evidence/aggregate-arms.json.xz), [historical cap shard](lane1-results-r3-summary-evidence/historical-caps.json.xz).

The historical 26 cases are therefore **extraction tests**, not successes in the old panel and not discarded failures. The original capped records were not edited.

## Complete natural-relation cost

`charged_field_ops` is exactly field additions + field multiplications + inversion markers, including construction and rejected proposals, all misses, F4/FGLM extraction, witness recovery before deduplication, RREF rank and logarithm recovery. Hash/group/integer counters remain separate. Ratios below are derived from the exact integer counts. Source for every row: [r3 summary](lane1-results-r3-summary.json) and [aggregate arm shard](lane1-results-r3-summary-evidence/aggregate-arms.json.xz).

| Cell | Geometry | Dense | Original four branches | Shared | Shared / dense | Shared / original | Rank |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: |
| toy-p17-d2 | candidate | 104540 | 86668 | 129256 | 1.236426 | 1.491392 | 4 |
| toy-p17-d2 | control | 92886 | 152719 | 153787 | 1.655653 | 1.006993 | 4 |
| fp83-d3 | candidate | 982449 | 785701 | 1249631 | 1.271955 | 1.590466 | 6 |
| fp83-d3 | low-x | 999533 | 1708361 | 1507190 | 1.507894 | 0.882243 | 6 |
| fp83-d3 | hash-x | 1025824 | 1682115 | 1498263 | 1.460546 | 0.890702 | 6 |
| fp101-d4 | candidate | 3192250 | 2103012 | 3200267 | 1.002511 | 1.521754 | 8 |
| fp101-d4 | low-x | 3119579 | 4712761 | 3924054 | 1.257879 | 0.832644 | 8 |
| fp101-d4 | hash-x | 3165332 | 4779282 | 3813506 | 1.204773 | 0.797924 | 8 |
| fp127-d5 | candidate | 8967524 | 5185184 | 8079722 | 0.900998 | 1.558232 | 10 |
| fp127-d5 | low-x | 8756587 | 12250513 | 9410900 | 1.074722 | 0.768205 | 10 |
| fp127-d5 | hash-x | 8794169 | 12296921 | 9680238 | 1.100756 | 0.787208 | 10 |

### Candidate stage decomposition

This table names where the candidate result comes from. `Setup` includes the same graph construction for dense and shared; `Solve` includes all misses and extraction; `Witness` is before deduplication; `Rank` includes RREF/recovery. Source: [aggregate arm shard](lane1-results-r3-summary-evidence/aggregate-arms.json.xz).

| Cell | Arm | Setup | Solve | Witness | Rank/recovery | UNSAT systems | Max columns |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: |
| toy-p17-d2 | same-base-dense | 0 | 100006 | 3700 | 834 | 0 | 29 |
| toy-p17-d2 | original-four-branch-secant | 0 | 83850 | 1984 | 834 | 34 | 16 |
| toy-p17-d2 | shared-sign-blind-elimination | 0 | 126438 | 1984 | 834 | 0 | 49 |
| fp83-d3 | same-base-dense | 2706 | 968586 | 8484 | 2673 | 24 | 55 |
| fp83-d3 | original-four-branch-secant | 2706 | 774874 | 5448 | 2673 | 216 | 28 |
| fp83-d3 | shared-sign-blind-elimination | 2706 | 1238804 | 5448 | 2673 | 24 | 183 |
| fp101-d4 | same-base-dense | 22671 | 3142632 | 21952 | 4995 | 14 | 95 |
| fp101-d4 | original-four-branch-secant | 22671 | 2064258 | 11088 | 4995 | 222 | 48 |
| fp101-d4 | shared-sign-blind-elimination | 22671 | 3161513 | 11088 | 4995 | 14 | 281 |
| fp127-d5 | same-base-dense | 187539 | 8743452 | 29320 | 7213 | 20 | 146 |
| fp127-d5 | original-four-branch-secant | 187539 | 4970612 | 19820 | 7213 | 328 | 83 |
| fp127-d5 | shared-sign-blind-elimination | 187539 | 7865150 | 19820 | 7213 | 20 | 810 |

Graph construction and rejected proposals are included. Candidate graph attempts/rejections were 1/0 at F83/d3, 10/9 at F101/d4, and 62/61 at F127/d5; per-base assembly replay matched the historical operation counters exactly. Source: [r3 summary setup evidence](lane1-results-r3-summary.json).

## Decision and precise obstruction

- **F83/d3:** shared is 267,182 operations above dense (1.271955×).
- **F101/d4:** shared is 8,017 operations above dense (1.002511×). The shared solve stage is 18,881 above dense; lower witness work offsets only part of it.
- **F127/d5:** shared is 887,802 operations below dense (0.900998×), a scoped positive cell, but not enough for the frozen all-three rule.
- The original four-branch candidate is cheaper than shared on every candidate cell, falsifying the prediction that one shared elimination would automatically cost less than four branches.
- Nongraph shared arms beat their original four-branch controls on the three ladder cells, but none beats its same-base dense arm. The fixed toy nongraph control is also slightly worse than original (1.006993×). `[pcc:unverified]`

The scoped obstruction is the **degree- and quotient-expansion cost of sign-blind elimination**. Forming `h^2-L^2` doubles the ordinate-equivalent degree; the resulting F4/FGLM work and quotient projections grow enough to lose at F83 and F101. Candidate shared maximum matrix columns versus dense are 183 versus 55 at F83, 281 versus 95 at F101, and 810 versus 146 at F127. F127 shows that larger-degree amortization can reverse the sign, but these four finite toy cells do not establish a scaling law. Higher arity is not evaluated.

## Preserved failed implementations

- [r1 invalid record](../../../../benchmarks/records/20261211T0706Z-prime-split-graph-lane1.json) and [raw receipt](lane1-results-r1-invalid.json): missing linear triangular elimination and an incorrect rank-deficient consistency check. Preserved, not rewritten.
- [r2 invalid record](../../../../benchmarks/records/20261211T1841Z-prime-split-graph-lane1-r2.json), [summary](lane1-results-r2-summary.json), and 62 shards under `evidence/`: all 26 caps passed, but dense interpolant binding, FGLM projection and zero-slope deduplication were still missing. Preserved, not rewritten.
- A development-only unit failure also caught the incorrect `(h-L)^2` construction before any accepted run; the accepted implementation uses the product of `(++)` and `(--)` and has explicit union controls.

## Validation and reproducibility

The [source lock](source-lock.json) pins source hashes and binary SHA-256 `92211d885b0d7474cae2bca60edab38de7a205521470f91b9879e24ee9bfe70b`. Ten lane controls, fourteen existing F4 controls, and the CLI control pass. Scoped clippy passes with only documented pre-existing lint categories allowed. The full strict clippy command also ran and failed on 33 unrelated pre-existing errors; no unrelated file was changed and this is not represented as a full strict-clippy pass.

The accepted r3 command is recorded in [the bench record](../../../../benchmarks/records/20261211T1916Z-prime-split-graph-lane1-r3.json). The unsharded receipt SHA-256 is `58a33716af43ac07a76bb35cf5444dd90b8d174438ac0d0b8306cd3b5e86d52a`. Because the artifact upload failed with AWS `NoCredentials`, the complete evidence is retained in 66 deterministic xz-compressed JSON shards (maximum 6,968 bytes) plus the 48,479-byte [summary](lane1-results-r3-summary.json), using the benchrec-supported in-Git route. No S3 availability is claimed.

## Proof map and sources checked

No new theorem is claimed, so no new Lean declaration is owed. The sign-union identity is elementary algebra; its implementation controls are `shared_product_has_all_four_sign_branches` and `shared_arm_uses_minus_minus_for_both_coordinates`. Root recovery is an exact computation controlled by `linear_elimination_recovers_a_saved_drl_triangle_without_assignment_search`, `fglm_projection_handles_repeated_coordinate_values`, the full panel, and the 26 saved bases. Cost statements are measurements, not theorems.

Research-kb catalog `d47bbc4827ae4884b5df841f6110b2f2` was queried with `split graph secant`, `shared branch triangular FGLM`, `prime factor base secant`, and the negative form `no split graph secant`. The best hit was `source:abae5c25dda31ef721a7d9e56490c7c3`, [LEAD-ICP-split-graph-secant-presentation](https://github.com/isogeny-labs/crypto-autoresearcher/blob/504a02a599dc8deca84b6fdc96f597bbf3c844af/knowledge/leads/ecdlp/ic-prime/LEAD-ICP-split-graph-secant-presentation.yaml), with `claim_status=published`, `authority=internal-analysis`, `evidence_level=none`, and `superseded=false`; its score was treated as relevance only.

Primary files read: [SECANT_GRAPH.md](https://github.com/isogeny-labs/crypto/blob/c194538ddb4b9557ba9b3a98d90bfaeabfbe0476/research/prime_factor_base_degree_20261031/SECANT_GRAPH.md), [parallel RESULTS.md](https://github.com/isogeny-labs/crypto/blob/c194538ddb4b9557ba9b3a98d90bfaeabfbe0476/research/prime_factor_base_degree_20261031/parallel_20261031/RESULTS.md), and the atlas lead above. The prior report explicitly left triangular extraction, cross-sign sharing, complete field-operation pricing and rank open; this lane addresses only the two-summand component discriminator.

## Exact next action

Do **not** promote the shared arm to higher arity. Implement a two-summand control that shares only the common `g1,g2` normal forms and secant-line work across the four original sign branches **without forming the degree-doubling `h^2-L^2` products**, then rerun these same frozen cells under a new protocol/output/record. The discriminator is whether that degree-preserving sharing can stay below dense at F83 and F101 while retaining the F127 shared-arm gain. If no such sharing rule reduces the charged total, retain the quotient-expansion obstruction rather than claiming a general improvement. `[pcc:unverified]`

The editable [lane1.svg](lane1.svg) and combined [REPORT.pdf](REPORT.pdf) contain the same comparison and negative result. Canonical scoreboards, attack graphs and the lead atlas were not modified by this local lane commit.
