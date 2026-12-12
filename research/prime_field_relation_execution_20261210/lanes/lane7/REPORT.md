# Lane 7 — Isogeny-transported relation production

**Status:** source-native gate **closed** on the bounded archival record; four-arm transport panel **not run**.
**Evidence standing:** [pcc:unverified] producer archival synthesis; **no PCC claim**, no new theorem, no benchmark row, no generic-curve or deployed-target assertion.
**Visual:** [editable SVG](lane7.svg) · [combined PDF](REPORT.pdf)
**Research notes:** [`research_notes/prime_field_relation_execution_20261210/lane7.md`](../../../../research_notes/prime_field_relation_execution_20261210/lane7.md)

## 1. Decision

Do not spend a source-generic/source-special/target-native/transported panel on the candidates searched. None combined:

1. a measured **source-native relation-production advantage** over a matched source-generic arm; and
2. an exact public isogeny partner with EC1/ICV1 identity and a kernel certificate injective on the source DLP subgroup.

The recent degree-32 PKM records do contain measured small-instance relation-production wins. Their exact source curves, however, have prime full rational groups and cofactor 1. The composite-order alternatives have only unpriced solver-stage gains or measured losses to source-generic references. This is a scoped negative/inconclusive finding, not a universal nonexistence claim.

## 2. Requirement status

| Requirement | Status | Evidence / remaining gap |
|---|---|---|
| Search atlas, KB, primary split-graph/PKM/R7.3 records | Complete for the named bounded corpus | `INPUTS.json` records KB revision, queries, full source IDs, primary commits and SHA-256 values. |
| Read ecdb guide and resolve exact identity before computing | Complete | Guide read; schema inspected before SQL. Exact source records came from `generated.json` and `registry.json`, not from field degree or group order alone. |
| Find a public toy pair with a measured source-native advantage | **Not found in the bounded search** | Recent winners have prime full groups; composite alternatives fail the advantage condition. |
| Exact source/target EC1/ICV1 and kernel certificate | **Not applicable after gate failure** | Example source identity verified. No target was admitted; target and certificate remain `null`, not fabricated. |
| Compare four arms only if the gate opens | **Not run, by protocol** | Gate remained closed. |
| Wrong-map and noninjective-subgroup controls | **Not run, conditional future work** | They would be plumbing controls without an admitted pair, not a response to the comparative question. |
| Charge map/evaluations/misses/rank/descent/verification | **Not run, conditional future work** | Full accounting rule is frozen for any future admitted panel in `PROTOCOL.md` and `PREDICTIONS.md`. |
| Freeze protocol/predictions/inputs/seed manifest | Complete as a lane-closure record | No randomness was used; no retrospective preregistration is claimed. |
| Notes, source-linked report, editable SVG, combined PDF | Complete | `lane7.md`, `REPORT.md`, `lane7.svg`, `REPORT.pdf`. |
| Proof map or no-new-theorem statement | Complete | Section 8 states no new theorem and records the standard group-theoretic screen used. |
| Negative/inconclusive results and limits | Complete | Sections 4–7 and 10 preserve stage-only, selected-instance, missing-rank, and catalog limits. |
| Paid cloud / PR / branch push / docs/ACTIVE edit | None | Local worktree and local commit only. Checkpoint transport is recorded in `.resume/RESUME.md`. |

## 3. Gate definition used

A source-native advantage must be a measured relation-production or closed-relation-pipeline win against a matched source-generic arm, with actual base cardinality, setup and failed attempts charged, and group-valid relations checked. A lower handled degree, a smaller matrix, or a per-system F4 ratio alone is insufficient.

An admissible pair must have exact source and target identities and an explicit rational map with a certified kernel whose intersection with the DLP subgroup is trivial. A missing ecdb edge is not evidence of nonexistence; an uncertified or noninjective map is simply not admitted.

## 4. Evidence for the closed gate

