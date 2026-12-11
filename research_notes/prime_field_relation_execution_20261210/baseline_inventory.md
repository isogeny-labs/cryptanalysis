# Prime-field PDP and relation-generation baseline inventory

**Baseline date:** 2026-12-10
**Integration parent:** `0ec8a6ce0578426ecbdac91cdeababeeb54aaec1`
**Artifact scope:** preservation of the completed inventory only. No research was repeated and no experiments were run for this artifact.

## Bottom line

The completed inventory contains substantial work on prime-field point decomposition, but found **no measured or proved sub-Pollard-rho ECDLP pipeline**. `[pcc:unverified]` The strongest current results are **stage-local engineering improvements**:

1. **Two-large-prime \(S_3\) gain-graph collection** has the broadest recent scaling panel and real implementation, with cold multiplication slopes around \(0.75\). It is the first candidate to replay independently, but its own slope is well above rho’s \(0.5\), and it has no matched same-target rho qualification. `[pcc:unverified]`
2. **Balanced PKM root-slope systems and refutation-cone replay** reduce selected F4 degrees and wall times. They do not yet change the exploding operation growth. `[pcc:unverified]`
3. **Reusable pair-root indexing** gives large producer-local M31 speedups, including a complete recovery, but lacks an admitted fresh-target/rho panel. `[pcc:unverified]`
4. **Batched prime MITM** gives genuine but modest wall-time gains after accounting effects are removed; its distance to rho grows. `[pcc:unverified]`
5. **Cubic-torus seed rows** improve toy cold IC against matched IC controls, while rho and BSGS remain faster. `[pcc:unverified]`

The main structural conclusion is that **relation yield and relation-search cost must be separated**. Equal-size factor bases have the same total representation count. Consequently, useful progress must come from a cheaper decomposition oracle, better relation rank/collection, or lower fully charged setup and descent cost—not from merely changing factor-base shape.

Unless a result is explicitly described below as a proof or formal identity in the cited source, numerical results are producer-reported **`[pcc:unverified]`** assertions. Local replay, scalar checking, Lean receipts, and producer-side audits are not treated here as signed PCC verification.

---

## 1. Ranked active leads

### 1. Two-LP \(S_3\) gain graphs: strongest scaling panel, but not cube-root

**Evidence**

- Report: `/home/adamburan/cryptanalysis/research/prime_ecdlp_cuberoot_ic_20261209/REPORT.md`, especially §§1 and 4.
- Implementation: `/home/adamburan/cryptanalysis/research/prime_ecdlp_cuberoot_ic_20261209/src/phase6_42bit_montgomery_2lp_ic.c`
  - `SignedGainDSU`
  - `gain_graph_sieve_worker_p6`
  - `run_two_stage_pure_ic_p6`
  - `run_cold_target_embed_2lp_p6`
  - Montgomery arithmetic, batched inversion, incremental echelon rank checks, and Wiedemann final LA.
- Raw rows: `/home/adamburan/cryptanalysis/research/prime_ecdlp_cuberoot_ic_20261209/data/track26_42bit_2lp_pure_ic.jsonl`
- Derived summary: `/home/adamburan/cryptanalysis/research/prime_ecdlp_cuberoot_ic_20261209/data/phase6_summary.json`

**Reported measurements** `[pcc:unverified]`

- Twenty-six curves spanning 16–42 bits.
- Two-stage 2-LP asymptotic-20+ cold multiplication slope: **0.7601**.
- Cold target-embedded 2-LP asymptotic-20+ slope: **0.7534**, reported 95% CI \([0.7446,0.7621]\).
- The 42-bit `nist_a3_L42` target-embedded run reports **27.659 s** and \(140.43\) billion field multiplications.
- The report records scalar-blind `[x]G=Q` checks, but these remain producer-side evidence.

**Assessment**

This is real relation-generation machinery, not just a complexity note: algebraic locus construction, \(S_3\) root scans, two-tier large-prime percolation, signed gain-graph reduction, rank certification, LA, and target embedding are present.

It does **not** support the directory’s cube-root framing:

- The measured cold slope is approximately \(0.75\), not \(1/3\), and is above rho’s \(0.5\).
- The reported \(3/4\) “floor” is a theorem about the report’s own sub-\(\sqrt n\), large-prime \(S_3\) model, not a universal lower bound on prime-field PDP.
- No optimized, same-target rho arm establishes an end-to-end advantage.
- Tiny Wiedemann times on compressed toy cores do not remove the relation-collection bottleneck.

The related \(L(4O)\) Newton-parabola engine in `/home/adamburan/cryptanalysis/research/prime_ecdlp_cuberoot_ic_20261209/src/phase4_pure_algebraic_ic.c` is also a genuine alternate sieve, but its reported cold slope is **0.9005**. Its \(1.27\times\)–\(1.39\times\) improvement over the 0-LP arm is an IC-vs-IC stage result, not a sub-rho result. `[pcc:unverified]`

