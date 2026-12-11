# Lane 5: Frobenius–Stickelberger sparse-circuit decoding

Status: **complete frozen toy panel; positive counted-cost result with individual
negative rows retained**. All outcomes are producer-run and
`[pcc:unverified]`; no PCC claim, benchmark admission, wall-time speedup, or
production ECDLP claim is made.

## Decoder and scope

The pinned quotient nullspace decoder (PQND) accepts only a prime and public
vectors. It never receives curve points, a group operation, a scalar, or a
planted support. For jet length `m=k+1`, it first excludes every circuit of
weight below `k`, contracts the prescribed vector `w`, visits `(k+1)`-column
information sets in a seeded affine permutation, lifts quotient null vectors,
and resolves higher-nullity sets exactly. A returned witness contains distinct
support indices and nonzero coefficients satisfying `w=sum c_i v_i` in the
original coordinates.

The construction is new for this lab's prescribed-element Wronskian/jet
formulation. It is not a claim of a new generic information-set or scalar-
projective decoding paradigm. Prange ISD, F_q ISD, and projective Stern are
prior art. In particular, projective Stern uses an augmented code and scalar-
projective collisions; PQND instead contracts the prescribed vector in the
column/jet matroid. The exact lower-weight certificate, affine prescribed-
circuit schedule, higher-nullity resolution, and witness/rank receipt are the
specific combination tested here.

## Frozen experiment

The protocol, pre-outcome amendment, seed manifest, public/private fixtures,
derived seeds, environment, and source hashes are in this directory. The panel
uses `k=2,3,4`, three base sizes per `k`, eight replicates, four targets per
base, and a paired random-base control with the same planted support and
normalized coefficients. Unique-minimum admission is intentional and is not a
natural-relation-yield sample.

The reference is full exhaustive prescribed-element search through weight `k`,
including the full weight-`k` scan. Primary cost is
`A=additions+multiplications+inversions`, with subtractions and additive
inverses counted as additions. Candidate solves, subset-unrank steps,
degenerate solves, and schedule GCD steps are secondary columns. No wall-time,
PRNG/serialization, Pollard-rho, or asymptotic conversion is asserted.
`[pcc:unverified]`

## Results

The accepted curve is `y^2=x^3+7` over `F_1000003`, with prime group order
`N=999007`. The run contains 144 cases and 576 target comparisons (288 per arm).
Every pooled ratio below is `PQND A / exhaustive A`; min/median/max are over the
eight four-target cases in the cell. Extended cost adds subset-unrank and
schedule-GCD steps to `A`. All ratios are exact integer ratios printed to six
decimals. `[pcc:unverified]`

| Cell | Arm | Exhaustive A | PQND A | Pooled | Min | Median | Max | Extended ratio |
|---|---|---:|---:|---:|---:|---:|---:|---:|---:|
| k2B12 | jet | 76,416 | 31,552 | 0.412898 | 0.288735 | 0.405936 | 0.653790 | 0.421051 |
| k2B12 | random | 76,416 | 23,041 | 0.301521 | 0.256072 | 0.304020 | 0.362542 | 0.307811 |
| k2B18 | jet | 171,552 | 52,325 | 0.305010 | 0.171796 | 0.321932 | 0.454160 | 0.309879 |
| k2B18 | random | 171,552 | 46,524 | 0.271195 | 0.189843 | 0.264340 | 0.346251 | 0.275567 |
| k2B24 | jet | 304,704 | 80,309 | 0.263564 | 0.139834 | 0.238212 | 0.490181 | 0.267273 |
| k2B24 | random | 304,704 | 79,411 | 0.260617 | 0.186410 | 0.262826 | 0.369276 | 0.264241 |
| k3B12 | jet | 625,344 | 236,665 | 0.378456 | 0.308566 | 0.365463 | 0.522081 | 0.380639 |
| k3B12 | random | 625,344 | 188,170 | 0.300906 | 0.258866 | 0.290240 | 0.353150 | 0.302911 |
| k3B18 | jet | 2,166,368 | 566,923 | 0.261693 | 0.161251 | 0.254753 | 0.427096 | 0.263245 |
| k3B18 | random | 2,166,368 | 556,383 | 0.256828 | 0.154807 | 0.226050 | 0.506917 | 0.258494 |
| k3B24 | jet | 5,208,448 | 1,249,091 | 0.239820 | 0.146104 | 0.207067 | 0.405076 | 0.241061 |
| k3B24 | random | 5,208,448 | 1,306,746 | 0.250890 | 0.130261 | 0.238086 | 0.364150 | 0.252123 |
| k4B10 | jet | 1,394,080 | 573,768 | 0.411575 | 0.359629 | 0.403942 | 0.463698 | 0.413031 |
| k4B10 | random | 1,394,080 | 568,875 | 0.408065 | 0.354889 | 0.411368 | 0.461012 | 0.409467 |
| k4B14 | jet | 5,759,328 | 2,055,709 | 0.356936 | 0.280249 | 0.340133 | 0.465033 | 0.357862 |
| k4B14 | random | 5,759,328 | 2,082,633 | 0.361610 | 0.306100 | 0.362474 | 0.399863 | 0.362530 |
| k4B18 | jet | 16,460,064 | 4,667,836 | 0.283586 | 0.198622 | 0.302544 | 0.339704 | 0.284318 |
| k4B18 | random | 16,460,048 | 4,702,489 | 0.285691 | 0.255035 | 0.270529 | 0.341814 | 0.286421 |

