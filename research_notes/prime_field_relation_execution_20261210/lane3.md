# Lane 3: translation-stable Boolean `Report_T` / support-selector primitive

## Can the structured addition kernel or Boolean zero set support output-sensitive reporting on the actual signed-pair rectangle?

### Takeaway

No general `Otilde(n+h)` reporter was established. The lane built an exact explicit reporter for the frozen signed-pair rectangle, but it charges all 576 cells and therefore does not meet the required cost model; the structured rectangle remains open. `[pcc:unverified]`

### Cited Findings

- The required operation is coordinate-only, reports all indexed signed pairs, accepts a common translated list, forbids Dickson-root enumeration and hidden quadratic work, and was explicitly left unresolved by the December 4 study — [crypto incidence report, pinned `219d02ff`](https://github.com/isogeny-labs/crypto/blob/219d02ffee922fdd334e3108c55b52f02fbe9e0e/research/m61_dickson_m8_incidence_20261204/REPORT.md).
- The raw scalar addition matrix has a separable/fast-matrix-vector form, but that identity does not apply the Boolean Dickson filter; the same source's global Boolean support-rank bound does not settle the specialized rectangle — [crypto incidence report, §Scoped structural failures](https://github.com/isogeny-labs/crypto/blob/219d02ffee922fdd334e3108c55b52f02fbe9e0e/research/m61_dickson_m8_incidence_20261204/REPORT.md).
- The new Rust `report_explicit` returned 50 indexed hits and 50 distinct full points from 576 charged cells on the frozen `24 x 24` lists; `near_linear_otilde_n_plus_h=false` — [lane evidence](../research/prime_field_relation_execution_20261210/lanes/lane3/evidence.json), [Rust source](../research/prime_field_relation_execution_20261210/lanes/lane3/src/main.rs).
- A prior exact two-selector SAT implementation is not repeated here: its complete-work slopes were 2.42--2.47 and both surviving arms timed out on the untouched `24 x 24`/50-hit holdout. Its authors explicitly scope this to the tested representation, not a SAT lower bound — [primary SAT report, pinned `dc1cea22`](https://github.com/isogeny-labs/crypto/blob/dc1cea2293f93f34cfd23e61e6c63ed88dba574a/research/prime_report_t_selector_sat_20261210/REPORT.md).
- Semaev makes the ECDLP consequence conditional on bounded-solution finding rather than supplying this Boolean reporter — [Semaev 2004/031](https://eprint.iacr.org/2004/031.pdf). PKM similarly leaves meaningful complexity bounds and dedicated algorithms open for composed-map systems — [Petit--Kosters--Messeng 2016](https://people.maths.ox.ac.uk/petit/files/16PKC_primeECDLP.pdf).
- Research-kb's finite-field incidence note distinguishes counting/existence bounds from output-sensitive reporting; a bounded prior candidate still tested `C(B,2)` pairs. These are leads, not proof that another algorithm cannot exist — [`source:39b7781121542114934ec23bf61424b9`, `KN-TECH-010`](https://github.com/aburan28/crypto-autoresearcher/blob/504a02a599dc8deca84b6fdc96f597bbf3c844af/knowledge/techniques/KN-TECH-010.md); [`source:e24a04971e52c443377e85cbc399843a`, `EXP-INC-001`](https://github.com/aburan28/crypto-autoresearcher/blob/504a02a599dc8deca84b6fdc96f597bbf3c844af/experiments/EXP-INC-001/analysis.md).

### Inferences

- Fast evaluation of the scalar addition kernel is insufficient: the required object is the zero support after Dickson composition, with indices and signs. The explicit implementation supplies a truth oracle and replay control, not the missing asymptotic primitive — [lane report §§1--3](../research/prime_field_relation_execution_20261210/lanes/lane3/REPORT.md).
- A blanket quadratic claim in an unrestricted algebraic decision-tree model would be unjustified: richer queries give subquadratic 3SUM decision trees, and real polynomial partitioning uses structure unavailable verbatim over finite fields — [Gold--Sharir](https://arxiv.org/html/1512.05279v2); [Aronov--Ezra--Sharir](https://arxiv.org/html/2003.09533v3).

### Gaps

- No cross-cell resultant/product/FFT or other coordinate-specific `Otilde(n+h)` algorithm was found or implemented. The actual restricted `E2 x E2` rectangle has no new lower bound. The next candidate must address both empty certification and witness recovery without a supply census — [lane report §8](../research/prime_field_relation_execution_20261210/lanes/lane3/REPORT.md).

## Can translated lists support target descent with exact eight-label witness replay?

### Takeaway

Yes functionally on the frozen toy fixture: the same explicit reporter accepted `Q-C2_i` and `-D2_j`, and full-point intersections produced one residual row and two held-target rows with exact eight-label replay. This does not satisfy the near-linear cost requirement. `[pcc:unverified]`

### Cited Findings

- Each target paid 16 translation additions, 16 negations, and 256 explicit reporter cells; the direct comparison charged 12,800 cells per target — [lane evidence, `cost`](../research/prime_field_relation_execution_20261210/lanes/lane3/evidence.json).
- The residual call produced 18 translated hits but exactly one full-point intersection/row, matching both direct truth and the frozen census restriction. Its canonical row is `3:-1,4:-1,5:-1,6:-1,7:+1,14:-1,15:+1,16:-1` — [lane evidence, residual target](../research/prime_field_relation_execution_20261210/lanes/lane3/evidence.json).
- The held coordinate target produced 17 translated hits and exactly two intersections/rows, matching direct truth. The first is `2:+1,3:-1,4:+1,5:-1,10:+1,11:+1,15:-1,16:-1` — [lane evidence, held target](../research/prime_field_relation_execution_20261210/lanes/lane3/evidence.json).
- For every output, the implementation reconstructs `S=Q-g.point`, checks `g.row=S`, checks `f.point+S=Q`, rejects overlapping supports, and replays eight signed base-coordinate terms to the target — [Rust `translated_target`](../research/prime_field_relation_execution_20261210/lanes/lane3/src/main.rs), [lane report §3](../research/prime_field_relation_execution_20261210/lanes/lane3/REPORT.md).
- Dropped-row, wrong-sign, wrong-index, overlap, and false-empty mutations are rejected. Two implementation defects found before finalization are preserved rather than hidden — [mutation receipt](../research/prime_field_relation_execution_20261210/lanes/lane3/evidence.json), [DEVIATIONS](../research/prime_field_relation_execution_20261210/lanes/lane3/DEVIATIONS.md).

### Inferences

- Translation stability is a real interface property of the explicit primitive, not merely an unshifted setup observation. The remaining obstruction is algorithmic cost, not label reconstruction — [lane report §3](../research/prime_field_relation_execution_20261210/lanes/lane3/REPORT.md).

### Gaps

- Only the two frozen coordinate targets were exercised. No general rank guarantee, target-miss asymptotic, Prime31/M61 pipeline, or ECDLP recovery claim follows — [lane report §§1, 3, 8](../research/prime_field_relation_execution_20261210/lanes/lane3/REPORT.md).

## What precise model limitation or lower bound applies if the implementation fails?

### Takeaway

The new algebraic pair-predicate batch model APB(w) has an exact `ceil(n^2/w)` deterministic adaptive lower bound on a zero-hit transcript for arbitrary duplicate-permitting lists when `2|T|+1<|G|`. It does not bound cross-cell algebraic methods, distinct-only lists, or the structured signed-pair rectangle. `[pcc:unverified]`

### Cited Findings

- The constructive theorem chooses `t in T`, `a* notin {0,t}`, nonzero `a` with `t+a-a* notin T`, and nonzero `b` with `a*+b,a+b notin T`. Excluded-set sizes are at most `2`, `K+1`, and `2K+1`; hence `2K+1<|G|` suffices — [lane report §4](../research/prime_field_relation_execution_20261210/lanes/lane3/REPORT.md), [Lean `exists_template_parameters`](../research/prime_field_relation_execution_20261210/lanes/lane3/Lane3APB.lean).
- Setting `A_i*=a*`, other `A_i=a`, `B_j*=t-a*`, and other `B_j=b` gives exactly the designated hit; replacing only `B_j*` by `b` gives zero hits. Any proper query transcript is therefore shared by two instances with different required outputs — [Lean `template_zero_and_single` and `exists_zero_one_indistinguishable`](../research/prime_field_relation_execution_20261210/lanes/lane3/Lane3APB.lean).
- The actual toy filter has 548 group points and `2*548+1=1097<8024`. All 32 `n=2` and 2304 `n=3` query-mask/omitted-cell certificates passed, with four model mutations rejected — [lane evidence, `model`](../research/prime_field_relation_execution_20261210/lanes/lane3/evidence.json).
- All three Lean declarations build under Lean 4.35.0 and report only `[propext, Classical.choice, Quot.sound]`; no holes or custom research axioms were found. No fresh `lean4checker` pass is asserted — [Lean build receipt](../research/prime_field_relation_execution_20261210/lanes/lane3/lean4_receipt.json).
- The algebraic-membership lead atlas explicitly calls its `C >= 2*sqrt(N)` inequality conditional rather than an unconditional structured-labelling lower bound — [`source:703208c6bf5a5d11e00b1310f71bf07f`, `LEAD-ICP-algebraic-membership-factor-base`](https://github.com/aburan28/crypto-autoresearcher/blob/504a02a599dc8deca84b6fdc96f597bbf3c844af/knowledge/leads/ecdlp/ic-prime/LEAD-ICP-algebraic-membership-factor-base.yaml).

### Inferences

- The lower bound is driven by single-cell information access and duplicate-enabled indistinguishability, not by a claimed Dickson circuit invariant. A cross-cell algebraic batch escapes the model and is the correct next research direction — [lane report §§4, 8](../research/prime_field_relation_execution_20261210/lanes/lane3/REPORT.md).

### Gaps

- The theorem does not cover distinct-only or `E2`-structured lists, randomized proof systems, arbitrary algebraic circuits, SAT/SMT, resultants, products, FFTs, or multi-cell predicates. No literature-absence or general impossibility claim is made — [lane report §4, “Scope that must not be inflated”](../research/prime_field_relation_execution_20261210/lanes/lane3/REPORT.md).

### Sources checked

- Research-kb status: catalog revision `d47bbc4827ae4884b5df841f6110b2f2`, 23,066 documents; queries included positive and negative forms for Dickson output-sensitive reporting, `Report_T` support selectors, translated signed pairs, lower bound/impossibility, Cartesian zero reporting, and 3SUM algebraic batches. No-result queries were not treated as evidence of absence — [query and source log](../research/prime_field_relation_execution_20261210/lanes/lane3/REPORT.md#7-sources-checked).
- Additional internal sources read: `source:0ff330d6d25e88073404444b4ef3c95a` (`crypto-autoresearcher:knowledge/findings/KN-FIND-b7e091.md`) for the distinct generic-group barrier, plus the primary local incidence, Prime31 problem, SAT, Semaev, and PKM files cited above — [lane report §7](../research/prime_field_relation_execution_20261210/lanes/lane3/REPORT.md).