**Priority:** highest for independent replay and accounting qualification; do not tune further until the existing result survives that replay.

---

### 2. Balanced PKM root-slope and refutation-cone replay

**Evidence**

- Report: `/home/adamburan/cryptanalysis/research/p256_cuberoot_refutation_cone_20261209/REPORT.md`, §§3–4.
- Rust implementation: `/home/adamburan/cryptanalysis/suite/src/cryptanalysis/p256_cuberoot_refutation_cone_ic.rs`
  - `MinimalConeSLP`
  - `compile_minimal_refutation_cone`
  - `replay_compiled_slp`
  - `build_pkm_system`
  - `CertPruneMode::FirstCriterionOnly`
  - `BAL_RootSlopeQuad`.

**Reported measurements** `[pcc:unverified]`

- Balanced root-slope splitting lowers solving degree by one on selected cells:
  - \((4,2):6\to5\)
  - \((3,3):6\to5\)
  - \((4,3):7\to6\). `[pcc:unverified]`
- The \((4,3)\) cell reports an **18.8×** wall reduction and lower memory.
- Twenty-four paired cold solves report **3.39–3.99×** wall improvement over the raw chain at \((4,2)\).
- Cone replay reports **2.22–3.22×** per-query wall gains on real P-256 field arithmetic and a **2.52×** geometric-mean cold gain over 36 paired toy solves.
- These gains coexist with severe operation growth:
  \[
  q_{\rm cone}(2)=2.00,\quad q_{\rm cone}(3)=5.01,\quad
  q_{\rm cone}(4)=9.06,\quad q_{\rm cone}(6)>14.7.
  \]
- On the symmetric weighted tower, almost all rows remain active; the large pruning percentages occur mainly on asymmetric or unweighted presentations.

**Assessment**

These are useful **presentation and replay-engineering gains**. They do not yet establish a scalable decomposition method:

- The balanced presentation has only selected small-\((m,t)\) evidence.
- Cone replay preserves the cold operation-growth law.
- UNSAT refutation speed is not natural relation yield.
- SAT fallback, compilation, finite-domain substitution, and root recovery must all be charged.
- Computations over the P-256 field at small \((m,t)\) are not a 256-bit ECDLP recovery.

**Priority:** high, but as a controlled scaling experiment against raw PKM—not as another small-cell demonstration.

---

### 3. Riemann–Roch PKM presentations: narrower matrices, unresolved frontier

**Evidence**

- Main report: `/home/adamburan/cryptanalysis/research/relation_leads_20261202/README.md`, §§1–2 and corrections in §7.
- Obstruction record: `/home/adamburan/cryptanalysis/problems/rr-presentation-narrows-but-does-not-reach.md`
- Implementation: `/home/adamburan/cryptanalysis/suite/examples/pkm_tower_pilot.rs`
  - `sym_system`
  - `rr_system`
  - `rrsub_system`
  - shared Graeffe-level construction
  - current output records only global `max_cols`.
- Raw summary: `/home/adamburan/cryptanalysis/research/relation_leads_20261202/l1_rr_presentation/summary_phase1.json`
- Per-kind table: `/home/adamburan/cryptanalysis/research/relation_leads_20261202/l1_rr_presentation/table_phase1.md`

**Reported measurements** `[pcc:unverified]`

Paired raw/presentation widest-matrix ratios:

| \(m\) | raw/rr | raw/rrsub | raw/sym |
|---:|---:|---:|---:|
| 2 | 1.57 | 1.83 | 1.66 |
| 3 | 1.32 | 2.42 | 2.17 |
| 4 | 0.64 | 1.37 | 1.34 |

- `rrsub` is close to the existing symmetrized presentation, but neither RR arm reaches a larger \(N\) than raw.
- No raw/RR row completes at \(m\ge5\).
- At the \(m=2,N=16\) frontier, all three presentations are wider than raw on Kummer and Dickson towers, but narrower on the sampled isogeny rows.
- The suspected explanation is that the shared Graeffe tower, rather than the first summation-polynomial level, dominates the frontier. That explanation is explicitly unmeasured.

**Protocol caveat**

The original `rr` FAIL was contention-confounded: rows that timed out under `--jobs 2` finish in about 30 seconds alone. The required `--jobs 1` A2 rerun never produced a final verdict; the fourth launch was lost to a container restart. Existing aborted-run evidence includes:

- `/home/adamburan/cryptanalysis/research/relation_leads_20261202/l1_rr_presentation/runs/LEAD-pkm-rr-presentation-20261202/20261203T170458Z-phase1/ABORTED.md`
- The fourth loss is recorded in commit `7e2e4eb5f`.

