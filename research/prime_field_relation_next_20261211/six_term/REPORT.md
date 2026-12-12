# Lane 4 successor: circuit-aware blocked `(D2,G,w)` target intersection

**Status:** the exact blocked circuit is implemented and passes fresh witness-set and rank/scalar correctness controls. It passes the frozen all-positive natural exact-miss and resident-entry gates, but **uniform admission fails** on the fresh signed B8 exact-miss control. It is slower than the generic cubic control in counted group operations and does not achieve the original `O~(B^2)` target-work aspiration. All results are `[pcc:unverified]`.

**Integrated parent:** `4243f4d4080ea2eba3ee2d27eeb45791501ba3df`<br/>
**Implementation:** `suite/examples/prime_coordinate_locator_lane4.rs`, SHA-256 `0151358a9ec7b33d9b33a1a777d1464cda1651948880d681de0bb0f21a2b5bb1`<br/>
**Frozen evidence:** [PROTOCOL.md](PROTOCOL.md), [PREDICTIONS.md](PREDICTIONS.md), [INPUTS.json](INPUTS.json), [SEED_MANIFEST.json](SEED_MANIFEST.json)<br/>
**Measured rows:** [raw.jsonl](raw.jsonl), [SUMMARY.md](SUMMARY.md), [SUMMARY.json](SUMMARY.json)<br/>
**Editable figure:** [REPORT.svg](REPORT.svg)<br/>
**Combined figure/report:** [REPORT.pdf](REPORT.pdf)

## 1. Question and decision

Lane 4's preceding exact S3 cascade removed the cubic triple table only by charging `B` root/degenerate queries per generic probe. This successor asks for a genuinely circuit-aware operator accepting the signed pair inventory `D2`, ordered base-column circuit `G`, and target abscissa `w`, without either a dense cubic triple eliminant or a quartic pair-pair grid. The unchanged small-x filter is not run. `[pcc:unverified]`

The frozen admission gates are:

1. sub-cubic resident locator state, with output and rank storage charged;
2. exact-miss work strictly below `B*C(B,3)`, including a deliberately unscaled signed comparison;
3. complete fresh witness-set equality against direct enumeration and generic 3+3;
4. the existing three-descriptor plus actual-matrix/scalar gate, or a naturally detected same-residual/different-beta collision with witnesses in both batches;
5. setup, output, rank and verification accounting. `[pcc:unverified]`

The decision is mixed rather than promoted:

- **Correctness:** pass on every frozen cell and replay. `[pcc:unverified]`
- **All-positive natural object/probe/charged-work gates:** pass, with exact misses only at B12; B20/B28 have no exact misses, so their exact-miss gate is vacuous. `[pcc:unverified]`
- **Signed fresh generated B8 gate:** fail. Each exact miss uses 1,344 target probes against the unscaled bound 448, a ratio of exactly 3; the combined charged-work gate also fails. `[pcc:unverified]`
- **Original near-quadratic goal and improvement over generic:** not achieved. The block schedule has `Theta(B^(7/2))` target probes and `Theta(B^(5/2))` block state, while generic remains cheaper on the measured group-operation rows. `[pcc:unverified]`

## 2. Prior work and sources checked

The compact construction and its two state obstructions come from `crypto:research/m61_root_relation_20261126/pair_sum_quotient.md` and `target_intersection.md`: dense triple-resultant state is cubic under the random-support model, and the pair-product operator has quartic state. Low displacement rank alone does not locate a common root. `[pcc:unverified]`

The descriptor/nullspace and special-collision rules are inherited from `crypto:research/prime_cube_threshold_20261207/AFFINE_RANK_BARRIER.md` and the frozen [lane-4 report](../../prime_field_relation_execution_20261210/lanes/lane4/REPORT.md). The implementation reuses the lane-4 `Curve`, `FactorBase`, direct-truth and independent BigUint scalar paths. `[pcc:unverified]`

Research-kb revision `d47bbc4827ae4884b5df841f6110b2f2` (last refresh 2026-11-20) was queried with:

- `prime field six term target intersection circuit aware D2 G w`;
- `cubic triple eliminant quartic pair grid`;
- negative form `no circuit aware target intersection six term`.

The negative query had no relevant hit, which is not evidence of absence. December primary files were read directly. Previously opened related scoped sources include `source:a7a05940c27f916c496628104fedc345`, `source:6d32716d0d97d63acdf3a39fb0e67c50`, and `source:067554b9cc83695c94c5d1145b179fe6`. The sibling lead-atlas command was attempted, but `crypto-autoresearcher:tools/lead_atlas.py` is vault-filtered in this checkout and failed as non-UTF-8 Python; no atlas match is claimed.

