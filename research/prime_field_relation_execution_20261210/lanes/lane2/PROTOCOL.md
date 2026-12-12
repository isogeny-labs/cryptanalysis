# Frozen protocol — lane 2 algebraic-cluster comparison

Study: `prime-field-relation-lane-2-20261210-v1`
Frozen before outcomes on 2026-12-10. Producer standing only; no PCC claim is created.

## 1. Question and acceptance criteria

Compare presentation changes on identical public prime-field point-decomposition predicates, not on different relation distributions. The required arms are:

1. **Incumbent:** dense membership + `S_3` for two summands; left-comb `RAW_Chain_S3` for three/four summands.
2. **Balanced root-slope:** the four-sign split-graph secant for two summands; balanced merge tree with two root-slope quadratics for three/four summands.
3. **GAG-selected:** all merge-tree presentations in the frozen candidate family are constructed and solved on four natural training targets per cell. The selected presentation minimizes total charged training work, with semantic parity required and ties broken by candidate index. Every candidate, training query, X candidate, miss and witness is charged. `[pcc:unverified]`
4. **Cone-replay:** the GAG-selected presentation is learned once with the existing two-point `MinimalConeSLP` compiler. A complete cold learning panel first identifies up to eight inconsistent natural targets; every one of those cold calls is charged. The first successful generic UNSAT pair is compiled. Replay certifies UNSAT only when its guards accept. Every `NeedsFallback` runs cold F4 and then exact public witness recovery. A replay `CertifiedUnsat` contradicted by the independent group reference is a false negative and also triggers exact recovery. GAG planning and learning work are charged. Replay rows are not called fresh holdouts when the target also appeared in the cold learning panel.
5. **Matched random-presentation:** one candidate from the same ordered family is selected by the frozen per-cell/per-replicate stream. Candidate construction and all evaluation work are charged; no training solves are hidden. `[pcc:unverified]`

A sixth, non-headline **direct public group scan** is the best exact native reference. It performs no F4 and no polynomial evaluation. This prevents a comparison against only a deliberately weaker algebraic baseline.

A solver-stage reduction is retained only as engineering unless the complete charged native pipeline also improves. A new relation source requires fewer unique targets/queries per independent row or a changing witness/rank growth law, not merely smaller matrices, degree, field operations or wall time. `[pcc:unverified]`

## 2. Exact systems and semantic bridge

For `E: y^2=x^3+A x+B` over a small prime field, a split graph satisfies

`h(T)^2-(T^3+A T+B)=a^2 prod_{v in V}(T-v)`, with `|V|=2d` and distinct rational roots.

The two-summand incumbent is `F_V(x),F_V(z),S_3(x,z,r)`. Each of four secant branches retains

- `m^2-x-z-r=0`;
- `x z-r^2-r m^2-A-2ms=0`;
- `epsilon h(x)-m(x-r)+s=0`;
- `eta h(z)-m(z-r)+s=0`.

For arity `m=3,4`, every leaf retains `F_V(x_i)`. The candidate family is the left-comb `S_3` incumbent plus every ordered full binary merge tree with a root-slope merge. Thus there are two candidates at `m=2`, three at `m=3`, and six at `m=4`. Non-root merges use `S_3`; the root-slope equations are the two quadratics in `p256_cuberoot_refutation_cone_ic.rs`.

The semantic bridge is exhaustive over the finite public candidate space, not inferred from matrix size:

- **original to presentation:** every independently enumerated signed group witness is converted to its leaf/internal/slope assignment and every generator must vanish. If a non-root partial sum is the identity, no such finite assignment exists; the tuple is instead carried by an explicit exceptional-identity certificate and counted, never dropped. Thus every original witness has either a polynomial assignment or an exceptional certificate;
- **presentation to original:** every signed tuple whose assignment vanishes on all generators is lifted, sign recovered and group replayed. Target, negated-target and other fibers are counted separately. Every emitted witness must sum to the target. Exceptional-identity tuples are group-replayed by the same independent rule.

The independent reference enumerates every ordered signed base tuple by group arithmetic alone. Identity-target tuples are counted separately and are not silently passed to finite-target polynomial systems. Doubles, tangents, repeated abscissae, empty targets and duplicate relations remain in scope.

## 3. Frozen fixture panel

All targets are natural affine curve points; no planted target contributes to yield, cost, rank or timing. The independent reference covers every finite target. The solver schedule is the deterministic eight-target panel defined below; it is not represented as an all-target solver run.

### Split graph and same-base Semaev systems