Thus the stable conclusion is **“narrowing without demonstrated reach gain,” not a clean impossibility result**. `[pcc:unverified]`

**Priority:** highest-information instrumentation task: per-level matrix widths.

---

### 4. Reusable pair-root indexing on M31

**Evidence**

- Results: `/home/adamburan/cryptanalysis/suite/docs/ic/runs/fp-m31-pair-roots-20261127/RESULTS.md`
- Protocol: `/home/adamburan/cryptanalysis/suite/docs/ic/runs/fp-m31-pair-roots-20261127/PROTOCOL.md`
- Raw panel: `/home/adamburan/cryptanalysis/suite/docs/ic/runs/fp-m31-pair-roots-20261127/raw/panel.json`
- A/A control: `/home/adamburan/cryptanalysis/suite/docs/ic/runs/fp-m31-pair-roots-20261127/raw/aa.json`
- Complete recovery: `/home/adamburan/cryptanalysis/suite/docs/ic/runs/fp-m31-pair-roots-20261127/raw/e2e-retry.json`
- Native implementation and API context: `/home/adamburan/cryptanalysis/crates/prime-field-auxiliary-ic/README.md`

**Reported measurements** `[pcc:unverified]`

- Four-summand decomposition speedups: **18.86–19.08×** on the matched panel. `[pcc:unverified]`
- Three-summand cells report **18.00–19.40×**, but produce zero relations and therefore measure failed-query cost, not useful relation throughput.
- Complete Q0 recovery:
  - baseline 56.453 s;
  - candidate 3.240 s;
  - **17.42×** producer-local cold reduction.
- Both arms produced 69 relations, rank 68, and the same recovered scalar; an independent local group-law replay checked the answer.

**Assessment**

This is one of the clearest engineering improvements: reuse target-independent signed pair roots instead of reconstructing them for every query. It is not yet a qualified baseline improvement because it lacks: `[pcc:unverified]`

- an admitted isolation tier;
- a fresh-target panel;
- a matched optimized rho;
- signed independent replay. `[pcc:unverified]`

**Priority:** worth a proper fresh-target qualification panel before adding more factor-base variants.

---

### 5. Batched prime MITM: genuine gain after accounting separation

**Evidence**

- Main audit: `/home/adamburan/cryptanalysis/suite/docs/ic/runs/prime-batched-mitm-verify-20261123/README.md`, §§1–5.
- Frozen protocol: `/home/adamburan/cryptanalysis/suite/docs/ic/runs/prime-batched-mitm-verify-20261123/PROTOCOL.md`
- Independent-recompute scripts:
  - `/home/adamburan/cryptanalysis/suite/docs/ic/runs/prime-batched-mitm-verify-20261123/audit.py`
  - `/home/adamburan/cryptanalysis/suite/docs/ic/runs/prime-batched-mitm-verify-20261123/recompute_audit.py`
- Raw archives and validator reports are retained in the same directory.

**Reported measurements** `[pcc:unverified]`

After separately pricing negation folding and native setup:

- Genuine wall gain against the same-fold, same-price scalar control:
  - **1.37×** at 24 bits;
  - **1.50×** at 28 bits;
  - **1.65×** at 32 bits.
- At each arm’s own optimum, priced-\(S\) improvement is approximately **2.1–2.2×**, not continually growing.
- Lead \(S/\rho\) at its own optimum:
  - 6.3 at 24 bits;
  - 12.6 at 28 bits;
  - 20.5 at 32 bits. `[pcc:unverified]`

**Assessment**

This is a legitimate **engineering improvement over an IC baseline**, but much of the original headline was folding and pricing rather than batching. The growing rho gap is consistent with the pair-table family law. `[pcc:unverified]`

The separate batch-ECDLP study also found no crossover:

- `/home/adamburan/cryptanalysis/docs/ic/runs/batch-ecdlp-crossover-20261123/README.md`
- At \(K=4096\), pair-table IC remained slower than folded batch rho at 20, 24, and 28 bits under every reported table-charge convention. `[pcc:unverified]`

**Priority:** replicate only as an engineering baseline; do not use it as evidence for an exponent escape.

---

### 6. Cubic-torus seed rows and related orbit methods

**Evidence**

- Seed rows: `/home/adamburan/cryptanalysis/experiments/prime-field-auxiliary-ic/torus-cubic-local-20261206/REPORT.md`
- Residual batching: `/home/adamburan/cryptanalysis/experiments/prime-field-auxiliary-ic/torus-cubic-residuals-20261206/REPORT.md`
- Arities 2–9: `/home/adamburan/cryptanalysis/experiments/prime-field-auxiliary-ic/torus-arity-local-20261206/REPORT.md`
- Orbit folding: `/home/adamburan/cryptanalysis/experiments/prime-field-auxiliary-ic/torus-orbit-index-20261206/REPORT.md`
- Implicit quartic pairs: `/home/adamburan/cryptanalysis/experiments/prime-field-auxiliary-ic/torus-implicit-pairs-20261206/REPORT.md`
- Partial collisions: `/home/adamburan/cryptanalysis/experiments/prime-field-auxiliary-ic/torus-partial-collisions-20261206/REPORT.md`
- Ledger index: `/home/adamburan/cryptanalysis/docs/ACTIVE.md`, lines 115–120.