Thus the frozen largest-`B` prediction P2 holds for every `k`, and the extended
accounting gives the same direction. Every four-target case ratio is below 1;
the largest is 0.653790. This is a counted-cost improvement over the full
exhaustive reference on the admitted toy fixtures, not a `poly(B)` decoder or an
asymptotic separation. `[pcc:unverified]`

### Negative and inconclusive rows

Three of the 576 individual targets have PQND/exhaustive `A >= 1`; 573 are below
1. They are retained in the producer-commit raw results and `ARTIFACTS.json`, and shown here rather than hidden by the favorable pooled gate. `[pcc:unverified]`

| Case / target | Arm | Exhaustive A | PQND A | Ratio | PQND information sets |
|---|---|---:|---:|---:|---:|
| k2B12-r01-jet / t02 | jet | 2,388 | 3,101 | 1.298576 | 109 |
| k3B18-r02-jet / t01 | jet | 67,699 | 86,034 | 1.270831 | 1,310 |
| k3B18-r04-random / t00 | random | 67,699 | 79,139 | 1.168983 | 1,195 |

No cell was censored, no decoder failed, and no higher-nullity resolution was
needed in the measured panel (`degenerate_solves=0`). The dedicated Rust
higher-nullity control passed separately. Five fixture attempts were rejected
for relation-rank deficit and then replaced on the next attempt; all 283 other
jet targets were accepted on attempt one, and every random base was accepted on
attempt one. There were no uniqueness-admission failures. `[pcc:unverified]`

### Candidate and random-control comparison

At the largest `B`, candidate linear-system solves and subset-unrank steps also
fall below exhaustive search. `[pcc:unverified]`

| Cell | Arm | Exhaustive solves | PQND solves | Solve ratio | Exhaustive unrank | PQND unrank |
|---|---|---:|---:|---:|---:|---:|
| k2B24 | jet | 9,600 | 3,217 | 0.335104 | 9,600 | 3,217 |
| k2B24 | random | 9,600 | 3,182 | 0.331458 | 9,600 | 3,182 |
| k3B24 | jet | 74,368 | 23,407 | 0.314746 | 74,368 | 23,407 |
| k3B24 | random | 74,368 | 24,368 | 0.327668 | 74,368 | 24,368 |
| k4B18 | jet | 129,504 | 47,921 | 0.370035 | 129,504 | 47,921 |
| k4B18 | random | 129,504 | 48,217 | 0.372321 | 129,504 | 48,217 |

The frozen P3 alert compares jet/random normalized median costs at largest `B`.
The ratios are 0.906348 (`k=2`), 0.869716 (`k=3`), and 1.118342 (`k=4`), all
inside `[2/3,3/2]`; pooled ratios are 1.011308, 0.955879, and 0.992630. No
jet-specific cost separation is detected by this control. `[pcc:unverified]`

## Witness and independent relation rank