- `F17/d2`: `E: y^2=x^3+2x+2`, order 19, generator `(5,1)`, `h=[9,9,4]`, `V=[5,6,10,16]`; all 18 finite targets in the independent reference and the first eight in the solver panel. The matched nongraph control is `W=[0,5,6,10]`, `h=[6,7,6,8]`, with explicit membership retained. Run both bases at `m=2,3,4`.
- `F83/F101/F127`, `d=3,4,5`: regenerate the frozen candidate split graphs using the source ladder's seed 315 and exact hash-selection algorithm. Run the candidate base at `m=2,3,4` on the first eight finite targets, with every finite target retained in the independent reference. Expected identity checks are:
  - `F83`: slug `icv1-fp7-t5-de12415d`, order 79, graph attempts `1/4/23`;
  - `F101`: slug `icv1-fp7-t5-b172aa85`, order 97, graph attempts `3/10/260`;
  - `F127`: slug `icv1-fp7-tm11-1cabae54`, order 139, graph attempts `1/2/62`.

The source's nine saved-system SHA-256 values are pinned in `input-manifest.json`. The lane writes its own canonical fixture hash and does not claim byte equality with a differently serialized source file unless it is actually observed. The 26 historical F127/d5 extraction caps remain historical censored cells; this lane neither rewrites nor re-labels them.

The first four ordered targets of each eight-target cell panel are GAG training targets and the next four are held out. All arms report held-out targets separately. Training witnesses from the selected presentation count toward panel rank; every unselected training solve remains charged. Direct/incumbent/balanced/random arms process the same eight targets once. GAG and cone arms additionally process their declared planning/learning queries. The independent reference still enumerates every finite target for growth and identity. See `AMENDMENT-20261210-preoutcome.md` for the explicit resource amendment.

## 4. Fully charged native pipeline

Cold F4 is used as an exact UNSAT filter. If it reports inconsistency, the exact scan is skipped unless the independent reference contradicts it. If it reports SAT, times out, caps, or is contradicted, exact public recovery runs. The admitted exact recovery enumerates every abscissa tuple and every sign assignment, constructs internal group values, evaluates every generator, and group-replays every zero assignment. No saved F4 basis, producer root list, target pair table, planted index or secret scalar enters discovery.

This exact scan is deliberate: the current recursive GB root extractor does not expose a complete operation counter, so its unpriced arithmetic is not used in the charged native pipeline. F4 matrix/degree metrics remain solver-stage diagnostics. The direct group scan is also fully charged. No total is called complete if a required counter is missing; such a row is `unknown`, never zero.

Charged fields include: graph construction and rejected proposals; presentation construction/search; all F4 and cone-learning attempts; replay and fallback; every X and sign candidate; polynomial-zero and extra fibers; exact scan fallbacks; point lifting and sign recovery; independent rank; exact group witnesses; and wall time. Inversions are separately counted and charged at the predeclared 32 field-mul/add equivalents used by the existing module. Field adds, field muls, group additions/doubles, hashes, rank operations and memory are also retained separately. Independent reference construction/audit cost is reported outside the candidate solver total and then again as solver-plus-audit, never hidden.

## 5. Randomness, pairing and replay

`seed-manifest.json` is part of this freeze. Source ladder seed 315 is intentional reuse for fixture identity, not an independent sample. New planner/random/schedule/replay streams use SHA-256 domain separation and exact-width hexadecimal seeds. Evaluation targets and upstream fixtures are identical across arms. Random presentation is the only arm-changing input stream.

Replicate 0 is the deterministic operation-count panel on every cell. Replicates 0,1,2 run the wall panel in counterbalanced arm order on F17 and the `d=3` cells; `d=4/5` run replicate 0 only. Repeats of incumbent/balanced/cone on identical inputs are repeatability checks, not independent samples. Random-arm replicate streams are independent presentation selections. No seed is rerolled. One representative case per arm is replayed and compared semantically (witness sets, independent rank and exact counters); wall times need not match bitwise.

## 6. Measurements and stopping rules

Primary observables per cell/arm/replicate are: unique targets and solver queries; F4 degree, Macaulay rows, peak columns and field operations; cone active rows, certified misses, fallbacks and false negatives; X/sign candidates, polynomial-zero and extra fibers; exact witnesses and independent rank; charged native work; and wall time. Report ratios as `incumbent/candidate` and `direct-scan/candidate`, with per-cell values and no pooled cherry-picking.

Resource limits: serial Rust, one pinned exposed CPU where available, `RAYON_NUM_THREADS=1`, 2 seconds per cold F4 call, 200,000 columns, 20,000,000 nonzeros, and a 20-minute outer cap for each complete panel invocation. Every timeout/cap is retained and triggers exact recovery. Wall results are **L0 exploratory diagnostics**, not Tier 0/1 speedups. No paid backend, GPU, cloud compute, Sage, Python mathematical prototype, or external target is used. `[pcc:unverified]`

Stop after all frozen cells/replicates or the outer cap. A capped panel is partial and cannot support a complete-panel performance claim. Failed semantic parity, a false certified UNSAT, or a missed witness invalidates the affected arm until exact fallback repairs the final output; the original failure remains in the ledger.