**Reported measurements** `[pcc:unverified]`

- Cubic seed rows improve cold toy IC:
  - **1.20–1.39×** against the identical unseeded base;
  - **1.30–1.44×** against an equally wide random base. `[pcc:unverified]`
- In the primary cell, seeded IC took 248 µs, versus 73 µs for rho and 27 µs for BSGS.
- Cubic residual batching beats ordinary signed addition but is neutral against the stronger paired-\(x\) routine: cold ratios **0.97, 0.99, 1.02, 0.98**.
- Orbit folding is faster than the plain route, but matched folded random IC is just as fast and orbit BSGS is faster.
- Quartic GCD lookup has exact coverage but is much slower than the pair index.
- No arity/depth from 2–9 clears the frozen comparison against random IC, rho, or BSGS.
- Partial collisions pass only in a narrow secondary cell; the primary cell does not cross the generic controls.

**Assessment**

The **seed-row mechanism** is the useful part: it supplies target-independent relations that reduce the number of collected rows. Orbit-specific residual arithmetic and table folding mostly reproduce generic optimizations.

**Priority:** qualify seed rows independently at larger toy sizes; do not generalize the result to all torus/orbit methods.

---

### 7. Xedni relation harvesting: good new plumbing, unproved yield

**Evidence**

- New relation interface: `/home/adamburan/cryptanalysis/research/xedni_lift_relations_20261209/README.md`
- Implementation: `/home/adamburan/cryptanalysis/suite/src/cryptanalysis/xedni_solver.rs`
  - `XedniRelationConfig`
  - `collect_xedni_weierstrass_relations`
  - `find_relations_modular_kernel_lll`
  - `run_xedni_rank_control`.
- Earlier fixed-base harvest: `/home/adamburan/cryptanalysis/research/relation_leads_20261202/README.md`, §3.
- Theorem-scope note: `/home/adamburan/cryptanalysis/research/relation_leads_20261202/l2_lift_harvest/THEOREM_X_PRIME.md`
- Rank controls: `/home/adamburan/cryptanalysis/research/xedni_rank_controlled_relations_20261210/README.md`
- Obstruction: `/home/adamburan/cryptanalysis/problems/lifts-only-decode-existing-short-relations.md`

**What is established in the sources** `[pcc:unverified]`

- The new CLI accepts direct Weierstrass-embedded plane-cubic lifts, certifies rational relations, reduces them to source-group rows, detects duplicates, and can check target recovery from coordinates.
- The earlier 12,000-draw/two-point-lift harvest found only line relations:
  - two distinct factor-base relations at \(b\le14\);
  - none at \(b\ge16\);
  - zero non-collinear relations.
- The source’s Theorem X′ interpretation is that bounded lifts **decode short relations already present mod \(p\)**, rather than manufacturing a new relation supply.
- New rank-controlled examples do not support “higher rank is easier”: small-box point counts were 6, 8, and 11 for ranks 1–3, while certified relation counts were 4, 0, and 0. The report correctly notes that these examples are confounded and not a causal rank experiment.

**Assessment**

This is now an **experiment-ready implementation**, not a measured lead. High rank alone does not force the selected lifted points to be dependent.

**Priority:** forced-rank-\(\ge3\), fixed-factor-base harvest with line/conic/cubic alias classification and a direct mod-\(p\) enumeration control.

---

### 8. Moment-based factor-base selection: exploratory and confounded

**Evidence**

- Claim summary: `/home/adamburan/cryptanalysis/research/math_leads_20261206/experiments/RESULTS-BATCH5.md`, row W4.
- Raw log: `/home/adamburan/cryptanalysis/research/math_leads_20261206/experiments/results-b5/W4.log`
- Original proposal: `/home/adamburan/cryptanalysis/research/math_leads_20261206/LEADS.md`, around lines 1183–1194.

**Observed** `[pcc:unverified]`

- Five shifted interval bases report Spearman correlation **0.9** between \(E[r^2]\) and coverage.
- Their actual base sizes vary: **741, 751, 781, 789, 795**.

**Assessment**

This does not validate an equal-size selection rule:

- \(B\) is not controlled.
- The panel has only five points.
- The construction is not the required negation-closed, equal-\(B\), sign-consistent comparison.
- Coverage is not the same quantity as the shape-blind total representation count.
- Membership and selection costs are not charged.

