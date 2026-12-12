# Prime-field ECDLP: assessing leads for point-decomposition relation finding

**Review date:** 2026-12-10
**Review base:** cryptanalysis `f85236745`, the canonical December 8 and additional December 10 prime-field assessments, and explicitly named current repository records.
**Standing:** source review only. No new experiment, theorem, PCC claim, leaderboard row, or benchmark row is introduced. Every quoted laboratory result remains `[pcc:unverified]` unless a signed PCC standing is separately named.
**Companion:** [LEAD_MAP.svg](LEAD_MAP.svg); [REPORT.pdf](REPORT.pdf) contains this report and the map.

## 1. Executive assessment

No reviewed lead currently supplies the required object:

> A coordinate-defined, non-enumerative point-decomposition locator that returns exact witnesses and rank-useful relations, with misses, setup, recovery, target descent, memory, and complete cold cost charged below the generic table/enumeration route and ultimately matched rho.

The central obstruction is **search**, not the mean number of decompositions. For a fixed base and arity, changing from Semaev polynomials to principal divisors, secants, tensor networks, or another coordinate model does not by itself change the mean decomposition yield. A useful lead must do at least one of the following:

1. locate decompositions below the generic miss cost;
2. recover witnesses below the generic extraction cost;
3. increase effective sumset coverage or independent rank, rather than duplicate witnesses;
4. reduce setup, linear algebra, or descent enough to lower the whole cold pipeline without hiding a generic join.

Two rankings are necessary.

### Highest scientific upside, but the core algorithm is missing

1. **Translation-stable Boolean `Report_T` / support selectors.** The most direct route to an output-sensitive incidence oracle and a conditional `Õ(p^(2/5))` design. No such reporter is currently known in the required model. `[pcc:unverified]`
2. **Coordinate-specific six-term multi-output locators.** A sub-cubic 3+3 locator would beat the current generic build/miss scaling; independent target rank must be designed in from the start. `[pcc:unverified]`
3. **Frobenius–Stickelberger sparse-circuit decoding.** The exact Wronskian identity survives, but the required minimum-weight decoder is unresolved and standard Prony/Berlekamp–Massey structure looks random-like.

### Best next executable work, initially solver/representation work

1. **Split-graph shared-branch triangular/FGLM extraction.** It has an exact degree reduction, saved systems, complete toy references, and a concrete missing implementation. It is the clearest next falsifier.
2. **GAG presentation planning, balanced root-slope splitting, and learn-once refutation-cone replay on those same systems.** These are recent solver-stage leads with reported component or wall improvements. They should share one fixture and one accounting boundary so that representation gains cannot be mistaken for relation-source gains.
3. **The selected generalized-Jacobian section census.** This is a small, independent falsifier with an exact full-fiber reference. It is worth running as a bounded side experiment, not as a presumed exponent route.

The fixed-`m` formal engine and hashed-factor-base/tensor construction remain separate **asymptotic audit lanes**, not near-term executable PDP solvers. Generic pair tables, large-prime graphs, compact layouts, and factor-base-step walks remain useful baselines and engineering ratchets, not candidates for an exponent claim without a new locator.

## 2. The common cost and evidence test

Let `S_m` be the set of distinct signed `m`-sums admitted by the chosen base conventions. For a uniform target `R` in a prime-order group of size `r`, write

`λ_R = (# admitted decompositions of R) / r`, with mean approximated by `|S_m|/r` only under the stated random-sum model.

This notation avoids hiding sign, repetition, orbit, cofactor, and subgroup conventions in a universal `B^m/(m!r)` formula. The expected work per group-checked relation is schematically

`C_relation ≈ C_miss / λ_R + C_witness + C_duplicate/rank`.

The whole route additionally pays base and solver setup, independent-rank certification, final linear algebra, target descent, and scalar replay. A presentation that leaves `λ_R` unchanged must win through the other terms.

Every serious candidate should satisfy the following contract:

- accept an arbitrary target solely through public curve coordinates;
- include all misses, failed extractions, retries, rejected constructions, and censored cells;
- return and independently replay every group witness;
- measure distinct and independent rows, not only raw relation count;
- charge setup and reusable advice explicitly, with cold one-target cost primary;
- compare against the strongest applicable same-target rho, including automorphism discounts on special curves;
- retain memory, growing-size behavior, fresh holdouts, and independent replay.

