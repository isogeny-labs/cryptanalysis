# Lane 1 successor: degree-preserving split-graph sharing

## Can common normal forms and secant work be shared across the four original sign branches without `h^2-L^2`?

### Takeaway
Yes in the frozen two-summand implementation. One common `g1,g2` DRL basis is computed per base/target, each original branch is completed separately without sign products, every root is checked against its original generators, and duplicate secant witnesses are cached by full `(x,z,m)` only after cross-branch metadata equality checks. All exact correctness, relation-rank and replay controls pass. `[pcc:unverified]` — [implementation](../../suite/src/cryptanalysis/prime_split_graph.rs); [REPORT.md](../../research/prime_field_relation_next_20261211/split_graph/REPORT.md)

### Cited Findings
- All 972 target runs completed across dense, original four-branch, prior product and degree-preserving arms. Every degree-preserving branch matched its frozen root set, all witnesses group-replayed, all relation-set digests matched, all semantic replays matched, and all full-rank recovered logs passed scalar replay. Recomputed r3 candidate accounting controls matched exactly. — [summary](../../research/prime_field_relation_next_20261211/split_graph/results-r1-summary.json); [aggregate shard](../../research/prime_field_relation_next_20261211/split_graph/results-r1-summary-evidence/aggregate-arms.json.xz)
- All 26/26 historical cap extraction controls completed; their historical records remain censored and unchanged. — [historical cap shard](../../research/prime_field_relation_next_20261211/split_graph/results-r1-summary-evidence/historical-caps.json.xz)
- No sign products, coordinate-cube enumeration, pair-table recovery or higher-arity run occurred. Twelve lane controls, fourteen F4 controls and the CLI control pass; scoped clippy passes, while full strict clippy retains 33 unrelated pre-existing errors and zero lane errors. — [source lock](../../research/prime_field_relation_next_20261211/split_graph/source-lock.json)

### Inferences
- Replacing `g1,g2` by their common Gröbner normal forms preserves each completed branch ideal; the run nevertheless checks original-generator vanishing and exact frozen root sets rather than relying on that argument alone. — [protocol](../../research/prime_field_relation_next_20261211/split_graph/PROTOCOL.json)
- The prior product arm remains an unchanged comparator. The new result is not a product-arm improvement or a higher-arity promotion. — [REPORT.md](../../research/prime_field_relation_next_20261211/split_graph/REPORT.md)

### Gaps
- No new theorem or Lean declaration is claimed. Exact computation and controls do not constitute independent PCC verification. — [proof map](../../research/prime_field_relation_next_20261211/split_graph/REPORT.md#proof-map-and-sources-checked)
- Conductor conflict checks allowed the successor scopes, but `coord_start_work(attach_to=T-173)` returned internal errors and no lease was obtained. This administrative gap did not block the allowed local work. — [source lock](../../research/prime_field_relation_next_20261211/split_graph/source-lock.json)

## Does the fully charged candidate total beat same-base dense at F83 and F101 while retaining F127?

### Takeaway
Yes on all three frozen prospective candidate cells. Degree-preserving sharing is strictly below dense and below the original four-branch arm at F83/d3, F101/d4 and F127/d5. This is a scoped exact operation-count component improvement, not wall-time, rho, end-to-end IC1 or asymptotic evidence. `[pcc:unverified]` — [summary](../../research/prime_field_relation_next_20261211/split_graph/results-r1-summary.json)

### Cited Findings
- Candidate degree-versus-dense totals are 739,259 versus 982,449 at F83 (−243,190; 0.752466×), 1,989,350 versus 3,192,250 at F101 (−1,202,900; 0.623181×), and 4,910,984 versus 8,967,524 at F127 (−4,056,540; 0.547641×). The F127 gain is retained and exceeds the prior product arm's −887,802 margin. — [summary](../../research/prime_field_relation_next_20261211/split_graph/results-r1-summary.json)
- Degree-versus-original candidate totals are 739,259 versus 785,701 at F83 (−46,442), 1,989,350 versus 2,103,012 at F101 (−113,662), and 4,910,984 versus 5,185,184 at F127 (−274,200). — [aggregate shard](../../research/prime_field_relation_next_20261211/split_graph/results-r1-summary-evidence/aggregate-arms.json.xz)
- Setup and rank/recovery are unchanged from dense. Degree solve totals are 728,432 at F83, 1,950,596 at F101 and 4,696,412 at F127, versus dense solve totals 968,586, 3,142,632 and 8,743,452. All misses and original-generator verification are charged. — [aggregate shard](../../research/prime_field_relation_next_20261211/split_graph/results-r1-summary-evidence/aggregate-arms.json.xz)
- Natural secant cache hits are zero in every geometry; cache entries equal root occurrences. The measured saving therefore comes from common normal forms and branch completions, not natural duplicate secant replay. A unit positive control separately verifies zero-cost reuse on a repeated checked root. — [aggregate shard](../../research/prime_field_relation_next_20261211/split_graph/results-r1-summary-evidence/aggregate-arms.json.xz); [source lock](../../research/prime_field_relation_next_20261211/split_graph/source-lock.json)
- Nongraph low-x and hash-x remain above same-base dense on every ladder cell even though they improve over original four-branch controls. They were not pooled with candidate. — [summary](../../research/prime_field_relation_next_20261211/split_graph/results-r1-summary.json)

### Inferences
- The old product arm's degree/quotient-expansion obstruction is overcome for these candidate cells by avoiding sign products. Four finite toy populations do not establish a crossover or scaling law. — [REPORT.md](../../research/prime_field_relation_next_20261211/split_graph/REPORT.md)
- The result should not ratchet an end-to-end baseline: no matched rho, qualified wall time, or complete IC1 pipeline was measured. — [protocol](../../research/prime_field_relation_next_20261211/split_graph/PROTOCOL.json)

### Gaps
- L0 non-isolated exact CPU operation counts only. The 11.179-second launcher duration is operational metadata, not a timing claim. No paid cloud or GPU was used. — [hardware](../../research/prime_field_relation_next_20261211/split_graph/hardware.json); [bench record](../../benchmarks/records/20261212T0234Z-prime-split-graph-degree-preserving-r1.json)
- The complete 12,227,792-byte receipt is represented losslessly by a 53,529-byte summary and 66 deterministic xz shards below 64 KiB. Digest checks and exact reconstruction pass; no S3 availability is claimed. — [validation](../../research/prime_field_relation_next_20261211/split_graph/VALIDATION.json)

## Next action

The parent should integrate local commit and independently replay it before verification language changes. A successor should preregister a same-arity fresh-cell replication and an ablation separating common tail normal forms, branch-completion ordering and secant caching; zero natural cache hits make that ablation necessary. Do not promote to higher arity. `[pcc:unverified]` — [REPORT.md](../../research/prime_field_relation_next_20261211/split_graph/REPORT.md#next-action)