The summary’s statement that the method is “immediately usable” is therefore stronger than its evidence.

**Priority:** rerun only under an equal-\(B\), sign-closed, exact-count protocol.

---

## 2. Scoped closures and negative results

### Factor-base shape and Farey generation

Primary source: `/home/adamburan/cryptanalysis/ecdlp-ideas/prime-ic-52-20261118/ab-farey-20261123/report.md`, §§3–8.

- The counting identity
  \[
  \sum_R r(R)=\binom{N+m-1}{m}
  \]
  fixes total representations for every size-\(N\) base. The ordered form and equal-size mean are formalized in the report’s Lean companion.
- Exact enumeration on 20- and 24-bit curves found identical means for interval, Farey, and random bases. Coverage differences were at most about 0.3%, with signs flipping between rungs. `[pcc:unverified]`
- Farey generation is a real engineering asset: **4.2–5.5×** faster Python generation, streaming, and rank/unrank sharding. `[pcc:unverified]`
- Compact \(a/b\) membership is not a table replacement: the report prices rational reconstruction at about **135 EEA steps**, roughly \(1.6\times10^4\) an interval comparison. `[pcc:unverified]`
- The earlier target-height “law” was retracted: it aliases the known in-base spike. Off-base tested selectors are null. `[pcc:unverified]`
- The proposed bihomogeneous solving-degree follow-up was explicitly withdrawn as ill-posed over a prime field without a determined small-unknown system.

**Scope nuance:** the theorem fixes total/mean representations, not every possible distributional or algorithmic property. The exact enumeration and selector experiments close the tested yield/coverage routes, not every conceivable shape-dependent solver.

Raw artifacts include:

- `/home/adamburan/cryptanalysis/ecdlp-ideas/prime-ic-52-20261118/ab-farey-20261123/raw/cells.json`
- `/home/adamburan/cryptanalysis/ecdlp-ideas/prime-ic-52-20261118/ab-farey-20261123/raw/counts.json`
- `/home/adamburan/cryptanalysis/ecdlp-ideas/prime-ic-52-20261118/ab-farey-20261123/raw/bench.json`
- `/home/adamburan/cryptanalysis/ecdlp-ideas/prime-ic-52-20261118/ab-farey-20261123/raw/axioms.txt`

### Table-indexed MITM is memory-time dominated

Primary sources:

- `/home/adamburan/cryptanalysis/ecdlp-ideas/prime-ic-52-20261118/m4-backend-20261129/REPORT.md`
- `/home/adamburan/cryptanalysis/ecdlp-ideas/prime-ic-52-20261118/m4-backend-20261129/OBSTRUCTION.md`
- Code: `/home/adamburan/cryptanalysis/ecdlp-ideas/prime-ic-52-20261118/m4-backend-20261129/src/`

Measured law: `[pcc:unverified]`
\[
\frac{\text{candidates}}{\text{relation}}\approx \frac{c\,p}{b^a}.
\]

- The 3+1 split is **21.8×** faster than 2+2 at \(b=64\), a genuine stage improvement. `[pcc:unverified]`
- Higher arity lowers time only by increasing memory faster.
- Table thinning conserves time×memory to within about 6% over an eightfold memory change. `[pcc:unverified]`
- Under the stated probe/table and quadratic-LA model, every finite-arity member is dominated by BSGS at equal memory.
- At fixed memory \(p^{1/4}\), the best measured arity has time exponent **0.857**, versus BSGS’s \(0.75\). `[pcc:unverified]`
- Mixed arities are necessary for a full solve: same-arity rows leave a gauge in the log system. The mixed-arity 32-bit recovery is a useful correctness control, not a sub-rho result. `[pcc:unverified]`

**Boundary:** this is not a proof that prime-field ECDLP is impossible. An escape requires a sublinear-memory decomposition test that does not spend a group operation per candidate.

### Factor-base-step rho follows birthday cost

Source: `/home/adamburan/cryptanalysis/research/relation_leads_20261202/README.md`, §4.

- All 576 solves were answer-checked in the reported replay. `[pcc:unverified]`
- Unknown-log factor-base steps turn collisions into relations, but the process pays for additional unknown logarithms.
- No tested arm beats plain rho after known-step construction is charged. `[pcc:unverified]`
- The fitted behavior is consistent with the generic birthday bound. `[pcc:unverified]`

Raw data:

- `/home/adamburan/cryptanalysis/research/relation_leads_20261202/l3_fb_walk/results.json`
- `/home/adamburan/cryptanalysis/research/relation_leads_20261202/l3_fb_walk/summary_charged.json`

### PKM odd isogenies and elimination do not change the exponent

Source: `/home/adamburan/cryptanalysis/research/pkm_aux_curve_odd_isogeny_20261123/README.md`, §§A–C.

