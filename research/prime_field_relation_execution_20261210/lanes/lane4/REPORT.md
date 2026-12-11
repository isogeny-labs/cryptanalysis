# Lane 4: coordinate-specific six-term multi-output locator with rank-valid residual batches

**Status:** exact sub-cubic locator **not found**; negative and inconclusive toy results, with positive correctness and rank controls. All new measurements are `[pcc:unverified]`. No PCC claim, wall-time claim, asymptotic security claim, paid cloud run, PR, or branch push was made.

**Work product:** `research/prime_field_relation_execution_20261210/lanes/lane4/`  
**Parent commit:** `0ec8a6ce0578426ecbdac91cdeababeeb54aaec1`  
**Implementation measured at:** `4652322e4d9eb9f0d545c9455a3b8f618843e036`  
**Editable figure:** [LOCATOR.svg](LOCATOR.svg)  
**Combined figure/report:** [REPORT.pdf](REPORT.pdf)

## 1. Question and acceptance criteria

The lane asked whether curve coordinates can reduce both table and exact-miss work below the generic cubic 3+3 six-term route, and whether a multi-output witness set determines the target scalar modulo the prime subgroup order.

A batch is accepted here only when both gates hold:

1. **Information gate:** at least three non-collinear residual descriptor rows `[alpha_j,h_j,-beta_j]`, or a same-residual/different-beta collision actually found in the unselected residual stream with locator witnesses in both batches. `[pcc:unverified]`
2. **Scalar gate:** the returned equations determine one `d` modulo the subgroup order, and `[d]G=Q` is verified from coordinates. Three descriptor rows alone do not waive this gate. `[pcc:unverified]`

The locator receives residual coordinates and factor-base points, never the target scalar or factor-base logarithms. Filtered zero-witness results are `unknown_filtered`, not exact misses. Planted/known-positive relations are controls only. `[pcc:unverified]`

## 2. Prior work checked

The generic baseline builds and scans `Theta(B^3)` signed triples. Its ideal charged model is `Theta(B^3 + p/B^2 + B^2)`, with exponent `3/5` at the optimum, not cube root. Batching, rotation and permutation improve constants but leave cubic full misses. [SIX_SUM_PROTOCOL.md](crypto:research/prime_cube_threshold_20261207/SIX_SUM_PROTOCOL.md); [SIX_PROBE_MODEL.md](crypto:research/prime_cube_threshold_20261207/SIX_PROBE_MODEL.md); [README.md](crypto:research/prime_cube_threshold_20261207/README.md) `[pcc:unverified]`

The affine-rank source proves that one nonzero residual leaves the target ambiguous even with mixed signs. With fixed coefficient sum, two distinct residuals also leave an explicit target-changing null vector; three non-collinear descriptors remove only that obstruction. A same-residual/different-beta collision is a separate exception. [AFFINE_RANK_BARRIER.md](crypto:research/prime_cube_threshold_20261207/AFFINE_RANK_BARRIER.md); [check_affine_rank.py](crypto:research/prime_cube_threshold_20261207/check_affine_rank.py) `[pcc:unverified]`

The target-intersection note explains why a compact pair description does not yield a cheap six-term common-root locator: the triple eliminant has cubic state under the random-support model, while the pair-product operator has `B^4` states. Low displacement rank of a resultant does not avoid materializing that state. [target_intersection.md](crypto:research/m61_root_relation_20261126/target_intersection.md)

The December 8 assessment names this exact lane and requires a below-cubic locator with independent residual/sign structure. It does not claim that such a locator exists. [REPORT.md](crypto:research/prime_field_lead_assessment_20261208/REPORT.md), sections 2.5, 3, 4.1 and 6.

Research-kb revision `d47bbc4827ae4884b5df841f6110b2f2` was queried with `prime cube threshold affine rank`, `six term coordinate locator`, `3+3 residual descriptor`, and negative form `no subcubic coordinate locator`. Its last refresh is 2026-11-20, so the December primary files above were read directly. Relevant opened sources were scoped toy negatives for x-orbit and compressed locators, not universal absence results:

- `source:a7a05940c27f916c496628104fedc345`, `crypto-autoresearcher:experiments/EXP-ECDLP-TT-SOURCE-ORBIT-QUOTIENT-001/analysis.md`.
- `source:6d32716d0d97d63acdf3a39fb0e67c50`, `crypto-autoresearcher:experiments/EXP-ECDLP-TT-PROJECTIVE-COMPRESSED-LOCATOR-001/analysis.md`.
- `source:067554b9cc83695c94c5d1145b179fe6`, `crypto-autoresearcher:experiments/EXP-ECDLP-TT-SAMPLED-REPLICATION-001/analysis.md`.