## 3. Operator and exact cost model

### 3.1 Lazy `(D2,G)` circuit

For `i<j`, `D2` stores `(i,j,s_j,P_i+s_jP_j)`, with one sign in all-positive mode and two in signed mode. A `G` branch with `k>j` evaluates

```
T = P_i + s_j P_j + s_k P_k.
```

The support rule emits every distinct-index triple exactly once; it is not a coordinate filter. Direct curve addition selects the exact root and sign of the branch. The target interface receives `R` and `w=x(R)`, never the target scalar or factor-base logarithms. `[pcc:unverified]`

### 3.2 Blocked target intersection

Let `N=C(B,3)` all-positive or `N=4*C(B,3)` signed, and `c=ceil(sqrt(B))`. The circuit stream is partitioned into blocks of at most `ceil(N/c)` triples. For each block, the operator retains only that block's x-keyed hash map, streams the complete circuit, computes `R-s_tT`, resolves all signs and index disjointness, and verifies every candidate. Canonical sorting/deduplication returns the complete witness set. `[pcc:unverified]`

No dense `D3`, triple-eliminant coefficient vector, or `K_(k,l,w)(U,V)` pair grid is formed. Regenerating the stream per block gives the source-loop bounds

```
resident block entries = Theta(B^(5/2)),
all-positive probes    = c*C(B,3) = Theta(B^(7/2)),
signed probes          = 8*c*C(B,3).
```

The signed bound is intentionally not divided by sign or global-negation symmetry. `[pcc:unverified]`

### 3.3 Streaming rank and charged output

The successor does not retain a dense witness-by-base matrix. Each relation is inserted into an incremental reduced row-echelon basis with at most `B+1` pivots and width `B+2`; descriptors use a separate three-column basis. The same consistency, free-target-nullspace and scalar-recovery rules as lane 4 are then applied. `[pcc:unverified]`

`charged_target_work` separately sums circuit emissions, target probes, candidate checks, witness verification, actual output-sort comparisons and deduplication scans. Curve group operations, setup, rank field operations/inversions, output bytes and both scalar replay paths remain separate fields in the raw rows. `[pcc:unverified]`

## 4. Fresh exhaustive completeness

Both fresh controls have zero direct-truth mismatches and zero generic/circuit mismatches over every nonidentity residual. `[pcc:unverified]`

| fresh control | targets | candidate witnesses | exact misses | max resident entries | signed probe gate | signed charged-work gate |
|---|---:|---:|---:|---:|---|---|
| F101, B9, signed | 108 | 5,326 | 0 | 112 < 729 | vacuous | vacuous |
| generated p=n=2749, B8, signed | 2,748 | 1,792 | 1,432 | 75 < 512 | fail | fail |

The generated B8 circuit emits 224 signed triple representatives and uses three blocks. Its 3,693,312 aggregate probes are 2,748 times 1,344. On each of the 1,432 exact misses this is three times the required 448-probe ceiling. This is a negative cost result, not a completeness failure. `[pcc:unverified]`

The F101/B9 cell hits on every residual, so it supplies no exact-miss cost evidence. Its true gate flags must not be read as a signed cost pass. `[pcc:unverified]`

## 5. Fresh natural panel and exact misses

Three fresh 12-bit curves were paired on identical residual streams at B12/20/28. Generic and circuit witness digests and rank decisions are equal in every cell. `[pcc:unverified]`

| B | cells | accepted | exact misses | witness rows | generic probes | circuit probes | generic group ops | circuit group ops | charged circuit work |
|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| 12 | 3 | 0 | 18 | 6 | 5,280 | 21,120 | 5,879 | 56,036 | 55,914 |
| 20 | 3 | 3 | 0 | 289 | 27,360 | 136,800 | 56,247 | 384,459 | 408,169 |
| 28 | 3 | 3 | 0 | 2,299 | 78,624 | 471,744 | 308,465 | 1,447,882 | 1,792,786 |

At B12 the candidate uses 880 probes per residual, below the all-positive exact-miss ceiling `12*C(12,3)=2,640`; all 18 actual misses also pass the combined charged-work gate. Nevertheless, only six witness rows are returned across the three cells and none determines its target. Thus the cost gate passes while the scalar outcome remains negative/inconclusive for those cells. `[pcc:unverified]`

At B20 and B28 all six cells determine and verify their target, but there are no exact misses. The candidate uses five/six times the generic probes and substantially more group operations. No exponent is fitted to these three toy sizes. `[pcc:unverified]`