- Odd-degree towers give constant-factor F4 gains at equal \(\log|V|\), not a changed growth rate. `[pcc:unverified]`
- F4/msolve stop at tiny \(|V|\), with nothing completed at \(m\ge5\) under the stated budgets. `[pcc:unverified]`
- Univariate resultant/GCD elimination returns to enumeration order:
  - linear in \(|V|\) at \(m=2\);
  - quadratic at \(m=3\).
- The auxiliary curve supplies a shorter description of the base, not a cheaper root-extraction algorithm.

The separate \(m=5\) input study contains no accepted solver panel:

- `/home/adamburan/cryptanalysis/research/a3_pkm_m5_inputs_20261129/RESULTS.md`
- Both custody attempts were invalid; no solver ran. It must not be cited as an \(m=5\) solving-degree result. `[pcc:unverified]`

### Isogeny and CM transport do not create relation yield

Primary source: `/home/adamburan/cryptanalysis/research/cm_joint_s4_20261123/README.md`.

- Injective additive transport preserves indexed relation multisets and rank.
- Native source/endpoint support differences are within finite-instance variation. `[pcc:unverified]`
- Exact-yield-adjusted native solve-work ratios are **1.0199–1.0842**, worse than source. `[pcc:unverified]`
- Equal-yield mixed-base solve ratios **0.984–0.993** miss the frozen 0.90 component gate. `[pcc:unverified]`
- A P-192 mapped presentation signal was also achieved more strongly by an identity-wire control, so it is not attributable to the horizontal isogeny. `[pcc:unverified]`
- Orbit relations can carry target information, but matched known-scalar orbits have the same points and relation supply. `[pcc:unverified]`
- The remaining gap is a **compact, target-coordinate-dependent oracle**, not another transported base or principal-ideal relation.

The independent isogeny-network study reaches the same accounting conclusion:

- `/home/adamburan/cryptanalysis/research/p1_smoothness_leads_20261125/RESULTS.md`, Track 3.
- A five-arm network enlarges hit union but requires 6,380 membership queries versus 809 for the strongest single arm on the corrected target. `[pcc:unverified]`
- Native solver wall was 82.283 s versus 9.140 s, before charging all omitted setup and LA. `[pcc:unverified]`

### Generalized-Jacobian dithering does not enlarge projected success

Sources:

- `/home/adamburan/cryptanalysis/research/gj_section_smoothness_20261209/PREFLIGHT.md`
- `/home/adamburan/cryptanalysis/research/gj_section_smoothness_20261209/DENSITY.md`

The projection identity is general for finite abelian groups:

\[
\{R:\exists k\in K,\ X_R+k\in S\}=\pi(S).
\]

Thus exhaustive dithering only relabels the same projected relations; sampled dithering can be worse.

For the explicit canonical section on the stated special curve:

\[
P(\text{1-smooth})=\frac{\binom{|G|+d}{d}}{q^d}
\sim \frac{(1/2)^d}{d!},
\]

not \(1/d!\). Smoothness is representative-dependent, and the curve’s 2-torsion can impose an exact smoothness floor. These results should not be used to support a generalized-Jacobian relation-yield gain. `[pcc:unverified]`

### Coordinate-model changes are not a free solver win

`/home/adamburan/cryptanalysis/research/p1_smoothness_leads_20261125/RESULTS.md`, Tracks 1–2, reports:

- matched Cayley/comparison systems with identical F4 geometry once decomposition counts are equal; `[pcc:unverified]`
- smaller Edwards matrices but equal round counts and maximum degree on the tested composite-order fixture; `[pcc:unverified]`
- an explicit odd-prime-order obstruction to acquiring the required rational two-torsion over \(\mathbb F_p\) or \(\mathbb F_{p^2}\).

The recent pure-IC report also records P-256/Curve25519 Hessian-model obstructions and degree inflation on admissible toy models:

- `/home/adamburan/cryptanalysis/research/prime_ecdlp_cuberoot_ic_20261209/REPORT.md`, §5. `[pcc:unverified]`

### The Semaev encoding-floor note has narrow scope

Source: `/home/adamburan/cryptanalysis/problems/ecdlp-semaev-encoding-floor.md`, especially “Definitions” and “Preliminary probe.”

- Its \(d_{\rm reg}\ge N\) claim concerns the document’s **graded-vanishing/Macaulay definition**, not the maximum degree in an F4 Gröbner basis.
- Boolean-indicator encodings escape Claim A by construction; Claim B is heuristic.
- Preliminary solvable examples reached maximum basis degree **2**, below \(N\), in both direct and indicator encodings. `[pcc:unverified]`
- It therefore must not be cited as a universal F4 solving-degree lower bound or a proof that compact encodings cannot work.

### Production prime-field CDCL(T) remains unimplemented

Sources:

- `/home/adamburan/cryptanalysis/experiments/prime-field-m3-cdclt-20261031/README.md`
- `/home/adamburan/cryptanalysis/experiments/prime-field-m3-cdclt-20261031/HARDENING_REPORT.md`

The development oracle checks small-field semantics, but:

- no held-out scientific rows were run;
- the prime-field propagator, explanation checker, and proof logger are missing;
- the current one-hot continuation has **805,306,365 Boolean variables** and **1,207,959,543 exactly-one clauses** at \(s=27\), before theory auxiliaries;
- cvc5 finite-field models are diagnostic without a checked UNSAT certificate route.

This is an implementation and proof gap, not a measured relation-generation lead. `[pcc:unverified]`

---

## 3. Bottleneck synthesis

### A. Yield entropy

For fixed base size \(B\), arity \(m\), and group order \(r\), the total number of possible decompositions is fixed. Factor-base shape, isogeny transport, and kernel dithering do not change that total. A useful proposal must therefore improve at least one of: `[pcc:unverified]`

- cost per tested candidate;
- cost per independent relation;
- effective unknown dimension;
- target-descent cost;
- reusable setup cost.

### B. Decomposition-oracle cost

The two measured oracle families hit different walls:

- **Table/MITM:** time can fall with arity, but memory grows faster; equal-memory BSGS dominates.
- **F4/PKM:** presentations reduce selected degrees and widths, but elimination returns to enumeration order and the reachable frontier remains tiny. `[pcc:unverified]`

A genuine escape needs a new primitive, not another naming of the same table or first-level system.

### C. Shared tower levels

RR, RRSub, sym, and raw share tower structure. The missing measurement is which level produces the widest matrix at the frontier. Until that is known, additional first-level encodings risk optimizing the wrong stage.

### D. Relation rank and linear algebra

Useful qualifications include:

- same-arity gauge freedom in the MITM log system;
- novel rank per query rather than raw relation count;
- gain-graph compression versus final core LA;
- all setup, failed queries, duplicate rows, and target descent charged.

The 2-LP engine’s tiny final LA does not imply low total cost; relation collection dominates. `[pcc:unverified]`

### E. Evidence qualification

The strongest recent reports remain toy/producer-side. A stage ratio is not an end-to-end improvement, and an end-to-end IC improvement is not a rho improvement. The recent Lean receipts mostly certify arithmetic identities or model thresholds, not the missing decomposition oracle or empirical scaling claims. For example: `[pcc:unverified]`

- `/home/adamburan/cryptanalysis/research/prime_field_ic_threshold_lean_20261209/lean4_verification.json` explicitly leaves the relation-count, rank, substitution, and oracle-cost machinery as consumer obligations. `[pcc:unverified]`

---

## 4. Next discriminating experiments, in order

These are preserved proposals only; none was run for this baseline artifact.

### 1. Instrument the PKM frontier per level

**Code point:** `/home/adamburan/cryptanalysis/suite/examples/pkm_tower_pilot.rs`

Add per-level `max_cols` reporting and replay raw/sym/rrsub at \(m=2,\ t=6..8\), using the identical registry, seed, targets, and resource limits.

**Controls**

- Raw must reproduce its phase-1 global `max_cols` exactly.
- Preserve planted and random rows separately.
- Retain timeouts and OOMs; do not treat them as mathematical nonexistence.

**Decision**

- If a shared Graeffe level is widest in every arm, stop proposing first-level-only replacements and optimize the tower engine.
- If raw’s first level dominates but sym/rrsub’s does not, investigate the remaining bottleneck rather than claiming a presentation win.

This is the smallest experiment that directly resolves the obstruction recorded in `/home/adamburan/cryptanalysis/problems/rr-presentation-narrows-but-does-not-reach.md`.

### 2. Independently replay Track 26 before tuning it

**Target:** `/home/adamburan/cryptanalysis/research/prime_ecdlp_cuberoot_ic_20261209/src/phase6_42bit_montgomery_2lp_ic.c`

Freeze a fresh public-target panel and compare:

- existing 0-LP/1-LP/2-LP implementations;
- target-embedded 2-LP;
- strong same-target rho on the identical points and resource envelope.

Charge:

- locus and base construction;
- all \(S_3\) evaluations and failed probes;
- large-prime graph construction and compression;
- matrix construction and LA;
- target descent and scalar replay;
- memory and worker counts.

Report both online single-target time and supplementary cold time. Preserve every failure and timeout.

**Decision**

- If correctness and the approximately \(0.75\) slope survive, tune \(B,L_1,L\) under a new paired protocol.
- If not, record the regression and do not tune the unreplicated schedule.
- Even if confirmed, describe it as a 2-LP IC improvement with a measured slope near \(3/4\), not cube-root ECDLP. `[pcc:unverified]`