## 3. Frozen candidate and protocol

The frozen [PROTOCOL.md](PROTOCOL.md), [INPUTS.json](INPUTS.json), and [SEED_MANIFEST.json](SEED_MANIFEST.json) define three arms:

- **`generic_full`:** the complete signed-triple table and 3+3 scan, retaining every x-collision and returning every verified witness. `[pcc:unverified]`
- **`cascade_full`:** no triple table. Build only the signed pair table, stream outer triples, and use Semaev's quadratic `S3` in the last x-coordinate to find complementary pair-table matches. Resolve signs, infinity cases and index disjointness by direct curve arithmetic.
- **`cascade_smallx`:** the same coordinate cascade, but admit an outer pair or inner `S3` root only when its affine x-coordinate is at most the largest factor-base x-coordinate. This tests small-x intermediate enrichment; it cannot certify a miss.

The implementation is [prime_coordinate_locator_lane4.rs](../../../../suite/examples/prime_coordinate_locator_lane4.rs), using the suite's existing `Curve`, `FactorBase`, `s3_in_x3`, finite-field square roots, and a separate `BigUint` point type for scalar cross-checks. `[pcc:unverified]`

The panels are:

1. every one of 108 nonidentity residuals on public `E/F_101: y^2=x^3+98x+6`, order 109, signed B8, compared with direct six-index enumeration;
2. all-positive B35 on the same curve with three fixed residual representations for the rank control;
3. three independently seeded 12-bit prime-order curves, B=12,20,28, eight shared unselected residuals per cell;
4. an unselected 24-residual F_101/B12 special-collision panel.

Two pre-outcome/output amendments are preserved: [AMENDMENT-20261210.md](AMENDMENT-20261210.md) corrects seed prose and output aggregation, and [AMENDMENT-20261211.md](AMENDMENT-20261211.md) adds only the special collision's public representations and residual coordinates. The initial run and replay are retained as `raw_initial.jsonl` and `raw_initial_replay.jsonl`.

## 4. Correctness results

### 4.1 Exhaustive signed control

Every generic and full-cascade witness set matched direct enumeration on all 108 residuals. Every small-x witness was a subset member. `[pcc:unverified]`

| arm | verified witnesses | generic probes | S3 quadratics | degenerate queries | outer triples | group ops | truth mismatches |
|---|---:|---:|---:|---:|---:|---:|---:|
| generic_full | 1770 | 48,384 | 0 | 0 | 0 | 222,694 | 0 |
| cascade_full | 1770 | 0 | 376,424 | 10,648 | 24,192 | 1,420,202 | 0 |
| cascade_smallx | 1234 | 0 | 80,698 | 2,246 | 5,184 | 99,146 | 0 subset violations |

Small-x returned at least one witness on **all 108 residuals**, while retaining 1234/1770 = 69.72% of the full witness multiset. This is a positive finite coverage observation, not an exact-miss certificate or evidence of growing-family coverage. `[pcc:unverified]`

### 4.2 Semantic replay

The amended full run and its replay are byte-identical JSONL, SHA-256 `e4aca268d4874d24ae7258cbf1250ce8431da79c30f37577d5c7fb7774b43019`. This is deterministic repeatability, not an independent replicate or independent verification. `[pcc:unverified]`

## 5. Exact coordinate-cost obstruction

For each outer complement, the full cascade visits every one of the B possible next base points. It either solves one `S3` quadratic or takes the recorded degenerate direct path. Therefore the implementation's exact loop identity is `[pcc:unverified]`

```
S3_quadratics + degenerate_queries = B * generic_probes.
```

For signed mode, generic probes are `8*C(B,3)` per residual; for all-positive mode they are `C(B,3)`. The identity held in all 12 checked cells (exhaustive, rank, nine natural cells, and special-collision cell). The full cascade thus removes the cubic triple table only to charge B times as many root/degenerate queries on the same complete outer stream. `[pcc:unverified]`

| B, natural aggregate | generic probes | full-cascade S3 + degenerate | ratio to generic probes |
|---|---:|---:|---:|
| 12 | 5,280 | 63,360 | 12 |
| 20 | 27,360 | 547,200 | 20 |
| 28 | 78,624 | 2,201,472 | 28 |