The maximum resident-entry counts, including per-target output and a conservative streaming-rank basis bound, are 194 at B12, 474 at B20 and 882 at B28, respectively below 1,728, 8,000 and 21,952. Maximum blocks contain 55, 228 and 546 triples. These are finite entry-count checks, not a general output-sensitive asymptotic theorem. `[pcc:unverified]`

## 6. Descriptor, scalar and natural-collision gates

### 6.1 Three-descriptor control

The F101/B35 all-positive control reproduces lane 4 exactly in both arms. `[pcc:unverified]`

| prefix | witness rows | descriptor rank | matrix rank | target unique | accepted | recovered |
|---:|---:|---:|---:|---|---|---|
| 1 | 14,874 | 1 | 34 | false | false | null |
| 2 | 29,757 | 2 | 35 | false | false | null |
| 3 | 44,642 | 3 | 36 | true | true | 17 |

The final scalar passes `[17]G=Q` through both u64 and BigUint arithmetic. One/two batches remain target-ambiguous despite many witnesses; three descriptors alone were not used as a substitute for the matrix check. `[pcc:unverified]`

### 6.2 Naturally found collisions

The fresh F101/B12 special stream finds duplicate residual `(3,23)` at batches 7 and 23, with `(alpha,beta)=(17,102)` and `(66,35)`. Both batches have witnesses; the recovered scalar is 17 and both arithmetic paths verify it. `[pcc:unverified]`

A second natural collision occurs on curve seed `0x4c06000000000003`, B20, batches 3 and 5 at residual `(2168,1985)`, with representations `(3032,323)` and `(853,2409)`. It recovers 1528 and passes both replays. These are unselected finite-stream observations, not a method to manufacture collisions at cryptographic size. `[pcc:unverified]`

## 7. Full accounting and why this is not an improvement

The final B35 candidate rank row records:

| charged component | value |
|---|---:|
| pair setup group operations | 595 |
| target probes | 117,810 |
| circuit emissions | 186,540 |
| candidate checks / witness verifications | 892,840 / 892,840 |
| canonical output witnesses | 44,642 |
| output-sort comparisons / dedup scans | 16,296,795 / 892,840 |
| combined charged target work | 19,279,665 |
| query group operations | 4,736,003 |
| relation field operations / inversions | 10,346,828 / 36 |
| rank-stage u64 group operations | 10 |
| scalar replays per arithmetic path | 2 |
| maximum per-target output-byte estimate | 25,463,524 |

Output capacity and canonicalization are therefore visible rather than hidden by the probe ratio. The output-byte estimate includes Vec capacities and per-witness heap payloads; it is not a calibrated peak-RSS measurement. No general sub-cubic output bound is claimed. `[pcc:unverified]`

For comparison, the generic B35 control uses 19,635 probes and 4,454,797 query group operations. The natural aggregate candidate/generic group-operation ratios are 9.532 at B12, 6.835 at B20 and 4.694 at B28. These are operation-count ratios on a shared host-independent workload, not wall-time speedups. `[pcc:unverified]`

## 8. Negative and inconclusive findings

- The exact blocked circuit does not meet the signed exact-miss requirement on fresh generated B8. `[pcc:unverified]`
- All-positive B12 exact misses are cheaper under the frozen charged-work rule but yield too few rows for scalar recovery. `[pcc:unverified]`
- B20/B28 exact-miss gates are vacuous because every residual hits. `[pcc:unverified]`
- F101/B9 signed exact-miss gates are also vacuous because every residual hits. `[pcc:unverified]`
- The finite resident-entry checks do not prove a general sub-cubic bound when output itself is large. `[pcc:unverified]`
- No growing-family coverage, wall-time, cold one-target, rho, or security conclusion follows. `[pcc:unverified]`

## 9. Proof map / no-new-theorem statement

No new mathematical theorem is claimed, so no new Lean formalization is required for this lane. The obligations and evidence are:

- **Circuit-stream coverage:** the `k>j` support rule is a direct bijection with ordered distinct triples; the unit test compares the complete stream against `build_triples` in both sign modes. This is an implementation identity, not a new theorem.
- **Blocked/generic/direct-truth equality:** finite computational evidence on both fresh exhaustive controls, plus per-cell semantic digest equality. It is not a general proof for every curve/base.
- **Block cost formulas:** direct source-loop accounting for `c=ceil(sqrt(B))`; not a lower bound on other circuit-aware algorithms.
- **One/two fixed-sum ambiguity and three-descriptor scope:** the existing affine-rank lemma and the actual streaming matrix rows are reused; no new rank guarantee is claimed.
- **Special-collision formula:** existing elementary modular algebra, actual stream detection and two arithmetic implementations; not independent PCC verification.
- **Exact-miss and resident gates:** finite measured rows only. Empty candidate output is exact for this implementation because every block scans the complete stream; it is not a filtered unknown.
- **Original `O~(B^2)` locator:** not exhibited. The measured `Theta(B^(7/2))` regeneration route does not satisfy it.

## 10. Validation, failures and reproduction

- `cargo test --release --manifest-path suite/Cargo.toml --example prime_coordinate_locator_lane4`: **7/7 passed**. See [test_pass_final.log](test_pass_final.log).
- Scoped Clippy with the 15 inherited library-lint allowances passes; see [clippy_scoped.log](clippy_scoped.log). The first run's two successor style errors are preserved in [clippy_scoped_failure.log](clippy_scoped_failure.log).
- The initial compile's ambiguous integer and JSON branch-type errors were repaired before the initial experiment; no mathematical outcome was selected by those fixes.
- The initial experiment is retained as `raw_initial.jsonl`, SHA-256 `23cd8ecc701ce066a24afb0c702612dcda2d5979ab532ad2b28f32cabceb14ad`. [AMENDMENT-20261211.md](AMENDMENT-20261211.md) records the subsequent accounting-only instrumentation changes.
- Final `raw.jsonl`, `raw_replay.jsonl` and `raw_replay_final.jsonl` are byte-identical, SHA-256 `892cdaec84a6e419986f48617e0f68a7a12e9d0f69a49cdb1f3b56036a309299`. This is deterministic repeatability, not independent replication. `[pcc:unverified]`
- The unchanged legacy lane-4 mode reproduces its frozen raw file byte-for-byte, SHA-256 `42fc31a7bc783cf215a7bd28459ad507e6ec8b503d4935b9ce9477d0c864d33f`.
- Repository-wide `cargo fmt --check` reports unrelated pre-existing formatting differences. The changed example passes direct `rustfmt --check` and `git diff --check`.
- No timing benchmark was run, so no benchrec record, hardware isolation tier or performance manifest is applicable. No paid cloud, PR, research-branch push or PCC claim was made.

Reproduce from the repository root:

```sh
cargo test --release --manifest-path suite/Cargo.toml \
  --example prime_coordinate_locator_lane4
cargo run --release --manifest-path suite/Cargo.toml \
  --example prime_coordinate_locator_lane4 -- \
  --six-term --out research/prime_field_relation_next_20261211/six_term/raw.jsonl
cargo run --release --manifest-path suite/Cargo.toml \
  --example prime_coordinate_locator_lane4 -- \
  --six-term --out research/prime_field_relation_next_20261211/six_term/raw_replay_final.jsonl
cmp research/prime_field_relation_next_20261211/six_term/raw.jsonl \
    research/prime_field_relation_next_20261211/six_term/raw_replay_final.jsonl
python3 research/prime_field_relation_next_20261211/six_term/analyze_results.py
python3 research/prime_field_relation_next_20261211/six_term/make_report_pdf.py
```

The pre-experiment checkpoint is snapshot `20261212T020911Z-fab3088c1cb2` under `refs/heads/checkpoints/cryptanalysis/research__prime-field-lane4-six-term-20261211`. The initial-outcome checkpoint is `20261212T022357Z-fab3088c1cb2`. These are checkpoint refs, not research-branch pushes.

Conductor conflict checking returned `allow` for successor-only scopes. Three `coord_start_work(attach_to=T-173)` attempts returned internal 500 errors, so no valid lease is claimed.

## 11. Next discriminating action

Do not tune the block count or rerun small-x: the present route is exact but still regenerates `Theta(B^(7/2))` triple work, fails the signed B8 gate and loses to generic group operations. The next materially different experiment is a **black-box/structured common-root operator directly on `(D2,G,w)`**, such as a genuinely implicit subresultant or quotient-algebra null-vector method that never expands dense `D3`. Its first frozen control must repeat the fresh signed B8/B9 equality and unscaled exact-miss gates, charge output/rank/verification, and demonstrate lower work than both this blocked route and generic before any natural or cold one-target promotion. `[pcc:unverified]`

No canonical cost graph, leaderboard, boundary row or progress series changed: there is no promoted improvement. The new SVG/PDF are explanatory and source-linked to this successor's raw rows. `[pcc:unverified]`