### 3. Run one qualified engineering panel for pair roots, balanced PKM/cone, and torus seeds

Keep these as **separate candidates against one named frozen IC baseline**, not as a combined algorithm.

For each:

- use fresh public targets selected after candidate freeze;
- include A/A and positive controls;
- pair on identical bases and targets;
- charge setup, compilation, seed construction, all fallbacks, and replay;
- include same-target rho;
- repeat at increasing toy sizes.

Specific acceptance questions:

- Does pair-root reuse retain its large gain on useful-relation cells rather than zero-yield \(m=3\) cells?
- Does `BAL_RootSlopeQuad` retain its degree drop beyond the current selected cells?
- Does cone replay reduce total charged work after SAT fallback, or only UNSAT wall time?
- Do cubic seed rows continue reducing independent rows required as base size grows?

### 4. Execute the forced-rank-\(\ge3\) Xedni harvest

Use the new `ca-icx xedni-relations` path in:

- `/home/adamburan/cryptanalysis/suite/src/cryptanalysis/xedni_solver.rs`

Protocol essentials:

- fixed source factor base;
- forced global rank at least three;
- frozen natural-lift sampler;
- exact source-row verification;
- line, conic, and higher-cubic alias classification;
- comparison against direct mod-\(p\) line/conic enumeration;
- held-out primes and bases.

**Decision**

Promote only if the lifts produce independent, non-alias source relations at a fully charged cost below direct enumeration. Bounded zero yield remains a negative result, not impossibility.

### 5. Replace W4 with a controlled moment-selection study

Use:

- identical \(B\) in every arm;
- negation-closed bases;
- several independent base seeds;
- exact representation counts where feasible;
- held-out targets;
- equal membership and selection pricing.

Separate:

- total representations;
- coverage \(P(r\ge1)\);
- second and sixth moments;
- independent rank yielded;
- end-to-end collection cost.

The current Spearman \(0.9\) should be treated only as a hypothesis generator. `[pcc:unverified]`

### 6. Keep CM and CDCL(T) behind construction gates

For CM, require first:

- a compact coordinate evaluator on an independently supplied target;
- a target-dependent relation with nonzero target-scalar coefficient;
- a matched known-scalar-orbit control;
- full setup/query/rho accounting.

For CDCL(T), require first:

- a compact selector replacing the \(805\)-million-variable scheme;
- checked theory explanations;
- independent UNSAT proof replay;
- exact small-field model parity.

Until those exist, further transported-base panels or solver-exponent claims are not discriminating experiments.

### 7. Do not rerun higher-arity MITM tables without a new primitive

A new table variant is justified only if it demonstrates, on measured rows:

1. candidates/relation below \(cp/b^a\) at multiple \(b,p\);
2. sublinear table/probe memory;
3. time×memory below the equal-memory BSGS control;
4. a decomposition predicate cheaper than one group operation per candidate.

Otherwise, research effort is better spent on the PKM, 2-LP, pair-root, and Xedni questions above.

---

## 5. Paper and historical baseline context

The manuscript index is `/home/adamburan/cryptanalysis/papers/README.md`; all listed papers are research drafts, not submitted publications.

The principal historical prime-field summary is:

- `/home/adamburan/cryptanalysis/papers/ecdlp-constant/sec-indexcalc.tex`, §5.2.

It records a 23.4-bit prime-subgroup MITM \(m=3\) pipeline with:

- \(S=56.8\);
- \(14.5\times\) matched rho;
- fitted full-pipeline exponent \(0.60\);
- no cell below matched rho. `[pcc:unverified]`

The same paper’s multiplicative-group and higher-genus sections are useful positive controls showing that the accounting framework can register a crossover when one exists; they are not evidence for elliptic prime-field PDP.

---

## Search coverage and limitations

The completed search covered the main checkout and all six related checkouts:

- `/home/adamburan/cryptanalysis`
- `/home/adamburan/cryptanalysis-gj`
- `/home/adamburan/cryptanalysis-make-install`
- `/home/adamburan/cryptanalysis-picard-code`
- `/home/adamburan/cryptanalysis-picard-fold`
- `/home/adamburan/cryptanalysis-picard-study`
- `/home/adamburan/cryptanalysis-records`

No unique prime-field PDP lead was found outside the main checkout. `[pcc:unverified]` The Picard worktrees are genus-focused; `cryptanalysis-make-install` is an older snapshot; `cryptanalysis-gj` adds no relevant research source beyond a cache artifact.

Some older reports cite raw artifacts under `/Volumes/SSD990/...` that are unavailable in the search environment, notably parts of the m4 backend’s scale runs and external Lean companion trees. Those are distinguished from committed raw evidence, and report prose is not treated as independent verification.

This baseline preservation made no changes to the historical evidence and ran no new search, experiment, benchmark, or PCC claim.