| B | small-x S3 | small-x/generic witnesses | small-x accepted cells |
|---:|---:|---:|---:|
| 12 | 0 | 0/6 | 0/3 |
| 20 | 4,157 | 0/276 | 0/3 |
| 28 | 20,121 | 6/2995 = 0.2003% | 0/3 |

The tables use `S3 + degenerate` for the exact identity; [SUMMARY.md](SUMMARY.md) separately tabulates S3-only ratios 11.984659, 19.980921 and 27.972973. No exponent is fitted to three toy sizes. `[pcc:unverified]`

### Small-x has two distinct regimes

- Where it retains useful output on F_101, it is not below the generic probe count: the B35 rank control used 443,237 S3 quadratics versus 19,635 generic probes (22.57x), and the exhaustive B8 arm used 80,698 versus 48,384 (1.67x).
- On the natural 12-bit B28 panel, small-x S3 work fell to 20,121 versus 78,624 generic probes (0.256x), but only 6/2995 witnesses and 5/24 residual hits remained, with zero accepted cells. The cheap arm is hit-only and does not answer the exact-miss question.

This is the measured cost/coverage tradeoff, not a proof that every coordinate filter fails. `[pcc:unverified]`

## 6. Does the witness set determine the target scalar?

### 6.1 Three-batch affine-rank control

The all-positive F_101/B35 control returned 14,874, 14,883 and 14,885 witnesses in the three batches. Generic and full-cascade sets were identical. `[pcc:unverified]`

| arm | prefix | witness rows | descriptor rank | matrix rank | target unique | accepted |
|---|---:|---:|---:|---:|---|---|
| generic_full | 1 | 14,874 | 1 | 34 | false | false |
| generic_full | 2 | 29,757 | 2 | 35 | false | false |
| generic_full | 3 | 44,642 | 3 | 36 | true, d=17 | true |
| cascade_full | 1 | 14,874 | 1 | 34 | false | false |
| cascade_full | 2 | 29,757 | 2 | 35 | false | false |
| cascade_full | 3 | 44,642 | 3 | 36 | true, d=17 | true |
| cascade_smallx | 1 | 14,865 | 1 | 34 | false | false |
| cascade_smallx | 2 | 29,736 | 2 | 35 | false | false |
| cascade_smallx | 3 | 44,608 | 3 | 36 | true, d=17 | true |

The one- and two-batch sets remain target-ambiguous despite tens of thousands of witnesses. The three-batch set determines `d=17`, verified by both the u64 and BigUint arithmetic paths. Small-x also passes on this small-field control, but at the higher cost stated above. `[pcc:unverified]`

The existing frozen source control was also run verbatim and passed: its one/two/three batch ranks are 34/35/36, its constructed two-batch special case determines d, and its mixed-sign controls behave as the lemma predicts. See [affine_rank_source_control.log](affine_rank_source_control.log). That known-log source fixture is a rank control, not my locator.

### 6.2 Descriptor rank is not sufficient

On natural curve seed `0x4c04000000000003` at B28 (`p=2111`, `n=2153`), small-x returned five witness rows with descriptor rank 3 but matrix rank 5. The target was not unique and the cell was rejected. The full arms returned 1,384 rows, matrix rank 29, and verified `d=857`. This is a direct finite example of why the scalar gate cannot be replaced by counting non-collinear descriptors. `[pcc:unverified]`

At B12, generic and full cascade each found only two witness rows per curve and no cell determined the target. At B20 and B28, all three generic and all three full-cascade cells passed both gates. `[pcc:unverified]`

### 6.3 A natural special collision was found and verified

The unselected F_101/B12 stream produced duplicate residual coordinates `R=(21,66)` at batches 0 and 15 with different beta and witnesses in both batches:

```
batch 0:  (alpha_i,beta_i) = (100,53)
batch 15: (alpha_j,beta_j) = (73,61)
d = (73-100)/(53-61) = 27/8 = 17 (mod 109).
```

Both representations have residual log 20, and `[17]G=Q` passed the u64 and BigUint checks. Generic, full-cascade and small-x all accepted this panel; their matrix ranks were 13 and their witness counts were 195, 195 and 127 respectively. The collision was found by the algorithm, not planted or rerolled. This is a positive toy confirmation of the special exception, not a free way to manufacture collisions at cryptographic size. `[pcc:unverified]`