## 7. Predictions and falsification

Pre-outcome predictions are in `PREDICTIONS.md`. In particular, lower degree alone is not accepted as a native gain; cone replay must show zero false negatives and exact SAT fallback on natural targets; and identical final witness/rank growth is evidence against a new relation source.

## 8. Baseline qualifications added before outcomes

Two repository-inventory qualifications are retained without replacing the GAG/balanced/cone objectives:

1. **PKM raw/sym/rrsub per-level widths.** An auxiliary serial `pkm_tower_pilot` panel on `F_786433`, `m=2`, `t=2,3,4`, one natural random target per cell and two-second per-system budget records `level_max_cols: Vec<(degree, n_cols)>` for raw, sym and rrsub. The unmodified baseline binary is run on the same inputs and the instrumented binary must reproduce its global `max_cols`, `n_vars`, `solving_degree_max`, `x_r`, `planted_ok` and timeout fields exactly. This is a per-Graeffe-level diagnostic, not a new phase-1 verdict. The historical global-max replay and the unresolved `--jobs 1` verdict boundary remain unchanged; no cross-jobs or natural-yield conclusion is drawn.
2. **Track 26 candidate comparator.** `PureIC_S3_2LP_GainGraph` and `PureIC_Cold_2LP_TargetEmbed` from `research/prime_ecdlp_cuberoot_ic_20261209/` are named candidate baselines only. Their producer rows are not used as a tuned reference until an independent same-target replay supplies strong rho, complete setup/miss/rank/LA/descent accounting and scalar verification. The archived receipt audit also notes that the archives do not supply matched Pollard-rho timings. They are not substituted for this lane's exact public scan and do not alter its GAG/balanced/cone acceptance criteria.
3. **Post-failure cone diagnostic.** The matched F17 nongraph control exposed two UNSAT targets with `x_R=0`; every target-independent `beta` translation still has the coefficient `x_R^2=0`, so no generic two-point trace exists. This is retained as a negative natural-control result. A separate thin two-column membership fixture (`V=[5,6]`, ordinate graph `h=[8,2]` through the actual base ordinates, same F17 curve, no complete-split graph claim) is run only as a cone correctness diagnostic. It is not used for natural-yield, growth, performance or baseline promotion. Its purpose is to test certified misses and exact SAT fallback on non-planted targets with a generic trace.

## 9. Sources checked

KB revision `d47bbc4827ae4884b5df841f6110b2f2` (stale for December work) was queried for GAG, balanced root-slope, cone replay and the negative form `cone replay false negatives`. A miss is not treated as absence.

- `source:7957bdffd5730cca471c3b5cc8d42003` — `crypto-autoresearcher:knowledge/leads/ecdlp/ic-engine/LEAD-ICE-gag-contraction-planner.yaml`.
- `source:5f1e8c9958e34f20240d7b93da46d1ac` — `crypto-autoresearcher:knowledge/literature/KN-LIT-c9e59d.md`.
- `source:abae5c25dda31ef721a7d9e56490c7c3` — `crypto-autoresearcher:knowledge/leads/ecdlp/ic-prime/LEAD-ICP-split-graph-secant-presentation.yaml`.
- `cryptanalysis:research/p256_cuberoot_refutation_cone_20261209/REPORT.md` and `suite/src/cryptanalysis/p256_cuberoot_refutation_cone_ic.rs` (primary module).
- `crypto:research/prime_factor_base_degree_20261031/SECANT_GRAPH.md`, `parallel_20261031/RESULTS.md`, ladder `core.rs`, `main.rs`, and `spec.json` (read at source worktree revision `157d2bce8d61b18648c6dcf04930090ede4d3d28`).
- `crypto:research/prime_split_graph_triangular_20261210/REPORT.md`, `protocol.json`, and `src/lib.rs` (same source worktree).
- `crypto:research/prime_field_new_leads_20261210/REPORT.md` sections 4–5 (same source worktree).
- `cryptanalysis:research/relation_leads_20261202/l1_rr_presentation/` phase-1 summaries, custody rules and `--jobs 1` amendment.
- `cryptanalysis:research/prime_ecdlp_cuberoot_ic_20261209/REPORT.md` §4 and `data/track26_42bit_2lp_pure_ic.jsonl` (candidate comparator only).
- `crypto:research/s59_prime_field_receipt_audit_20261209/RESULTS.md` (receipt limitation: no matched rho timings in the Track-26 archive).
- KB `source:8e329b62ac6f7c8b266e32794074a12b` and `source:140d2c650058929f0717fa60d152b806` for the shared-Graeffe lead context.

No graphable canonical IC scoreboard changes are authorized by this component study. The lane-specific SVG/PDF records the comparison; canonical leaderboards, curve-transfer graphs and validation ledgers remain unchanged.