A smaller matrix, lower handled degree, lower-time planted solve, or direct P-256 cell is a component result. It is not yet a relation-finding advance.

## 3. Ranked lead table

### 3.1 High-upside missing primitives

| Lead | What is established now | Missing discriminator | Assessment |
|---|---|---|---|
| `Report_T` / support selectors | Exact finite incidence models and a complete conditional coordinate interface | Output-sensitive `Õ(n+h)` reporting, including translated lists, without hidden quadratic preprocessing | **Top upside; core open.** Implement it or prove a scoped lower bound before further census work |
| Six-term coordinate locator | Generic 3+3 tables and complete toy controls; an exact affine-rank obstruction | Sub-cubic table/miss work plus enough independent residual descriptors | **Top upside; core open.** Rank must be part of the locator design |
| Wronskian sparse decoder | Exact identities for `m=3,4,5`; associative-bilinear no-go is scoped | Minimum-weight prescribed-element circuit decoder beating enumeration | **Top upside; high risk.** Do not repeat Berlekamp–Massey nulls; test a genuinely different decoder |

### 3.2 Executable algebraic cluster

| Lead | What is established now | Missing discriminator | Assessment |
|---|---|---|---|
| Split-graph secant extraction | Exact `d+1` versus `2d+1` homogeneous degree reduction and actual toy F4 comparisons | Shared four-sign elimination and exact roots without coordinate-cube or pair-table search | **Best executable next test.** Current scope is two summands; higher arity remains a separate obligation |
| GAG / balanced splitting / cone replay | Source-reported matrix-cell, degree, operation, or wall reductions at fixed scope | Identical solution sets and lower total natural-relation cost after planning, misses, lifting, and recovery | **Promising solver arms, not yet a new relation source.** Test on the split-graph fixture |
| PKM / Riemann–Roch / shared coefficient | Exact low-degree presentations; `rrsub` can narrow matrices about like symmetrization | A strict complete-chart degree/work reduction and non-enumerative membership | **Keep as algebraic baseline and possible component lead.** Do not infer reach from width |

### 3.3 Relation sources, asymptotic lanes, and baselines

| Lead | What is established now | Missing discriminator | Assessment |
|---|---|---|---|
| Selected generalized-Jacobian section | Exact full-fiber split frequencies and negation symmetry | Selected-section split and independent-rank yield above uniform-fiber selection | **Good small falsifier.** A bias alone would not establish an exponent change |
| Isogeny-transported relations | Exact scalar/relation transport; tested yield conservation | A source-native solver advantage exceeding map construction and point evaluation | **Conditional, special-family route.** Run only after a source-native win exists |
| Xedni / global lifts | Exact relation plumbing and target-selection improvement; fixed-base harvest found only line relations | Forced dependence with non-line information and a charged coordinate-to-lift interface | **Deprioritize generic high-rank selection.** Reopen only with a new dependence mechanism |
| Fixed-`m` and tensor/BTN | Strong external asymptotic claims and substantial formal/native artifacts | Complete semantic/proof audit and an experiment entering the actual fast/recursive path | **Theory audit, not practical PDP baseline.** Fallback cells do not test the claim |
| Global surface height/lattice | Surface relation machinery and certification methods | Uniform public coordinate-to-section lift, specialization, and modular scalar recovery | **Construction obligation before simulation.** Currently an interface proposal |
| Generic tables / LP graphs / walks | Useful cold baselines and constant-factor improvements | A non-generic locator; generic time–memory and birthday obstructions remain | **Retain for engineering and controls, not exponent claims** |

All source-reported laboratory outcomes summarized in these tables are `[pcc:unverified]`.

## 4. The three high-upside missing algorithms

### 4.1 Translation-stable `Report_T`

The Dickson `m8` study defines the required operation precisely: given two coordinate lists, report every indexed pair whose sum lies in the chosen Dickson set, in output-sensitive near-linear time, and support a common target-dependent translation of one list. The explicit methods currently test quadratic pair sets or use a quadratic norm/gcd predicate. `[pcc:unverified]`

This is a well-posed lead rather than a vague “fast 8SUM” hope:

- the reporter supplies four-sum incidences;
- translated lists supply target-dependent descent;
- full point labels permit exact eight-label witness replay;
- overlap filtering, coloring, output volume, memory, and rank are separately charged.