“Independent” here means linearly independent relation rows, not independent
verification by another producer. For each jet case, recovered `+1` support rows
are reduced modulo the prime group order `N`; for each random case, recovered
coefficient rows are reduced modulo `p`. `[pcc:unverified]`

- All 576 PQND outputs equal the exhaustive output and the evaluator-only
  planted support and normalized coefficients.
- All 576 original-coordinate circuit equations hold under the evaluator. All
  288 jet supports additionally satisfy `R=sum P_i` using points withheld from
  the solver; the random arm has no group-witness assertion.
- All 144 four-target relation sets have rank four, exactly matching both the
  planted and exhaustive-recovered rank. No rank loss or rank gain occurred.
- All 12 representative replays (one per `k`, arm, and decoder) reproduce the
  exact mathematical output and operation counts. A second full run produced
  byte-identical raw results; this is repeatability, not an independent
  replicate or independent verification.

The witness and rank predictions P1/P4 therefore hold on the complete frozen
panel. `[pcc:unverified]`

## Decoder-class interpretation

**Answer to the cost question, with scope.** PQND recovers the admitted unique
minimum-weight circuit below full exhaustive prescribed-element search cost in
the frozen field-work model at every largest-`B` cell. The gain is a finite,
schedule-dependent factor, not a new asymptotic decoder class. The expected
first-hit information-set position remains on the order of
`binom(B,k)/(k+1)`, so the construction is still enumeration-level.
`[pcc:unverified]`

**Closed or not supported by this result.**

- The hope that prescribed-target contraction *by itself* supplies a
  jet-specific polynomial-time decoder is not supported: the random base shows
  the same normalized gain, and three individual targets are negative.
  `[pcc:unverified]`
- Plain PQND with a fresh RREF per information set is therefore closed as a
  route to claim a curve-specific asymptotic advantage **on this evidence**.
  This is a scoped algorithmic conclusion, not a proof that another schedule,
  pivot-reuse implementation, or decoder cannot succeed.
- The earlier BM/Prony and shifted-divisor observations close only the tested
  short-recurrence routes. Random-like BM linear complexity does **not** prove
  that every sparse-circuit decoder is impossible, and this experiment must not
  be read as such a proof.

**Left open.**

- The projective quotient/nullspace mechanism is viable for exact decoding and
  finite counted-cost gains; it is not closed by the GL associative-bilinear
  obstruction. That obstruction remains scoped to the prior harness curve and
  associative representations, which PQND does not construct.
- Projective Stern collision techniques, F_q Stern variants, partial-pivot
  reuse/MAGE, and non-associative or nontrivial-cocycle models remain open.
  The present p=0-style nullspace stage does not test their possible advantage.
- List decoding with a received word that actually reaches the required
  agreement regime remains a distinct question. This experiment neither
  implements Guruswami–Sudan nor settles the earlier Zhang–Liu lead.

The appropriate lead-atlas update is a measured constant-factor, enumeration-
level refinement of the elliptic-code ISD lead, not a claim that sparse circuit
decoding is generically solved or generically impossible. `[pcc:unverified]`

## Lean proof map

| Result | Lean declaration and exact scope | Status |
|---|---|---|
| Quotient dependency lifts to `span{w}` with target coefficient `(sum c_i v_i j)/(w j)`; requires `w j != 0` and keeps the pivot case explicit | `Lane5PQND.quotient_dependency_lifts` in `lean/PQND.lean` | Built with `lake env lean`; axioms `[propext, Classical.choice, Quot.sound]`; see `lean/RECEIPT.txt` |
| Affine schedule coverage, higher-nullity completeness, and the full minimum-weight decoder theorem | Not formalized | Rust unit controls and frozen panel only; no full-completeness theorem claimed |
| Operation ratios, group decomposition witnesses, and relation ranks | Not mathematical theorems in this lane | Producer-commit raw results and evaluator checks only |

The readable lift argument is: for every nonpivot coordinate `l`, the projected
null equation gives `sum c_i v_i l = (w_l/w_j) sum c_i v_i j`. At `l=j`, the same
identity is immediate after dividing by the nonzero `w_j`. Thus the original
combination is `lambda w` with `lambda=(sum c_i v_i j)/w_j`. Nonzero `lambda`
permits normalization to target coefficient `-1`; zero `lambda` is a base-only
dependency and is rejected.

