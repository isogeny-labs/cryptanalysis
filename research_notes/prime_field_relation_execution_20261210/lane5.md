# Lane 5: Frobenius–Stickelberger sparse-circuit decoding

## Can the decoder recover a minimum-weight circuit below exhaustive search cost?

### Takeaway

Yes, on the frozen unique-minimum toy fixtures and under the declared exact field-work model: PQND beat full exhaustive prescribed-element search at every largest-`B` cell. The improvement is a finite, schedule-dependent, enumeration-level gain—not a `poly(B)` decoder, wall-time speedup, or asymptotic separation. All outcomes are producer-run `[pcc:unverified]`. [Results and full table](../../research/prime_field_relation_execution_20261210/lanes/lane5/REPORT.md#results)

### Cited Findings

- The **pinned quotient nullspace decoder (PQND)** excludes all lower weights, contracts the prescribed vector in the column/jet matroid, visits `(k+1)`-column information sets in a seeded affine permutation, lifts one-dimensional quotient nullspaces, and resolves higher-nullity sets exactly. The solver API contains only `p`, `k`, public base vectors, and the public target—no points, group law, scalar, or planted support. [Protocol](../../research/prime_field_relation_execution_20261210/lanes/lane5/PROTOCOL.md); [Rust decoder](../../suite/src/cryptanalysis/frobenius_stickelberger_decoder.rs)
- The exact accepted fixture is `y^2=x^3+7` over `F_1000003`, with prime group order `N=999007`. The panel has 144 cases and 576 target comparisons: `k=2,3,4`, three `B` values per `k`, eight replicates, four targets, and jet/random arms. [Frozen public fixtures](../../research/prime_field_relation_execution_20261210/lanes/lane5/fixtures_public.json); [results](../../research/prime_field_relation_execution_20261210/lanes/lane5/results.json)
- Largest-`B` pooled PQND/exhaustive `A=additions+multiplications+inversions` ratios are: `k=2,B=24`: jet **0.263564**, random **0.260617**; `k=3,B=24`: jet **0.239820**, random **0.250890**; `k=4,B=18`: jet **0.283586**, random **0.285691**. Extended ratios adding subset-unrank and schedule-GCD work are respectively **0.267273/0.264241**, **0.241061/0.252123**, and **0.284318/0.286421**. [Full 18-row table](../../research/prime_field_relation_execution_20261210/lanes/lane5/REPORT.md#results)
- Across all 18 cells, pooled ratios range from 0.239820 to 0.412898; every four-target case ratio is below 1, with maximum 0.653790. At largest `B`, candidate-solve ratios are 0.335104/0.331458 (`k=2`), 0.314746/0.327668 (`k=3`), and 0.370035/0.372321 (`k=4`) for jet/random. [Results](../../research/prime_field_relation_execution_20261210/lanes/lane5/results.json); [candidate table](../../research/prime_field_relation_execution_20261210/lanes/lane5/REPORT.md#candidate-and-random-control-comparison)
- Three individual negative target rows remain: `k2B12-r01-jet/t02` ratio **1.298576**, `k3B18-r02-jet/t01` ratio **1.270831**, and `k3B18-r04-random/t00` ratio **1.168983**. Thus 573/576 targets are below 1 and three are not; no cell was censored and no higher-nullity resolution was needed in the panel. [Negative-row table](../../research/prime_field_relation_execution_20261210/lanes/lane5/REPORT.md#negative-and-inconclusive-rows); [raw outcomes](../../research/prime_field_relation_execution_20261210/lanes/lane5/results.json)
- The frozen random-control alert band holds: largest-`B` jet/random normalized median ratios are **0.906348**, **0.869716**, and **1.118342** for `k=2,3,4`, all within `[2/3,3/2]`; pooled ratios are 1.011308, 0.955879, and 0.992630. No jet-specific separation is detected. [Random-control comparison](../../research/prime_field_relation_execution_20261210/lanes/lane5/REPORT.md#candidate-and-random-control-comparison)
- A second full run was byte-identical to `results.json`, SHA-256 `e26735632ce5b041a5706b9b6d2ff4462859e9b9283b107eaeeed1669ce26077`. This is repeatability, not an independent replicate. [Replay log](../../research/prime_field_relation_execution_20261210/lanes/lane5/run-replay.log)

### Inferences

- The frozen P2 gate holds: prescribed-target contraction plus projective information-set nullspaces can recover the admitted minimum circuit below full exhaustive cost. The expected first-hit position remains on the order of `binom(B,k)/(k+1)`, so the result does not escape enumeration-level scaling. [Protocol predictions](../../research/prime_field_relation_execution_20261210/lanes/lane5/PROTOCOL.md#predictions-and-falsification); [measured ratios](../../research/prime_field_relation_execution_20261210/lanes/lane5/REPORT.md#results)
- Similar jet and random normalized costs indicate that the observed gain is generic to the linear-algebra construction rather than evidence of special jet geometry. [Random control](../../research/prime_field_relation_execution_20261210/lanes/lane5/REPORT.md#candidate-and-random-control-comparison)

### Gaps

- The fixtures are planted, unique-minimum, rank-four instances. They do not measure natural relation yield, multiple-minimum-circuit behavior, a complete IC pipeline, or Pollard-rho distance. [Protocol admission rule](../../research/prime_field_relation_execution_20261210/lanes/lane5/PROTOCOL.md#exact-fixtures-and-pairing)
- There is no wall-time, full PRNG/serialization-cost, memory-speed, asymptotic, or statistically isolated claim. Eight replicates support only the reported per-cell min/median/max. [Accounting limits](../../research/prime_field_relation_execution_20261210/lanes/lane5/REPORT.md#limits)

## Does it preserve the decomposition witness and independent relation rank?

### Takeaway

Yes on the complete frozen panel: all decoder outputs and private witnesses match, all jet group decompositions check, and every four-target relation set has rank four. “Independent” means linearly independent rows, not independent verification. All outcomes are producer-run `[pcc:unverified]`. [Witness section](../../research/prime_field_relation_execution_20261210/lanes/lane5/REPORT.md#witness-and-independent-relation-rank)

### Cited Findings

- All 576 PQND outputs equal both the exhaustive output and the evaluator-only planted support and normalized coefficients; all 576 original-coordinate equations hold under the evaluator. [Results](../../research/prime_field_relation_execution_20261210/lanes/lane5/results.json)
- All 288 recovered jet supports satisfy `R=sum P_i` using points withheld from the solver. The random arm has no group-witness assertion. [Witness checks](../../research/prime_field_relation_execution_20261210/lanes/lane5/REPORT.md#witness-and-independent-relation-rank)
- All 144 four-target relation sets have rank four, exactly matching the planted and exhaustive-recovered rank. Jet support rows are reduced modulo prime `N=999007`; random coefficient rows are reduced modulo `p=1000003`. No rank loss or gain occurred. [Results](../../research/prime_field_relation_execution_20261210/lanes/lane5/results.json)
- All 12 representative exact-outcome replays pass, and the second full run is byte-identical. [Replay log](../../research/prime_field_relation_execution_20261210/lanes/lane5/run-replay.log)
- Five fixture attempts were rejected for relation-rank deficit and replaced on the next attempt; there were no uniqueness-admission failures. Every random base was accepted on its first attempt. [Public rejection records](../../research/prime_field_relation_execution_20261210/lanes/lane5/fixtures_public.json)

### Inferences

- Unique-minimum admission makes support, coefficient, and rank equality a discriminating check rather than a choice among several valid minimum relations. The successful rank checks therefore rule out witness degradation on this panel, not on arbitrary multi-circuit instances. [Protocol uniqueness rationale](../../research/prime_field_relation_execution_20261210/lanes/lane5/PROTOCOL.md#exact-fixtures-and-pairing)

### Gaps

- The RREF rank evaluator is shared by both decoders and is not an independent verifier or PCC claim. [Validation limits](../../research/prime_field_relation_execution_20261210/lanes/lane5/REPORT.md#limits)
- Full decoder completeness is not formalized. Only the quotient-lift lemma has a checked Lean proof; schedule coverage and minimum-weight completeness remain Rust/empirical controls. [Lean proof map](../../research/prime_field_relation_execution_20261210/lanes/lane5/REPORT.md#lean-proof-map)

## Which associative/projective/decoder class is closed or left open by the result?

### Takeaway

Plain PQND with fresh RREF is closed as a route to claim a jet-specific asymptotic advantage on this evidence; target contraction alone does not supply one. The projective quotient mechanism remains open for finite improvements and advanced variants. The prior associative-bilinear GL obstruction is unchanged and does not apply to this non-associative quotient construction. `[pcc:unverified]` [Interpretation](../../research/prime_field_relation_execution_20261210/lanes/lane5/REPORT.md#decoder-class-interpretation)

### Cited Findings

- The earlier lab file formulates the prescribed-element sparse linear circuit problem and reports BM linear complexity 30/60 for the tested jet and shifted-divisor sequences. Those observations close short-recurrence approaches, not every decoder. `[pcc:unverified]` [crypto lab RESULTS, lines 139–181](https://github.com/aburan28/crypto/blob/main/research/prime_field_ic_lab_20261205/RESULTS.md); [local source hash and read record](../../research/prime_field_relation_execution_20261210/lanes/lane5/REPORT.md#sources-checked)
- The prior GL note rules out low-dimensional associative bilinear representations for its cited harness curve; PQND does not construct an associative algebra or challenge that theorem. [GL_OBSTRUCTION](https://github.com/aburan28/crypto/blob/main/research/prime_field_ic_lab_20261205/GL_OBSTRUCTION.md)
- Determinantal sieving addresses basis/span supports, with characteristic-2 and exterior-algebra qualifications; it does not directly supply this odd-characteristic prescribed-element minimum-circuit decoder. [Eiben–Koana–Wahlström](https://arxiv.org/abs/2304.02091)
- Prange ISD and its F_q descendants are prior art. Projective Stern additionally uses an augmented code and scalar-projective collisions; PQND instead contracts the prescribed vector in the column/jet matroid, so scalar normalization is not claimed as new. [Wu–Zhuang review](https://arxiv.org/abs/2209.06656); [Peters F_q ISD](https://eprint.iacr.org/2009/589); [Carrier–Hatey–Tillich, Sections 4–5](https://arxiv.org/abs/2312.02607)
- Earlier lead records predicted enumeration-level elliptic-code ISD but had no costed test. This experiment supplies a measured constant-factor refinement, not a contradiction of that prediction. [research-kb LEAD-ICP record](https://github.com/aburan28/crypto-autoresearcher/blob/main/knowledge/leads/ecdlp/ic-prime/LEAD-ICP-elliptic-code-list-decoding.yaml); [research-kb LEAD-EXO record](https://github.com/aburan28/crypto-autoresearcher/blob/main/knowledge/leads/ecdlp/exotic/LEAD-EXO-elliptic-code-list-decoding.yaml)
- Zhang–Liu propose minimum-weight codewords/list decoding for ECDLP, while Cheng establishes minimum-distance hardness context for AG codes. Neither source is a proof that this particular PQND schedule is impossible or efficient. [Zhang–Liu primary abstract](https://eprint.iacr.org/2018/795); [Cheng](https://arxiv.org/abs/cs/0507026)
- The Lean declaration `Lane5PQND.quotient_dependency_lifts` builds with `[propext, Classical.choice, Quot.sound]`; it proves the pivot-explicit target lift only. [Lean source](../../research/prime_field_relation_execution_20261210/lanes/lane5/lean/PQND.lean); [build receipt](../../research/prime_field_relation_execution_20261210/lanes/lane5/lean/RECEIPT.txt)

### Inferences

- Closed on this evidence: using plain target contraction and fresh-RREF PQND to assert a curve-specific asymptotic decoder advantage. The random arm shows the same normalized behavior and three targets regress. `[pcc:unverified]` [Results](../../research/prime_field_relation_execution_20261210/lanes/lane5/REPORT.md#decoder-class-interpretation)
- Left open: projective Stern collisions, F_q Stern variants, partial-pivot reuse/MAGE, nontrivial cocycles, and list decoding with a received word that reaches the required agreement regime. These are materially different from the tested p=0-style nullspace stage. [Projective Stern](https://arxiv.org/abs/2312.02607); [MAGE literature note](https://github.com/aburan28/crypto-autoresearcher/blob/main/knowledge/literature/KN-LIT-7565.md)
- The next discriminating experiment is a prescribed-target projective-Stern arm and a separate partial-pivot-reuse PQND arm on the same frozen fixtures, with all collision/list/RREF/PRNG costs charged, followed by fresh larger-`B` validation if either improves. `[pcc:unverified]` [Next action](../../research/prime_field_relation_execution_20261210/lanes/lane5/REPORT.md#next-action)

### Gaps

- Global novelty is not established beyond the searched sources. research-kb revision `d47bbc4827ae4884b5df841f6110b2f2` predates the December files, and a miss is not evidence of absence. Principal records read in full were `source:2d29141bb4e2f53da242afb768f5db85`, `source:598335d2ee90dcba1b60dbddb0fdde7d`, `source:7cbf92fe4a4732339b525368f269f5d0`, and `source:c34499af1a0dec9393a9e8c664d7702d`. [Source-read record](../../research/prime_field_relation_execution_20261210/lanes/lane5/REPORT.md#sources-checked)
- The exact full clippy gate fails on 33 pre-existing errors outside lane 5; the scoped gate passes and the full log contains no lane-5 file reference. [Full log](../../research/prime_field_relation_execution_20261210/lanes/lane5/clippy-full.log); [scoped log](../../research/prime_field_relation_execution_20261210/lanes/lane5/clippy-scoped.log)
- `coord_start_work(attach_to="T-173")` returned an internal error instead of a lease; the corrected execution-root conflict check returned `allow`. The lead-atlas CLI was non-UTF-8, so research-kb and primary files were used. [Administrative limits](../../research/prime_field_relation_execution_20261210/lanes/lane5/REPORT.md#limits)