The same record also supplies important negative structure: scalar separability and constant-rank global Boolean kernels are ruled out only in their stated scopes. They do **not** establish that a specialized rectangle reporter is impossible.

**Next discriminator:** implement the smallest exact reporter against the frozen census, with an independent mutation check and an instrument that exposes any internal quadratic join. A lower-bound attempt must name its algebraic-batch model. More supply censuses without this primitive do not advance the lead.

### 4.2 Six-term multi-output coordinate locator

The generic 3+3 construction pays cubic table and miss work in the base size, leading to the recorded ideal `p^(3/5)` balance rather than cube root. The required improvement is a coordinate-specific multi-output locator below that cubic scaling. `[pcc:unverified]`

The affine-rank lemma is equally important. Witnesses from one nonzero residual cannot identify the target scalar from their linear rows alone; two distinct residual batches with the same fixed coefficient sum have an explicit ambiguity as well. Three non-collinear descriptor rows remove that particular obstruction, while special same-residual/different-`β` collisions can also determine the scalar but are not assumed free.

**Next discriminator:** require both sub-cubic location and a rank-valid batch design. A locator returning many witnesses of one or two residuals can look productive while leaving the target ambiguous.

### 4.3 Frobenius–Stickelberger sparse-circuit decoding

The Wronskian formulation gives an exact decomposition identity in jet coordinates. It is a genuinely different algebraic object from another Semaev presentation. However, the jet sequences tested have random-like linear complexity, and the naive associative-bilinear route is closed only within its stated dimension scope. `[pcc:unverified]`

**Next discriminator:** specify one decoder for the prescribed-element minimum-weight circuit problem and compare it with exhaustive circuit search and a random-base control. Non-associative or projective models remain legitimate successors; another determinant identity or Berlekamp–Massey run is not the missing experiment.

## 5. The executable algebraic cluster

### 5.1 Split graph: strongest next falsifier

For a completely split degree-`d` ordinate graph, the secant presentation has homogeneous top-ideal degree `d+1`, compared with `2d+1` for the same-base dense presentation. Actual stock-F4 experiments also observed lower handled degree and matrix width relative to matched secant controls. Against the same-base dense arm, however, branch-summed reduced pairs/rows increased, and complete field-operation cost remains unknown. The original 26 extraction-capped cells remain censored; offline saved-basis verification does not supply operational discovery. `[pcc:unverified]`

The next implementation is therefore exact and well bounded:

1. share elimination across all four sign branches;
2. construct a triangular or rational-univariate representation;
3. recover every root, sign, and group witness without coordinate-cube enumeration;
4. compare same-base dense, original secant, shared secant, and matched nongraph arms;
5. charge graph construction, rejected proposals, misses, deduplication, rank, and recovery;
6. retain the historical caps and add doubles, inverses, identity, repeated roots, and unsatisfiable targets.

**Positive closure:** identical root sets and rank, with total relation cost at most `0.90` of the same-base dense arm on three consecutive development sizes and fresh holdouts.
**Negative closure for this extractor:** pair enumeration returns, or total cost is at least `1.10` times dense on three consecutive sizes.
**Scope even if positive:** the present theorem is two-summand. Higher arity and a cold sub-rho threshold are new obligations, not automatic consequences.

### 5.2 Put GAG, balanced splitting, and cone replay on the same fixture

The GAG atlas record reports a `0.110x` monolithic/chained matrix-cell ratio at fixed extension-field scope with identical verified relations. That is a solver-stage effect, not a prime-field cold result. `[pcc:unverified]`

Two newer cryptanalysis mechanisms deserve controlled inclusion:

- **Balanced root-slope quadratic splitting:** source-reported one-degree reductions and lower cold work on small PKM/T2-Dickson cells, including direct large-prime field evaluations. The same record reports unfavorable growth in the cryptographic regime. `[pcc:unverified]`
- **Learn-once minimal active refutation-cone replay:** source-reported per-query and cold wall reductions with exact SAT/UNSAT parity, while its measured operation-growth ratios remain far above the cube-root requirement. It is principally a certified-miss/solver accelerator, not a relation source. `[pcc:unverified]`

Run these as additional arms on the split-graph and Semaev systems, with a random-presentation control and a semantic bridge in both directions. Charge presentation search, all X candidates, extra fibers, lifting, sign recovery, misses, and independent rank. A component win should be retained as engineering; only a falling total query/witness growth law changes the scientific ranking.