### 4.1 Recent PKM relation-production winners: real wins, ineligible sources

The degree-32 PKM work supplies the strongest source-native lead found:

- The source-pinned 13-bit equal-18 panel reports combined charged GAE **0.3045**, all three component gates passing and all 48 scalar checks passing. Its own claim boundary excludes a rho crossover, random-instance replication, complete end-to-end advantage, and wide-curve transfer. [Primary 13-bit report](https://github.com/isogeny-labs/crypto/blob/e075831043ac999fdad9daf60b3794fe44a4b04a/research/pkm_adaptive_sweep_20261123/RESULT_F4_DEGREE32_SOURCE_PINNED_EQUAL18_20261125.md)
- The 15-bit closed-pipeline panel reports pooled charged GAE **0.3054**, full-rank certificates, and all 48 scalar checks per arm-side passing. Candidate median `s_over_rho` remains **6.2e5–3.3e6**. [Primary 15-bit report](https://github.com/isogeny-labs/crypto/blob/cc7d6141f26bc02ae02876bc094b6a7783990947/research/pkm_adaptive_sweep_20261123/RESULT_F4_DEGREE32_E2E_15BIT_PANEL_20261125.md)
- The 16-bit follow-up reports a flat roughly 1/32 F4 formulation factor, resultant–GCD per-call equality within **0.04%**, and generic `subtract` at **160–242×** above rho but far ahead of the algebraic arms. It explicitly says the signal belongs to F4, not the base. [Primary 16-bit report](https://github.com/isogeny-labs/crypto/blob/b2329e68177662b82b77c82f0a56cd572f51dc86/research/pkm_adaptive_sweep_20261123/RESULT_F4_DEGREE32_16BIT_SLOPE_RESGCD_20261125.md)

The exact recent source records screened are:

| Source ICV1 slug | Field p | Full group order | Cofactor | Gate-relevant identity |
|---|---:|---:|---:|---|
| `icv1-fp10-t5-192cb216` | 827 | 823 | 1 | prime full group |
| `icv1-fp11-t55-257fce57` | 1,931 | 1,877 | 1 | prime full group |
| `icv1-fp12-t19-d4a315df` | 3,907 | 3,889 | 1 | prime full group |
| `icv1-fp13-t113-d65ed37b` | 4,871 | 4,759 | 1 | prime full group |
| `icv1-fp13-tm125-b06ea196` | 5,701 | 5,827 | 1 | prime full group |
| `icv1-fp13-t19-0d05ae31` | 7,351 | 7,333 | 1 | prime full group |
| `icv1-fp13-tm13-9e2d11f6` | 4,943 | 4,957 | 1 | prime full group |
| `icv1-fp13-tm101-1737775c` | 6,011 | 6,113 | 1 | prime full group |
| `icv1-fp13-tm137-9a89da76` | 7,561 | 7,699 | 1 | prime full group |
| `icv1-fp14-tm43-158b6914` | 16,187 | 16,231 | 1 | prime full group |
| `icv1-fp15-tm103-a317aba6` | 26,627 | 26,731 | 1 | prime full group |
| `icv1-fp15-tm87-adf2b6f1` | 26,371 | 26,459 | 1 | prime full group |
| `icv1-fp15-t271-e83c6554` | 26,203 | 25,933 | 1 | prime full group |
| `icv1-fp16-t351-d433f24e` | 65,353 | 65,003 | 1 | prime full group |

Source of record: [`docs/curves/sources/generated.json`](https://github.com/isogeny-labs/crypto/blob/657332529620f115a456897adda7b94a6b8de4d1/docs/curves/sources/generated.json), SHA-256 `be8966b3b23f59b282f4e8482e031e4d58b594262b683dff3b4e2e9546680c32`. The exact set and query are reproduced in `INPUTS.json`; it is not represented as every PKM curve ever measured.

For an identity check, `icv1-fp15-tm103-a317aba6` has:

- ICV1 `ICV1:fp-26627:-103:26731:12233:unk:unk:r:a317aba6d03d`;
- EC1 `EC1P15Cfph01c9c78e3a5a`;
- curve UID `urn:ec-record:1:sha256:01c9c78e3a5a0c4696264b811c67119d527627c7a22ace9258996acbca5c7f72`.

Source: [`docs/curves/registry.json`](https://github.com/isogeny-labs/crypto/blob/657332529620f115a456897adda7b94a6b8de4d1/docs/curves/registry.json), SHA-256 `d8a449f88032529bf852b24920ed105398f8eb274c1aca0b0436a45fed89abe9`. This checks only the source; no target was selected.

### 4.2 Split graph: degree reduction without a complete relation-cost win

The split-graph study reports candidate handled degree 3 against matched secant control 4 and same-base dense 6 on all 18 finite F17 targets. Against its own dense presentation, however, the candidate used **2,102 versus 736** branch-summed reduced rows. Complete field-operation cost, timing benefit, and independent-row yield remain unmeasured. [Primary split-graph report](https://github.com/isogeny-labs/crypto/blob/3f91cd142d555325d2ae1d922169f14388c401f3/research/prime_factor_base_degree_20261031/parallel_20261031/RESULTS.md)

Its source orders are **19, 79, 97, and 139**, all prime. Thus these exact sources have the same proper-rational-map eligibility obstruction as the recent PKM prime-full-group sources. The atlas record `source:abae5c25dda31ef721a7d9e56490c7c3` independently summarizes the remaining extractor, complete-cost, and independent-rank duties. [Atlas split-graph lead](https://github.com/isogeny-labs/crypto-autoresearcher/blob/504a02a599dc8deca84b6fdc96f597bbf3c844af/knowledge/leads/ecdlp/ic-prime/LEAD-ICP-split-graph-secant-presentation.yaml)

### 4.3 Composite-order alternatives: pair-capable does not imply worth transporting

| Candidate | Special evidence | Source-generic comparison | Gate result |
|---|---|---|---|
| `icv1-fp28-t4155-50f492b1`, `N=231653319`, `r=77217773`, cofactor 3 | `prime-kummer:t=11`, 1,006 columns, `S=131.1524` | `prime-abscissa:size=64`, 64 columns, `S=86.8372`; unmatched cardinality and special arm not winning | Reject: no source-native advantage |
| `icv1-fp20-tm1050-4295f05e`, `N=1049624=8·131203` | PKM trace `S(w=0.1)=43,843.9` | `proj-a` `S(w=0.1)=12.73`; PKM behind throughout band | Reject: no source-native advantage |
| `icv1-fp20-t1544-15dbe578`, `N=784890` | Symmetric PKM per-system F4 gains 7,632×/8,891× at `m=4,N=12` | Producer labels stage diagnostic; no closed pipeline or matched generic win | Reject: stage-only |
| `icv1-fp20-tm1038-981b003c`, `N=787472` | Symmetric PKM `N=16` solver-stage record | No matched source-generic closed relation pipeline win | Reject: stage-only |

Primary records:

- PKM28: [`fP28/records.jsonl`](https://github.com/isogeny-labs/crypto/blob/3f91cd142d555325d2ae1d922169f14388c401f3/research/ic_frontier_campaign_20261015/pilot/sessions/fP28/records.jsonl), SHA-256 `b9bbc4c7d823453cdb6c71907b3454b8ac0a5bb5b6574abc706364e9a793b612`.
- Curve25519: [`l12_f4_trace_replay/README.md`](https://github.com/isogeny-labs/crypto/blob/3f91cd142d555325d2ae1d922169f14388c401f3/research/curve25519_leads_wave4_20261104/l12_f4_trace_replay/README.md), SHA-256 `d33b12348b17d67ec10848c00d7bd94badfd628f874b45d5d23559313d6f6530`.
- Symmetric PKM: [`pkm_symmetric_lead1/README.md`](https://github.com/isogeny-labs/crypto/blob/3f91cd142d555325d2ae1d922169f14388c401f3/research/pkm_symmetric_lead1_20261026/README.md), SHA-256 `16acda17bd862a63008c63444fee95260dcb77d5740e55dd1915771cbe069286`; [`summary-t3.json`](https://github.com/isogeny-labs/crypto/blob/3f91cd142d555325d2ae1d922169f14388c401f3/research/pkm_priced_20261115/results/summary-t3.json), SHA-256 `4876729290c7da84c9304228c22ffb2846231e31185b528bb8bf4c7de53c6252`.

The catalog join found zero measured prime-isogeny/graph/PKM/Kummer/Dickson bases on curves with recorded isogeny edges, and exactly one special-base row on a composite-order source regardless of recorded edges (the PKM28 row above). A zero edge count is only a deployed-catalog fact, not a mathematical nonexistence result.

## 5. What prior certified transport establishes

R7.3 is useful positive evidence for map correctness, not for an advantage:

- exact base/image census equality in **120/120** checks;
- `phi(Q1) = k*phi(P1)` in **120/120** checks;
- `h=2,3`, `m=3`, `|F|=200` relation-yield factor **0.9998 [0.9993,1.0004]**;
- endomorphism-mixed walk **1.22×** plain rho on the crater and **1.79×** on the floor;
- best-strategy level ratio **0.9999 [0.9945,1.0055]**.

[Primary R7.3 report](https://github.com/isogeny-labs/crypto/blob/3f91cd142d555325d2ae1d922169f14388c401f3/research/isogeny_fibers_20261010/round7/r7_3_conductor_sensitive/RESULTS.md), SHA-256 `efb542bb4ce4fde583499b3d7d5555e51c482b4494505c9de49891feca1460ba`.

The atlas lead `source:6dc4aae8f15ea3520242d94af9fcf8e8` remains `open_blocked`, with simulator repair, complete lift filtering, adaptive-independence, and missing-arm obligations. It explicitly warns that 17 infrastructure-lost EXP-ECTD arms are unmeasured, not negative observations. [Atlas transport lead](https://github.com/isogeny-labs/crypto-autoresearcher/blob/504a02a599dc8deca84b6fdc96f597bbf3c844af/knowledge/leads/ecdlp/ic-prime/LEAD-ICP-isogeny-transported-relation-yield.yaml)

**Conclusion:** prior transport can preserve a tested census without creating yield. It supplies no independent-rank or fully charged native-arm win and does not justify bypassing this lane's source-native gate.

## 6. Answers to the three key questions

### Is there any source-native relation-production advantage worth transporting?

There are source-native PKM component wins, but none was found on an admissible isogeny-pair source. The latest solver controls also show that the headline degree-32 effect is an F4 formulation constant rather than an intrinsic base advantage. The composite-order records do not outperform their source-generic references.

### Does certified transport preserve coverage and independent rank while beating both native arms?

Unmeasured here because the gate did not open. Prior R7.3 supports exact census conservation for its frozen maps and bases, not independent-rank preservation or a cost win. No new claim is made.

### Can the lane stop without another redundant panel?

Yes, on this bounded record. A new panel would not have an eligible source-special arm. Reopen only after a new source-only gate establishes both the advantage and the certified pair.

## 7. Future admitted-panel requirements

A future prospective amendment must freeze exact public inputs and seeds, then compare source-generic, source-special, target-native matched-cardinality, and source-special-plus-certified-transport arms. It must charge:

- map construction and certificate verification;
- every base, target, and witness evaluation;
- all rejected proposals, misses, failed and timed-out attempts;
- relation replay, deduplication, independent rank and matrix work;
- target descent and final scalar verification.

Wrong-map and noninjective-subgroup controls must be rejected by construction. A planted or transported known relation is a correctness control, not natural-yield evidence. A homomorphism can preserve a relation; it does not by itself create a source-native decomposition advantage.

## 8. No-new-theorem statement and proof map

**No new mathematical theorem is claimed, so no new Lean declaration is introduced.**

The only formal screen used is the standard finite-group fact: if `E(F_p)` has prime order `r` and the DLP group is all of `E(F_p)`, then any nonidentity rational `ell`-isogeny has a nontrivial rational `ell`-torsion kernel point, so `ell=r`; its kernel is the whole DLP group rather than trivially intersecting it. This is a routine application of Lagrange/Cauchy and the definition of a rational isogeny, not a new result. It is used only to reject improper transport for the exact prime-full-group sources, not to assert that they have no isogenies of any kind.

Proof map:

| Statement used | Status | Scope |
|---|---|---|
| A proper rational isogeny on a prime-full-group source cannot be injective on that same full group | Standard derivation, not newly formalized | Applied only to the exact cofactor-1 prime-order records in `INPUTS.json` |
| Certified homomorphism transport preserves a checked group relation | Existing transport correctness background | Does not imply natural yield, independent rank, or lower cost |
| No eligible pair was found | Bounded archival observation | Named records and catalog joins only; not universal absence |

## 9. Protocol, seeds, reproducibility, and visuals

- `PROTOCOL.md` freezes the lane-closure rule and future admission requirements without claiming retrospective preregistration.
- `PREDICTIONS.md` records the stop rule and future positive/negative control expectations.
- `INPUTS.json` pins source commits, SHA-256 values, exact curve rows, KB queries and read-only ecdb SQL.
- `SEED_MANIFEST.json` states that no randomness was used. No seed was invented for historical runs. Seed-manifest SHA-256: `3cbc8334ee75acc7fd2d79e25a12f8f70fba4daa293364651678309d33aefb77`.
- `screening.json` records the closed gate, `null` target/certificate fields, numeric comparisons, and limits.
- `lane7.svg` is the editable explanatory diagram with source links. `REPORT.pdf` contains this report and that visual.
- Canonical curve-transfer, leaderboard, and progress graphs were checked for relevance and left unchanged: this lane adds no new curve, map, priced pipeline, or validated finding requiring a canonical graph update. The lane-specific SVG is the only new graph.

No experiment was run, so no benchmark record or hardware timing manifest is applicable. The checkpoint required for resumption is handled by `scripts/checkpoint.sh`; its final transport/status is recorded in `.resume/RESUME.md` and below.

Checkpoint status: initial Git checkpoint pushed to `refs/heads/checkpoints/cryptanalysis/research__prime-field-relation-lane-7-20261210`, snapshot `20261211T061821Z-0ec8a6ce0578`; checkpoint commit `5d7e614232685feb2f8eb934fe8d366158b62096`. The final corrected-root checkpoint is pushed after this local commit; its snapshot and commit are recorded in `.resume/RESUME.md`.

## 10. Limits and sources checked

### Limits

- The search is bounded to the suggested records, related PKM/Curve25519 material, exact recent source curves, and deployed ecdb joins. It does not establish that no other public toy pair exists.
- KB catalog revision was `d47bbc4827ae4884b5df841f6110b2f2`, last refreshed 2026-11-20. Current primary files were read directly to cover later records, but unindexed or later work can change the outcome.
- The local crypto-autoresearcher atlas CLI and YAML were VLT1 ciphertext. The read-only KB plaintext catalog supplied the three atlas records; this access limitation is not evidence of absence.
- Selected-instance, source-replay, timing-isolation, unpriced-native-work, and independent-validation limits of the historical producers remain in force. This lane did not independently replay their measurements.
- No target EC1 or kernel certificate was constructed because no pair passed the advantage gate. This is an unmet prerequisite for any future transport panel, not a hidden completed control.

### KB sources read in full

- `source:6dc4aae8f15ea3520242d94af9fcf8e8` — `crypto-autoresearcher:knowledge/leads/ecdlp/ic-prime/LEAD-ICP-isogeny-transported-relation-yield.yaml`.
- `source:abae5c25dda31ef721a7d9e56490c7c3` — `crypto-autoresearcher:knowledge/leads/ecdlp/ic-prime/LEAD-ICP-split-graph-secant-presentation.yaml`.
- `source:0ac2e5271a2e8868d253203f0f6976ab` — `crypto-autoresearcher:knowledge/leads/ecdlp/ic-prime/LEAD-ICP-pkm-tower-algebraic-oracle.yaml`.

Queries included the negative form `isogeny transport no advantage`. Search hits were treated as leads only; current primary files were the evidence of record.

### Primary source hashes

The complete machine-readable list is in `INPUTS.json`. Load-bearing records include:

| File | SHA-256 |
|---|---|
| `crypto:research/pkm_adaptive_sweep_20261123/REPORT.md` | `4b798caa2b7ac6df8ba8bb64bb0b609e5ee898cd8ca2eeb6ffe95836c5eaaf00` |
| `crypto:research/pkm_adaptive_sweep_20261123/RESULT_F4_DEGREE32_SOURCE_PINNED_EQUAL18_20261125.md` | `335b26ce9579611b781f25d54e33b407cfdc14c51153e455fc935dd3096663f5` |
| `crypto:research/pkm_adaptive_sweep_20261123/RESULT_F4_DEGREE32_E2E_15BIT_PANEL_20261125.md` | `f80e8f41533fbdf8939825cb6d869ebaa06c7094400150d273c70252ce33f713` |
| `crypto:research/pkm_adaptive_sweep_20261123/RESULT_F4_DEGREE32_16BIT_SLOPE_RESGCD_20261125.md` | `5ef205694953f7de7d49c9956d395e1f474b1ce80bc98c6f03874c89b637a03e` |
| `crypto:research/prime_factor_base_degree_20261031/parallel_20261031/RESULTS.md` | `7201c4bae1a4a7fbeacc99e22f953a5c2553e834141eaac7677e3b72c0153a07` |
| `crypto:research/isogeny_fibers_20261010/round7/r7_3_conductor_sensitive/RESULTS.md` | `efb542bb4ce4fde583499b3d7d5555e51c482b4494505c9de49891feca1460ba` |
| `crypto:docs/curves/sources/generated.json` | `be8966b3b23f59b282f4e8482e031e4d58b594262b683dff3b4e2e9546680c32` |
| `crypto:docs/curves/registry.json` | `d8a449f88032529bf852b24920ed105398f8eb274c1aca0b0436a45fed89abe9` |
| `crypto:research/ic_frontier_campaign_20261015/pilot/sessions/fP28/records.jsonl` | `b9bbc4c7d823453cdb6c71907b3454b8ac0a5bb5b6574abc706364e9a793b612` |

## 11. Coordination record

The initial T-171 parent held overbroad directory scopes and blocked edits. The owner then directed this lane to T-173 and corrected the artifact root to `research/prime_field_relation_execution_20261210/lanes/lane7/` and `research_notes/prime_field_relation_execution_20261210/lane7.md`. `conductor_check_conflicts` returned `allow` for those exact corrected scopes. `coord_start_work(attach_to="T-173")` was called with only those scopes and returned an internal error twice, not a scope conflict. The owner's explicit continuation instruction was followed; after the correction, no old search path was used or edited and no other lane or parent artifact was touched.

## 12. Next action

Mark lane 7 stopped at the source-native gate. Do not run another transport panel now.

Reopen only when a public composite-order source supplies a measured source-native relation-production win and an exact certified isogeny partner injective on the DLP subgroup. At that point, freeze a new prospective source-only gate and then the four-arm protocol with all costs and controls. A bounded failed search or timeout must remain unmeasured, not proof of impossibility.