## Validation and limitations

### Checks actually run

- `cargo build --release --bin ca-icx`: passed (`ca-icx-build.log`).
- `cargo test --release --lib frobenius_stickelberger_decoder`: **9 passed**,
  including exact RREF, all-residue Tonelli–Shanks controls, combination
  bijection, jet circuits, higher nullity, base-only rejection, rank, and the
  large-prime fixture-generator smoke test (`rust-tests.log`).
- Exact required clippy command
  `cargo clippy --release --lib --bin ca-icx --test icx -- -D warnings`:
  **failed on 33 pre-existing errors outside this lane**, with no
  `frobenius_stickelberger_decoder.rs` or `lane5_fs_decoder.rs` reference
  (`clippy-full.log`). The scoped command suppressing only those pre-existing
  lint categories passed (`clippy-scoped.log`). No unrelated file was edited.
- Lean build and `#print axioms`: passed with the three standard axioms; no
  `sorry`, custom axiom, native evaluation, or `lean4checker` installation is
  claimed (`lean/RECEIPT.txt`).
- Frozen-input and source-content hash checks: true. A second complete run was
  byte-identical (`run-replay.log`).
- Results SHA-256:
  `e26735632ce5b041a5706b9b6d2ff4462859e9b9283b107eaeeed1669ce26077`.
- Public fixtures SHA-256:
  `a858e8f7fa6e9403b7f18aa8cc1ca9f02e46de28ed5df4cbd62cd0d6cf9deb0c`;
  private fixtures:
  `15d8db387ae9ff3d8022b3614efe6bf89df693102afb060f365a908b31741aaf`;
  derived seeds:
  `cdeb5bf1667da92152cce93a16621944844185679f798be16bb671ebebcf67d3`.

Development failures before the freeze are also retained in the run history:
one deliberately base-only test target accidentally had a real circuit and was
replaced after an exhaustive control exposed it; two initial CLI type errors
were fixed before any outcome. Five lane-local clippy findings were fixed; the
remaining exact-gate errors are pre-existing and out of scope.

### Limits

- Fixtures are planted, unique-minimum, rank-four toy instances. They test exact
  decoding and witness/rank preservation, not natural relation yield, a full IC
  pipeline, or a Pollard-rho comparison. `[pcc:unverified]`
- Eight replicates and small `B` support per-cell min/median/max only. No
  asymptotic fit, wall-time tier, memory-speed claim, or statistical speedup is
  made. PRNG and serialization are outside `A`; schedule counters are reported
  separately.
- The RREF evaluator is shared by both decoders. Witness/rank checks are
  producer-run self-checks, not independent verification or a PCC claim.
- Formalization is partial: the quotient lift is proved, while full decoder
  completeness and all empirical statements remain outside Lean.
- `coord_start_work(attach_to="T-173")` returned an internal error rather than
  a lease. The corrected execution-root conflict check returned `allow`; all
  edits stayed in lane scopes. The lead-atlas CLI was unreadable as non-UTF-8,
  so research-kb and primary files were used instead.
- No canonical graph required correction: this is a new lane-local decoder
  diagram, not a change to a curve/isogeny graph or a prior measured edge.

### Reproduction

From the worktree, with the frozen files unchanged:

```sh
# Restore the large raw inputs from the producer commit; they are not in the final tree.
git show 59f8631b602e532eb79caf5d1dc645e6986c677b:research/prime_field_relation_execution_20261210/lanes/lane5/fixtures_private.json > research/prime_field_relation_execution_20261210/lanes/lane5/fixtures_private.json
git show 59f8631b602e532eb79caf5d1dc645e6986c677b:research/prime_field_relation_execution_20261210/lanes/lane5/results.json > research/prime_field_relation_execution_20261210/lanes/lane5/results.json

cd suite
cargo test --release --lib frobenius_stickelberger_decoder
cargo run --release --bin lane5_fs_decoder -- run \
  --config ../research/prime_field_relation_execution_20261210/lanes/lane5/SEED_MANIFEST.json \
  --fixtures ../research/prime_field_relation_execution_20261210/lanes/lane5/fixtures_private.json \
  --out ../research/prime_field_relation_execution_20261210/lanes/lane5/results-replay.json
cd ..
python3 - <<'PY'
import json
from pathlib import Path
root = Path('research/prime_field_relation_execution_20261210/lanes/lane5')
a = json.loads((root/'results.json').read_text())
b = json.loads((root/'results-replay.json').read_text())
a.pop('source_commit')
b.pop('source_commit')
assert a == b
print('semantic and exact-count replay matches; packaging commit ignored')
PY
python3 research/prime_field_relation_execution_20261210/lanes/lane5/make_visuals.py
```