### 5.3 PKM, principal divisors, and shared coefficients

The December 2 Riemann–Roch study replaces the high-degree symmetrized summation polynomial with quadratic norm equations. In the completed rows, `rrsub` narrows matrices about as much as the existing symmetrized presentation but does not extend reach; no arm completed `m≥5`. Its original gate failures are not a clean mathematical closure: the required `--jobs 1` rerun has no verdict in the checked record. `[pcc:unverified]`

Accordingly:

- preserve `rr`/`rrsub` as exact presentation baselines;
- finish the frozen rerun before claiming a method limit;
- promote shared-coefficient work only after a strict complete-chart degree and fully charged work reduction;
- require a sub-`B`-degree membership test after Semaev substitution or another non-enumerative locator before reopening the broader algebraic-membership route.

PKM, APS, McGuire–Mueller, and Kudo–Yokota remain essential literature comparators. Their documented improvements over other prime-field IC variants are not improvements over generic rho.

## 6. Relation-source leads outside the algebraic cluster

### 6.1 Generalized-Jacobian selected sections: run the small falsifier

The complete degree-three fiber has fully split fraction approximately `1/6` and 2-smooth fraction approximately `2/3` on both S59 fixtures. These are reference frequencies, not a candidate advantage. The selected torsion section's split frequency remains unmeasured, and negation symmetry imposes exact finite parity constraints on any selected-section rate. `[pcc:unverified]`

The next experiment should compare selected, uniform-fiber, and independently randomized sections on frozen classes, then recover signed points and measure independent rank. Stop if the selected distribution matches the reference within the frozen uncertainty, if selection uses hidden scalar information, or if evaluation/recovery costs exceed direct divisor sampling.

### 6.2 Xedni: selection improved; relation supply did not

The fresh target-bearing selector met its frozen stage-level selection rule: recoveries increased from 24 to 26 among 1,219 `ok` rows, while certified-relation counts stayed exactly `61 = 61`. It did not change lift success, relation supply, or the classical yield obstruction. `[pcc:unverified]`

The fixed-factor-base harvest found only line relations and no non-collinear relations at bit sizes at least 16. The bounded-lift interpretation is that lifts decode short relations already present modulo `p`; they do not manufacture a new factor-base relation distribution. Recent rank controls also show why higher Mordell–Weil rank alone is not a dependence mechanism. `[pcc:unverified]`

Do not prioritize more generic high-rank or target-ordering panels as a relation-source advance. Reopen for forced-rank-at-least-three lifts with line/conic alias classification, a demonstrated non-line relation family, or a new global coordinate-to-section construction with scalar-compatible specialization.

### 6.3 Isogeny transport: a cost question, not a yield question

An isogeny that is an isomorphism on the target subgroup transports both the DLP and every relation by additivity. The reviewed transport checks are consistent with exact conservation. Thus transport cannot itself create a coverage or mean-yield advantage. `[pcc:unverified]`

The only viable version is: produce relations on a source curve with a genuinely cheaper special algebraic solver, then pay map construction, every base/target/witness evaluation, target descent, and final verification. Use source/target × generic/special-base arms and wrong-map/noninjective controls. Without a source-native win, transport is strictly extra work.

### 6.4 Global elliptic-surface height/lattice interface

This remains a construction obligation, not an experiment-ready algorithm. Exhibit a uniform surface and sections from arbitrary public coordinates, a public specialization compatible with the order-`r` subgroup, bounded heights and lattice dimension, and recovery of the target scalar modulo `r`. A finite-field fiber relation or a planted global integer relation does not supply these bridges. On pairing-friendly surface panels, the reference must include MOV/Frey–Rück plus finite-field DLP, not only rho.

## 7. Leads to retain only as baselines or deprioritize

### Generic table, large-prime, and walk methods

- Pair tables, `k`-sum tables, compact layouts, anchor compression, and large-prime gain graphs are valuable engineering baselines. Generic table/enumeration methods remain subject to their time–memory and birthday models. `[pcc:unverified]`
- Recent pure-algebraic 2-LP results are useful IC-versus-IC ratchets, but their reported relation-collection scaling remains above the square-root target. The model-specific “floor” is not a universal lower bound on every coordinate algorithm. `[pcc:unverified]`
- Factor-base-step rho walks had no tested arm cheaper than plain rho after setup was charged. They harvest relations at the generic birthday rate and should not be reopened without a cheap quotient or a different collision mechanism. `[pcc:unverified]`

