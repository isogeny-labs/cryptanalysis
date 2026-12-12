# Lane 7: isogeny-transported relation production

**Evidence standing:** [pcc:unverified] bounded archival synthesis; no PCC claim.

## Is there any source-native relation-production advantage worth transporting?

### Takeaway

No eligible source-native advantage was found on a public toy isogeny pair in the bounded record set. Recent PKM relation-production wins are real but their exact source curves have prime full rational groups; composite-order alternatives either lack a closed relation-production win or lose to their source-generic arms.

### Cited Findings

- The degree-32 PKM arm reached pooled candidate/interval charged GAE **0.3054** on three 15-bit instances with full rank and all 48 scalar checks per arm-side passing, but remained **6.2e5–3.3e6×** above rho. This is a selected small-instance closed-pipeline component lead, not a rho crossover or generic-curve result. [PKM 15-bit panel](https://github.com/isogeny-labs/crypto/blob/cc7d6141f26bc02ae02876bc094b6a7783990947/research/pkm_adaptive_sweep_20261123/RESULT_F4_DEGREE32_E2E_15BIT_PANEL_20261125.md)
- Fourteen exact recent PKM winning/follow-up source records screened here have `group_order == subgroup_order`, cofactor 1, and prime full rational group order. The 15-bit example `icv1-fp15-tm103-a317aba6` has order 26,731 and registered identity `EC1P15Cfph01c9c78e3a5a`; no target identity was inferred. [Generated curve records](https://github.com/isogeny-labs/crypto/blob/657332529620f115a456897adda7b94a6b8de4d1/docs/curves/sources/generated.json); [EC1 registry](https://github.com/isogeny-labs/crypto/blob/657332529620f115a456897adda7b94a6b8de4d1/docs/curves/registry.json); [screened inputs](../../research/prime_field_relation_execution_20261210/lanes/lane7/INPUTS.json)
- The 16-bit follow-up reports that the degree-32 effect is a constant F4-formulation factor: resultant–GCD makes Vélu and interval per-call costs agree within **0.04%** at every `t=5…12`, while generic group-law `subtract` remains **160–242×** above rho but far ahead of the algebraic arms. This weakens the claim that a special base itself supplies an advantage worth transporting. [16-bit slope/resultant–GCD result](https://github.com/isogeny-labs/crypto/blob/b2329e68177662b82b77c82f0a56cd572f51dc86/research/pkm_adaptive_sweep_20261123/RESULT_F4_DEGREE32_16BIT_SLOPE_RESGCD_20261125.md)
- Split-graph secant systems lowered handled degree but increased branch-summed rows relative to their same-base dense presentation; complete field-operation cost and independent-row yield were not measured. Their exact source orders are **19, 79, 97, and 139**, all prime. [Split-graph results](https://github.com/isogeny-labs/crypto/blob/3f91cd142d555325d2ae1d922169f14388c401f3/research/prime_factor_base_degree_20261031/parallel_20261031/RESULTS.md)
- The only composite-order special-base row found by the catalog join was `icv1-fp28-t4155-50f492b1`, with `N=231653319`, `r=77217773`, cofactor 3. Its `prime-kummer:t=11` arm recorded `S=131.1524` against `S=86.8372` for `prime-abscissa:size=64`; the bases had 1,006 versus 64 columns, so this is neither a source-native win nor a matched-cardinality comparison. [Primary fP28 records](https://github.com/isogeny-labs/crypto/blob/3f91cd142d555325d2ae1d922169f14388c401f3/research/ic_frontier_campaign_20261015/pilot/sessions/fP28/records.jsonl)
- Curve25519 miniature has `N=8r`, `r=131203`, but its PKM trace-replay arm still recorded `S(w=0.1)=43,843.9` against source-generic `proj-a` at `12.73`; both PKM arms remained behind `proj-a` and rho throughout the pricing band. [Curve25519 trace replay](https://github.com/isogeny-labs/crypto/blob/3f91cd142d555325d2ae1d922169f14388c401f3/research/curve25519_leads_wave4_20261104/l12_f4_trace_replay/README.md)
- Composite-order symmetric-PKM fixtures did show per-system F4 gains of **7,632× and 8,891×** at `m=4,N=12`, but the producer explicitly labels this an unpriced solver-stage diagnostic with no pipeline, no `S`, and no leaderboard row. Later priced summaries remain derived and leave root recovery, linear algebra, point decoding, and verification unpriced. [Symmetric PKM stage report](https://github.com/isogeny-labs/crypto/blob/3f91cd142d555325d2ae1d922169f14388c401f3/research/pkm_symmetric_lead1_20261026/README.md); [priced t3 summary](https://github.com/isogeny-labs/crypto/blob/3f91cd142d555325d2ae1d922169f14388c401f3/research/pkm_priced_20261115/results/summary-t3.json)

### Inferences

- The source-native gate stays closed. A prime-full-group source does not furnish a proper rational isogeny injective on that same full DLP subgroup, while the composite-order candidates do not supply the required measured source-native relation-production win.
- Transporting an F4 formulation constant would not establish a special-base advantage, especially after the resultant–GCD and `subtract` controls.
- The correct economizing decision is to avoid a four-arm panel until a composite-order source with a genuine source-native win and a certified injective map exists.

### Gaps

- This is not a universal nonexistence theorem. The search covered the named records, exact recent PKM sources, and the deployed ecdb special-base joins; it did not enumerate every possible toy curve or construct new maps.
- No new source-only experiment was run on a fresh composite-order pair. Such an experiment would be a new gate study, not a transport comparison, and was not needed to falsify the currently identified candidates.
- Historical measurements retain their producers' selected-instance, source-replay, timing-isolation, and validation limits; this lane did not independently replay them.

## Does certified transport preserve coverage and independent rank while beating both native arms?

### Takeaway

Not measured in this lane because the source-native gate did not open. Prior R7.3 evidence supports exact census conservation for its frozen maps and bases, but it does not establish independent-rank preservation or a cost win over native arms.

### Cited Findings

- R7.3 reports exact transported-base census equality in **120/120** checks and DLP transport equality `φ(Q₁)=kφ(P₁)` in **120/120** checks. Its `h=2,3`, `m=3`, `|F|=200` relation-yield factor was **0.9998 [0.9993,1.0004]**, consistent with no tested yield separation. [R7.3 results](https://github.com/isogeny-labs/crypto/blob/3f91cd142d555325d2ae1d922169f14388c401f3/research/isogeny_fibers_20261010/round7/r7_3_conductor_sensitive/RESULTS.md)
- The same R7.3 study's endomorphism-mixed walk cost **1.22×** plain rho on the crater and **1.79×** on the floor; the best strategy's level ratio was **0.9999 [0.9945,1.0055]**. The observed 1.46× level gap belonged to an inferior algorithm's endomorphism evaluation cost, not a better attack. [R7.3 results](https://github.com/isogeny-labs/crypto/blob/3f91cd142d555325d2ae1d922169f14388c401f3/research/isogeny_fibers_20261010/round7/r7_3_conductor_sensitive/RESULTS.md)
- The atlas lead remains `open_blocked`: it calls for repair of the transport simulator, complete lift filtering and cost accounting, and warns that the 17 infrastructure-lost arity-3 arms are missing observations rather than null scientific results. [Atlas lead, KB source `source:6dc4aae8f15ea3520242d94af9fcf8e8`](https://github.com/isogeny-labs/crypto-autoresearcher/blob/504a02a599dc8deca84b6fdc96f597bbf3c844af/knowledge/leads/ecdlp/ic-prime/LEAD-ICP-isogeny-transported-relation-yield.yaml)
- No source/target pair was admitted here, so no target EC1/ICV1 record or kernel certificate was minted. The screening record keeps those fields explicitly `null` with status `not_admitted`. [Screening record](../../research/prime_field_relation_execution_20261210/lanes/lane7/screening.json)

### Inferences

- Census equality is a correctness/conservation result, not evidence of independent rank or a fully charged transport advantage.
- Running wrong-map and noninjective-subgroup controls without an admitted source pair would test plumbing only and would not answer the requested comparative question.

### Gaps

- Source-generic, source-special, target-native matched-cardinality, and source-special-plus-certified-transport arms were not run.
- Wrong-map and noninjective-subgroup controls remain conditional future requirements; they were not repurposed as standalone activity after the gate failed.
- Map construction, every point/witness evaluation, misses, independent rank, descent, and final verification therefore have no new measurements in this lane.

## If no source-native win exists, can the transport lane be stopped without another redundant panel?

### Takeaway

Yes, on this bounded archival record. Stop now and reopen only when a composite-order public toy source supplies both a measured source-native relation-production win and an exact certified isogeny partner injective on the DLP subgroup.

### Cited Findings

- The latest 16-bit record closes the degree-32 lead as a constant factor and states that the signal belongs to F4 rather than the base; it also reports the wrong-exponent growth of the closed `m=2` pipeline. [16-bit result](https://github.com/isogeny-labs/crypto/blob/b2329e68177662b82b77c82f0a56cd572f51dc86/research/pkm_adaptive_sweep_20261123/RESULT_F4_DEGREE32_16BIT_SLOPE_RESGCD_20261125.md)
- The source-pinned 13-bit PKM panel's own claim boundary excludes a rho crossover, random-instance replication, end-to-end advantage after full collection/LA/descent, and wide-curve transfer. [Source-pinned equal-18 result](https://github.com/isogeny-labs/crypto/blob/e075831043ac999fdad9daf60b3794fe44a4b04a/research/pkm_adaptive_sweep_20261123/RESULT_F4_DEGREE32_SOURCE_PINNED_EQUAL18_20261125.md)
- The lane protocol requires both a measured source-native relation-production win and exact source/target identity with an injective kernel certificate before any four-arm comparison. No randomness was used, so the seed manifest is an explicit no-randomness record rather than a fabricated seed schedule. [Protocol](../../research/prime_field_relation_execution_20261210/lanes/lane7/PROTOCOL.md); [Seed manifest](../../research/prime_field_relation_execution_20261210/lanes/lane7/SEED_MANIFEST.json)
- Sources checked included KB catalog revision `d47bbc4827ae4884b5df841f6110b2f2`, full sources `source:6dc4aae8f15ea3520242d94af9fcf8e8` (transport lead), `source:abae5c25dda31ef721a7d9e56490c7c3` (split graph), and `source:0ac2e5271a2e8868d253203f0f6976ab` (PKM tower), followed by current primary files. Exact paths, commits, hashes, queries, and curve rows are retained in the input manifest. [Input manifest](../../research/prime_field_relation_execution_20261210/lanes/lane7/INPUTS.json)

### Inferences

- The next discriminating action is not another transport panel. It is to wait for or construct a new eligible source pair, then run its source-only gate first under a prospective protocol.
- If a future source-only gate passes, the four arms must be paired on identical public inputs and charged for map construction, all evaluations and misses, independent rank, descent, and final verification, with wrong-map and noninjective-subgroup controls.

### Gaps

- The KB's last refresh was 2026-11-20; newer current primary files were read directly, but a later or unindexed record could change the search outcome.
- A zero `isogeny_count` in ecdb means no recorded edge, not mathematical nonexistence. No such zero was used as the sole reason for rejection.
- The local crypto-autoresearcher atlas CLI and YAML were VLT1 ciphertext in this environment; the read-only KB plaintext catalog supplied those atlas records. This tooling limitation is recorded rather than treated as evidence of absence.