The replay output is deliberately separate from the producer-commit `results.json` restored above.
The source-content hash gate allows the final packaging commit while refusing
any actual source or input change. Only the `source_commit` metadata field is
excluded from the post-packaging comparison; every case, cost, rank, summary,
and replay field must match exactly.

## Sources checked

- `crypto:research/prime_field_ic_lab_20261205/RESULTS.md`, SHA-256
  `6162802075df68da5aa33771917602f87e668a00bd7da477f1a4b993bb15e9a2`,
  especially lines 139–181: the circuit formulation and earlier BM/Prony tests.
- `crypto:research/prime_field_ic_lab_20261205/SUBEXP_STATUS.md`, SHA-256
  `b552013930b6caeb45fff88c747baa74de44f89d8ba4a27b8f1605b77e0356e6`.
- `crypto:research/prime_field_ic_lab_20261205/GL_OBSTRUCTION.md`, SHA-256
  `4a30d9f7d8e4b02dee829d2460ea2ab67f38cbc106b99f73dff21b7c9c2f3461`.
- Exact fixture convention:
  `crypto:research/prime_field_ic_lab_20261205/notes/frob_test.sage`.
- Eiben–Koana–Wahlström, [Determinantal Sieving](https://arxiv.org/abs/2304.02091):
  basis/span sieves, not a direct odd-characteristic prescribed-element minimum-
  circuit decoder.
- Wu–Zhuang, [Syndrome decoding meets multiple instances](https://arxiv.org/abs/2209.06656)
  and Prange's information-set framework as reviewed there.
- Peters, [Information-Set Decoding for Linear Codes over F_q](https://eprint.iacr.org/2009/589).
- Carrier–Hatey–Tillich, [Projective Space Stern Decoding](https://arxiv.org/abs/2312.02607),
  Sections 4–5: augmented-code and scalar-projective prior art.
- Zhang–Liu, [Solving ECDLP via List Decoding](https://eprint.iacr.org/2018/795):
  primary abstract; the earlier lead's enumeration prediction remains a separate
  question from this exact PQND test.
- Cheng, [Hard Problems of Algebraic Geometry Codes](https://arxiv.org/abs/cs/0507026):
  minimum-distance hardness context, not a proof that every jet decoder is hard.
- research-kb revision `d47bbc4827ae4884b5df841f6110b2f2`, including positive
  and negative queries. Principal hits read in full:
  `source:2d29141bb4e2f53da242afb768f5db85`
  (`knowledge/leads/ecdlp/ic-prime/LEAD-ICP-elliptic-code-list-decoding.yaml`),
  `source:598335d2ee90dcba1b60dbddb0fdde7d`
  (`knowledge/leads/ecdlp/exotic/LEAD-EXO-elliptic-code-list-decoding.yaml`),
  `source:7cbf92fe4a4732339b525368f269f5d0` (Prange literature note), and
  `source:c34499af1a0dec9393a9e8c664d7702d` (MAGE literature note). The catalog
  predates the December lab files; no hit is treated as proof of absence.

## Next action

Implement a prescribed-target **projective Stern** arm with exact lower-weight
certification, and separately a PQND partial-pivot-reuse arm. Run both on these
same frozen fixtures before any tuning, charging collisions, list memory, RREF,
PRNG, and all lower-weight work. If either improves the normalized cost beyond
PQND on both jet and random arms, validate on fresh larger-`B` seeds and then
test whether any jet-specific separation survives. If neither improves, record
that boundary and leave nontrivial-cocycle constructions as the next distinct
mechanism. Also update the elliptic-code ISD lead with this measured
constant-factor, enumeration-level result. `[pcc:unverified]`