### Factor-base statistics and special curves

- Mean-yield conservation has been exact across many tested geometries. New base statistics require growing held-out coordinate-visible bias, independent-rank benefit, and a charged subquadratic qualifying-pair generator. `[pcc:unverified]`
- Automorphism-equivariant PKM is special-curve work. Automorphic images of a relation are scalar duplicates, and any gain must survive the same automorphism discount in the rho reference.
- Same-field higher-genus covers are not a promising generic prime-field PDP shortcut under the catalogued cost model: ambient order inflation overwhelms the destination solver. A new explicit map with a different cost law would be required.

### Asymptotic and exotic lanes

- **Fixed-`m` formal engine:** the external claim is time `p^(2/m+o(1))`, hence `p^(1/3+o(1))` at `m=6`, with `p^(1/6+o(1))` space. Finish the semantic/formal audit of the complete ECDLP reduction, coverage, and linear-algebra bridge before treating it as an algorithmic baseline. `[pcc:unverified]`
- **Hashed factor base / BTN:** retain as a conditional asymptotic lead. Recorded native experiments used the fallback path; only recursive `root_u>0`, complete native-source/native-width cells test the actual mechanism. `[pcc:unverified]`
- **List decoding:** deprioritize as a near-term PDP locator while candidate enumeration and the authors' own concrete-cost boundary dominate. This is not a proof that every sparse decoder fails.
- **Class-group, elliptic-unit, Miller-cocycle, EDS/net, and pairing routes:** none currently supplies the transparent nonlinear coordinate encoding and charged inverse needed for generic PDP relation finding.
- **Naive Coppersmith, SAT, SMT, and low-weight-base repeats:** retain exact solver improvements, but do not expect a new relation exponent without a new locator or coordinate-visible structure.

## 8. Recommended execution order

1. **Split-graph shared-branch triangular/FGLM extraction.** Use the saved systems and exact group references. Include the 26 historical capped cases as extraction tests, not as successes or failures to discard.
2. **On the identical systems, compare GAG, balanced root-slope splitting, and cone replay.** This creates one controlled algebraic cluster instead of three incompatible fixed benchmarks.
3. **In parallel, make `Report_T` a build-or-bound problem.** The deliverable is an output-sensitive translated reporter or a scoped lower bound, not another incidence census.
4. **Require the six-term locator to satisfy its rank theorem.** Test sub-cubic location and at least three non-collinear residual descriptors together.
5. **Specify one non-Prony sparse-circuit decoder.** Compare against exhaustive prescribed-element search and random controls before funding a larger Wronskian panel.
6. **Run the selected-section census as a bounded independent falsifier.** Promote only a held-out split/rank increase with cheaper evaluation and recovery.
7. **Attempt isogeny transport only after a source-native solver win.** Otherwise preserve the conservation result and spend nothing on another transport panel.
8. **Keep fixed-`m`/tensor work in a separate proof-and-kernel audit.** Do not substitute fallback or nonrecursive cells for the claimed fast mechanism.
9. **After any locator succeeds, run the full cold gate.** Fresh public targets, all misses and setup, independent rank, target descent, scalar replay, memory, growing sizes, matched optimized rho, and independent replay are mandatory.

The immediate practical objective should be a **verified improvement over the named IC baseline**, even if the gap to rho remains large. Exponent language is premature until the locator and whole-pipeline growth laws are measured. `[pcc:unverified]`

## 9. Sources checked

### Knowledge base and atlas

KB revision `d47bbc4827ae4884b5df841f6110b2f2`, last refresh `2026-11-20T01:04:31Z`, `hybrid_current=false`. Queries covered prime-field PDP, relation finding, negative forms, split graphs, GAG, algebraic membership, Xedni, PKM/APS/Kudo–Yokota, and generic-table obstructions. A KB hit was used as a lead to the primary file, not as proof.

Key opened sources:

- `source:0796a6e7f562f7a1e9ef2d54d338f74e` — `crypto:research/notes/ecdlp-general/RESEARCH_ECDLP_STATE_OF_THE_ART.md`.
- `source:abae5c25dda31ef721a7d9e56490c7c3` — split-graph atlas card and next extractor.
- `source:f79857b34aaea8b63405d16c7cb8b427` — generic-table decomposition obstruction and revisit threshold.
- `source:7957bdffd5730cca471c3b5cc8d42003` — GAG presentation planner.
- `source:703208c6bf5a5d11e00b1310f71bf07f` — algebraic-membership and mean-yield conservation.
- `source:140d2c650058929f0717fa60d152b806` — shared-coefficient membership.
- `source:93777f878ea9578e31b951b83b110fb7` — Xedni lifting scope and revisit conditions.
- `source:6dc4aae8f15ea3520242d94af9fcf8e8` — isogeny-transported relation yield.
- `source:13c233fff93bab742d135ed6c12bb7b6` — `crypto:research/notes/index-calculus/RESEARCH_PKM_TOWER_ORACLE.md`.

The canonical atlas transcription in `crypto:research/prime_field_lead_assessment_20261208/ATLAS.md` was checked for all 30 `ic-prime` rows and directly relevant engine/exotic/transfer rows. A fresh sparse clone of `crypto-autoresearcher` could not run `tools/lead_atlas.py` because the repository's vault deployment `KEY` is unavailable in this runtime. This is an access limitation, not evidence of atlas absence.

### Primary current records

- `crypto:research/prime_field_lead_assessment_20261208/{REPORT,ATLAS}.md` — canonical top-three leads and scoped dispositions.
- `crypto:research/prime_field_new_leads_20261210/REPORT.md` — split-graph/GAG/transport/section execution ranking.
- `crypto:research/m61_dickson_m8_incidence_20261204/REPORT.md` — `Report_T` definition, model, and kernel obstructions.
- `crypto:research/prime_cube_threshold_20261207/AFFINE_RANK_BARRIER.md` — residual-batch rank ambiguity.
- `crypto:research/prime_field_ic_lab_20261205/SUBEXP_STATUS.md` — Wronskian decoder and tensor/BTN boundaries.
- `crypto:research/prime_factor_base_degree_20261031/SECANT_GRAPH.md` and `parallel_20261031/RESULTS.md` — exact secant theorem and actual F4 outcomes.
- `crypto:research/generalized_jacobian_degree_three_census_20261209/{RESULTS,SECTION_SYMMETRY}.md` — full-fiber references and selected-section parity.
- `cryptanalysis:research/relation_leads_20261202/{README,PROTOCOL}.md` — principal-divisor, lift-harvest, and factor-base-step-walk experiments.
- `cryptanalysis:research/xedni_target_relation_20261118/RESULTS.md` — target-selection gain with unchanged relation supply.
- `cryptanalysis:research/xedni_lift_relations_20261209/README.md` and `xedni_rank_controlled_relations_20261210/README.md` — exact lift plumbing and rank limits.
- `cryptanalysis:research/prime_ecdlp_cuberoot_ic_20261209/REPORT.md` — pure-IC large-prime and PKM model boundaries.
- `cryptanalysis:research/p256_cuberoot_refutation_cone_20261209/REPORT.md` — balanced splitting and cone-replay solver results and growth limits.

### Database and canonical graphs

The ecdb schema, prime boundary records, family-B leaderboard, and claim summaries were queried after reading `crypto:ecdb/docs/AGENTS.md`. The source of record remains `crypto:docs/ic/boundary_targets.json`, `crypto:docs/ic/leaderboard.json`, and the producer artifacts named there. The prime `/vs_rho` boundary remains `not_achieved` in the checked record. `[pcc:unverified]`

No new graphable measurement or promoted correction was produced. The canonical boundary ledger, leaderboard, progress timeline, transfer graphs, and scoreboards therefore remain unchanged. This report adds a lead-assessment map only.

## 10. Deliverable and validation boundary

- Report, editable SVG, and combined PDF are supplied in this directory.
- No randomized experiment, benchmark, profiler session, or paid compute was launched.
- No PCC claim was minted; all interpretations and quoted results are `[pcc:unverified]`.
- No new mathematical theorem is claimed, so no new Lean theorem is required. Existing formal artifacts cover only their own statements and hypotheses.
- Existing obstruction records to reuse include `problems/prime31-exact-pair-spectrum-query.md`, `problems/lifts-only-decode-existing-short-relations.md`, `problems/rr-presentation-narrows-but-does-not-reach.md`, and `problems/hashed-ecdl-tensor-backend.md` in the relevant repositories.