## 7. Exact rank obstruction otherwise

This is the existing affine-rank lemma used by the experiment, not a new theorem. Let base logs be `x_i`, target log `d`, and each witness satisfy

```
sum_i c_i x_i = alpha_j + beta_j d,   sum_i c_i = h.
```

For one nonzero residual of log `r=alpha+beta*d`, `[beta*x_1,...,beta*x_B,r]` is a null vector with nonzero d-coordinate. More witnesses from that residual cannot remove it.

For two distinct residuals with fixed h, set

```
lambda = beta_2-beta_1,
u      = alpha_2-alpha_1,
t      = (beta_1*alpha_2-beta_2*alpha_1)/h.
```

Then `[lambda*x_1+t,...,lambda*x_B+t,lambda*d+u]` is null for every returned row, and its d-coordinate is the difference of the two distinct residual logs, hence nonzero. Three non-collinear `[alpha_j,h,-beta_j]` rows remove this particular `3-rank` nullspace allowance, but useful row rank and target uniqueness still require the actual matrix check. A same-residual/different-beta collision instead subtracts two known representations and determines d directly. [AFFINE_RANK_BARRIER.md](crypto:research/prime_cube_threshold_20261207/AFFINE_RANK_BARRIER.md)

## 8. Proof map / no-new-theorem statement

No new mathematical theorem is claimed, so no new Lean formalization is required for this lane. The proof obligations and their evidence are:

- **One/two fixed-sum residual batches leave d ambiguous:** existing written lemma plus finite replay. Evidence: `AFFINE_RANK_BARRIER.md`, rank rows in `raw.jsonl`, and the source-control log.
- **Three non-collinear descriptors remove only that fixed-sum obstruction:** existing lemma, not promoted to a rank guarantee. Evidence: descriptor/matrix ranks in `raw.jsonl` and the B28 small-x counterexample to sufficiency.
- **Special collision formula:** elementary modular algebra plus two arithmetic implementations. Evidence: batches 0/15 in `raw.jsonl`, the unit test, and BigUint replay.
- **Full cascade returns the same witnesses as generic 3+3 on the frozen controls:** finite computational evidence, not a general proof. Evidence: direct B8 truth and set equality in every panel.
- **Full-cascade loop-cost identity:** direct source-loop accounting, not an asymptotic lower bound. Evidence: 12 identities checked by `analyze_results.py`.
- **Small-x coverage:** finite and panel-specific; zero is unknown. Evidence: the `unknown_filtered` rule and per-cell rows.
- **Sub-cubic exact locator:** not exhibited. Evidence: full cascade's B-factor cost and small-x coverage loss.

## 9. Validation, failures and reproduction

- `cargo check --manifest-path suite/Cargo.toml --example prime_coordinate_locator_lane4`: passed.
- `cargo test --release --manifest-path suite/Cargo.toml --example prime_coordinate_locator_lane4`: 4/4 passed; see `test_pass_evidence_output.log`.
- The initial test had one fixture failure (`x=5` is not liftable), preserved in `test_failure_s3_roots.log`; it was repaired before the experiment and is not an algorithmic negative.
- Unscoped clippy with `-D warnings` reached 33 pre-existing library errors, preserved in `clippy.log` and `clippy_example.log`. The final scoped run denied all warnings except the 15 named pre-existing library lint categories and passed; see `clippy_scoped.log`. No unrelated library file was changed.
- The full experiment exited 0 with `controls_valid=true`; the amended run and replay are byte-identical.
- No wall time was collected, so no benchmark record, hardware isolation tier, or performance manifest is applicable.

Reproduce from the repository root:

```sh
cargo test --release --manifest-path suite/Cargo.toml \
  --example prime_coordinate_locator_lane4
cargo run --release --manifest-path suite/Cargo.toml \
  --example prime_coordinate_locator_lane4 -- \
  --out research/prime_field_relation_execution_20261210/lanes/lane4/raw.jsonl
python3 research/prime_field_relation_execution_20261210/lanes/lane4/analyze_results.py
python3 research/prime_field_relation_execution_20261210/lanes/lane4/make_report_pdf.py

# Scoped clippy: only the 15 observed pre-existing library lint classes are allowed.
cargo clippy --release --manifest-path suite/Cargo.toml \
  --example prime_coordinate_locator_lane4 -- -D warnings \
  -A clippy::precedence -A clippy::large-enum-variant \
  -A clippy::manual-memcpy -A clippy::manual-is-multiple-of \
  -A clippy::manual-div-ceil -A clippy::wrong-self-convention \
  -A clippy::unnecessary-sort-by -A clippy::manual-checked-ops \
  -A clippy::collapsible-match -A clippy::unnecessary-map-or \
  -A clippy::unnecessary-cast -A clippy::doc-lazy-continuation \
  -A clippy::let-and-return -A clippy::collapsible-if -A clippy::needless-bool

# Repeatability check (not an independent replicate).
cargo run --release --manifest-path suite/Cargo.toml \
  --example prime_coordinate_locator_lane4 -- \
  --out research/prime_field_relation_execution_20261210/lanes/lane4/raw_replay.jsonl
cmp research/prime_field_relation_execution_20261210/lanes/lane4/raw.jsonl \
    research/prime_field_relation_execution_20261210/lanes/lane4/raw_replay.jsonl
```

The frozen checkpoint ref is `refs/heads/checkpoints/cryptanalysis/research__prime-field-relation-lane-4-20261210`; the pre-experiment snapshot is `20261211T062801Z-4652322e4d9e`. No branch PR was opened.

## 10. Limits and next discriminating action

These are small public/toy panels. They do not prove nonexistence of a coordinate-specific sub-cubic algorithm, do not measure cryptographic-size coverage, and do not compare against rho. The generic-group lower bound does not close coordinate-specific methods. [GENERIC_BOUND_AUDIT.md](crypto:research/prime_cube_threshold_20261207/GENERIC_BOUND_AUDIT.md) `[pcc:unverified]`

Do not repeat the unchanged small-x filter. The next useful attempt is a **circuit-aware target-intersection operator** that accepts the compact pair description `(D2,G,w)` and returns signed triple witnesses without materializing either the cubic triple eliminant or the quartic pair grid. Its admission gate should require:

1. largest materialized object below `Theta(B^3)`;
2. exact-miss work below `B*C(B,3)` with no discarded candidate class;
3. complete witness-set equality on fresh exhaustive controls;
4. the same three-descriptor/scalar or natural special-collision gates used here;
5. all setup, output, rank and verification costs charged.

A successful component would then need fresh growing-size natural residuals and a complete cold one-target comparison. A failure that materializes `Theta(B^3)` coefficients or a `Theta(B^4)` grid closes only that implementation, not the entire research direction.

No canonical cost graph, leaderboard, boundary row or progress series was changed: there is no promoted graphable improvement. The new figure is explanatory and source-linked to this lane's raw rows. `[pcc:unverified]`

## 11. Primary source pins

- `crypto` checkout reviewed at `c16e5f726bea23483bc73b9f86348270a22aded4`.
- `README.md` SHA-256 `36d056149f56a5f810ca09fd27aeb3c92df90320bc4fc21e05aa08c9abc42cb7`.
- `AFFINE_RANK_BARRIER.md` SHA-256 `610b6fe4838bc3e4da5d604201e806f1d40c27ab9d52bcf8cbcce5b3c1c73cc8`.
- `check_affine_rank.py` SHA-256 `3f40d69ee6c68a2bdb7565f63a8b89219ff7fcfc5ad4bfc3d254704d4879acba`.
- `SIX_SUM_PROTOCOL.md` SHA-256 `564333a375f9fa8f905191d644ce457080803e437c84358bc7c728b0ba9dc2e7`.
- `SIX_PROBE_MODEL.md` SHA-256 `9be6225393ec9a610dac017d522e79e4f27189d0dff4f4f13858be72ef1b7102`.
- `sixsum.rs` SHA-256 `86f0c652ec759f2008960b309f54fae8f5a73035216d7a78940390f65a60aac2`.
- `sixdlp.rs` SHA-256 `4a4f69606146c09b0ca2eb47d2e261ceac3cd493cf2b5f0b1845054d924716b8`.
- `target_intersection.md` SHA-256 `e58bf899ee6060546a5a4c3732df68addb750dc9dc3320cfe70878c0e21a947d`.
- December 8 assessment reviewed at `150199ad6943451ad55e6419700749b461bd18ce`, report SHA-256 `64dee9ccca4e659e4dfe3e7b42e8b4a17a59741d64304554d899c45e1f127da4`.
