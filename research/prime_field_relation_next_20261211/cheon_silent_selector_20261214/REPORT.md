# Report: same-sign/squareclass silent selector for Cheon prescribed lifts

Study id: `CHEON-SILENT-SELECTOR-20261214`. Producer-side standing
`[pcc:unverified]` throughout; no PCC id is minted (no coordinate-input
evaluator with a finite control screen is claimed for this instrument).
Date 2026-12-14. Thread: `prime_field_relation_next_20261211` (lane 9a
successor), cryptanalysis repo, conductor T-811, branch
`research/prime-field-relation-cheon-lifting-20261211`, PR #2895.

## 1. Question and decision

**Question.** Can a deterministic, outcome-free, coordinate-only *silent
selector* replace the full ordinate-box enumeration of the Cheon
sign-arm lift on the same-sign arms — reproducing the box's
accepted-cell set and every dependency row exactly, at strictly lower
charged cost — while retaining the exact non-alias gate, the direct-cost
gate and the coordinate-only recovery set, on fresh coordinate-only
targets at larger-prime held-out cells?

**Decision** `[pcc:unverified]`. Yes for the enumeration instrument, no
for promotion as a relation source. On every non-vacuous cell the selector
emits exactly the box's accepted cells, every dependency row is identical
(in order, not merely as a set), and the charged total is strictly below
the box's: 103,206 vs 175,048 at p=43 (ratio 0.5896), 4,196 vs 8,740 at
p=59 (0.4801), 3,214 vs 7,768 at p=83 (0.4137), 221,324 vs 301,655 at
p=101 (0.7337), 55,938 vs 75,029 at p=103 (0.7456), 35,812 vs 70,050 at
p=107 (0.5112). The lift family itself still does not promote: nine new
certified dependencies appear at the larger primes (one at p=101, four at
p=103, four at p=107), but every one of the 27 certified relations across
the study is a direct line alias, non-alias rank beyond degree three is
zero on every cell, coordinate-only coverage fails on every larger
held-out prime, and `held_out_promotion=false` — all six frozen
predictions hold.

## 2. Corpus and protocol

Frozen protocol `PROTOCOL.md` with `PREDICTIONS.json`, `input.json`,
`seed_manifest.json` and `FREEZE.json` (freeze commit `85c97375b`,
before outcomes). Source curve unchanged: `E0: y^2 = x(x^2 - x + 16)`.
Development primes 31, 43 (equivalence phase, selector paired against the
box in one process); held-out primes 59, 83 (bridge cells, directly
comparable to the frozen panel) and 101, 103, 107, 109 (fresh larger
primes). All parameters carried over unchanged from the frozen panel:
`t_max=64`, four representatives per point, ordinate shifts `[-8,8]`,
relation coefficients `|a|,|b|<=8`, fixed base `[G,...,kG]` with
`k=min(6,r-1)`, `G` the lexicographically first point of the largest
prime point order. Targets: every nonzero `d` in `1..r-1` per prime,
formed by the evaluator alone; the solver receives only `p` and the
coordinates of `G` and `Q`. The original H-XEDN-4a5b50 32-pair corpus is
VLT1 ciphertext remotely and is not claimed to be replayed.

## 3. The collapse: theorem and derivation

For a same-sign arm (`tau = sigma`), representative pair `(t,u)` and
ordinates `w = w0 + p*j`, `z = z0 + p*k`, the frozen construction computes

```
U(j) = U0 + 2*w0*j + p*j^2,   V(k) = V0 + 2*z0*k + p*k^2,
U0   = (w0^2 - sigma*t^4 + t^2 - 16*sigma)/p,   (exact by the arm congruence)
V0   = (z0^2 - sigma*u^4 + u^2 - 16*sigma)/p,
det  = sigma*(t^2 - u^2) =: sigma*D,
a_num = tau*U - sigma*V = sigma*(U - V),
b_num = t^2*V - u^2*U.
```

With `m = j+k` and `s = j-k`,

```
U - V = (U0 - V0) + (w0 - z0)*m + (w0 + z0)*s + p*s*m =: Delta(j,k).
```

Since `t^2 = u^2 (mod D)`, `b_num = t^2*V - u^2*U = u^2*(V - U) + D*(...)
= -u^2*(U - V) + D*(...)`, so `D | a_num` implies `D | b_num`. Therefore

```
box accepts (j,k)  <=>  D | a_num  <=>  D | Delta(j,k),
```

and the `sigma` factor cancels in divisibility (`Delta_sigma = sigma*Delta`,
`det = sigma*D`), so the unfolded form is sign-independent; `sigma` enters
only through arm eligibility and `U0/V0`. The box's 289-cell scan per
representative pair is thus the solution set of one congruence family: for
each `s` in `[-16,16]`, solve the linear congruence
`(B + p*s)*m = -(C + A*s) (mod |D|)` with `A = w0+z0`, `B = w0-z0`,
`C = U0-V0`, via `g = gcd(B+p*s, |D|)`, solvability `g | (C+A*s)`, and
`m = m0 (mod |D|/g)` restricted to the box and to `m = s (mod 2)`.

**Losslessness.** The solver emits exactly the box's accepted cells: the
dev-phase control re-runs the box's own acceptance criterion
(`build_lift` returning `Some`) over the full box for every non-zero-d
representative pair and asserts set equality in-process (p=43: 13,872
verification cells); the unit tests repeat the cross-check on the p=43,
p=59 and p=101 base cells for both signs, and reproduce the 18 frozen
dependency cells' offsets as fixtures. A design-time pre-outcome check
matched the solver against brute force on 6,956 same-sign representative
pairs across p=31,43,59,83,101 (33,657 accepted cells; zero mismatches) —
protocol design evidence, not a run result.

## 4. Implementation

` suite/src/cryptanalysis/cheon_selector.rs` (new): the solver
`selector_cell_set`, the box-fallback pair search `search_pair_selector`
(same-sign arms through the solver, mixed-sign arms through the unchanged
box), the coordinate-only interface
`solve_coordinate_only_selector`, the study driver `run_selector_study`,
and six unit controls. `suite/src/cryptanalysis/cheon_lift.rs`:
visibility widening for reuse, extraction of the arm body
`search_arm` from `search_pair`, and extraction of `RelationRecorder`
from `evaluate_cell` — all semantics-preserving, pinned by a
byte-identical frozen-panel regression run at SHA-256
`aced3ffba4464b72c6a7610642e9f4dbc7f6232c50d1d475e8a5d5c45dd8f229`.

**Disclosed defect found and fixed during this work.** The first
extraction pass of `RelationRecorder` initialized the two
beyond-alias systems empty instead of cloning the line+conic and
line+conic+degree-three alias systems as the frozen code did; the
frozen-panel regression caught it immediately (it reported rank 3 at
p=43 where the frozen panel reports 0). The fix initializes the recorder
from the alias-system clones; the regression is byte-identical again.
No frozen evidence was rewritten.

## 5. Results

### 5.1 Equivalence phase (development primes)

| p | vacuous | relations identical (ordered) | pipeline totals identical | target sets identical | box ops | selector ops | ratio | verification cells |
|---|---------|-------------------------------|---------------------------|-----------------------|---------|--------------|-------|--------------------|
| 31 | yes | yes (0 relations) | yes | yes (0/1) | 683 | 683 | 1.0 | 0 |
| 43 | no | yes (16 relations) | yes | yes (4/4) | 175,048 | 103,206 | 0.5896 | 13,872 |

`[pcc:unverified]`

### 5.2 Held-out cells

| p | r | base | relations | non-alias rank | selector probes | accepted cells | selector ops | box ops | ratio | vacuous |
|---|----|------|-----------|----------------|-----------------|----------------|--------------|---------|-------|---------|
| 59 | 3 | 2 | 2 | 0 | 66 | 2 | 4,196 | 8,740 | 0.4801 | no |
| 83 | 3 | 2 | 0 | 0 | 66 | 0 | 3,214 | 7,768 | 0.4137 | no |
| 101 | 11 | 6 | 1 | 0 | 1,848 | 246 | 221,324 | 301,655 | 0.7337 | no |
| 103 | 7 | 6 | 4 | 0 | 396 | 86 | 55,938 | 75,029 | 0.7456 | no |
| 107 | 7 | 6 | 4 | 0 | 726 | 50 | 35,812 | 70,050 | 0.5112 | no |
| 109 | 2 | 1 | 0 | 0 | 0 | 0 | 5,463 | 5,463 | 1.0 | yes |

Selector/box equivalence (ordered relation identity, pipeline totals,
summaries, target sets) holds on every held-out cell; every cell's
`valid` flag is true; every returned coordinate-only candidate is
coordinate-checked and correct. `[pcc:unverified]`

The two p=59 dependencies are the frozen panel's dependencies, reproduced
exactly (t=10,u=49 and t=49,u=10 on (41,20),(41,39)). The p=109 cell is
the degenerate order-2 control (single base point (0,0), no eligible
arm, no pairs), retained as in the frozen protocol.

### 5.3 The nine new dependencies at the larger primes

All are same-sign `(+,+)` with both source abscissae quadratic residues,
all replay through global and source group law, all direct line aliases,
all degree-three aliases, all mutation-rejected. `[pcc:unverified]`

- p=101 (r=11): one relation, `a=2, b=-1` on base positions `[1,3]` —
  it encodes `4G = 2*(2G)`, a base-construction identity found unplanted
  among 256 certified non-torsion two-point candidates. Source
  `(14,34),(79,63)`, `t=32, u=33`.
- p=103 (r=7): four relations, `(+2,-1) [0,1]`, `(+2,+1) [0,4]`,
  `(+1,+2) [1,5]`, `(+1,-2) [4,5]` — mirrored sign pairs over the same
  `(t,u)` representatives `(4,11)` and `(11,4)`, the inverse-point
  pattern the frozen p=43 panel also showed.
- p=107 (r=7): four relations, the same mirrored structure on
  `(t,u) = (20,29)` and `(29,20)`, source points `(79,28)/(92,36)`,
  `(79,28)/(92,71)`, `(92,36)/(79,79)`, `(92,71)/(79,79)`.

### 5.4 Mixed-sign arms and the box fallback

At p=101 and p=109 (primes 1 mod 4) the `(-1)` arm is eligible for every
quadratic-residue abscissa, so mixed-sign arms exist on the fixed base.
The fallback ran them: at p=101 all 15 base-point pairs carried both
mixed arms through the unchanged box (289-1,156 cells per arm row),
yielding 1-2 nonsingular candidates per mixed arm and **zero**
dependencies — the selector's same-sign coverage plus the fallback
reproduces the whole panel. At p=103, 107 (primes 3 mod 4) only the
`(+,+)` arm was eligible, as on every frozen panel cell. `[pcc:unverified]`

### 5.5 Coordinate-only targets

| p | selector recovered | box recovered | all candidates correct |
|---|--------------------|---------------|------------------------|
| 31 | 0/1 | 0/1 | yes |
| 43 | 4/4 | 4/4 | yes |
| 59 | 2/2 | 2/2 | yes |
| 83 | 0/2 | 0/2 | yes |
| 101 | 5/10 | 5/10 | yes |
| 103 | 4/6 | 4/6 | yes |
| 107 | 4/6 | 4/6 | yes |
| 109 | 0/1 | 0/1 | yes |

Selector and box recovery sets are identical on every prime. `[pcc:unverified]`

## 6. Frozen prediction verdicts

All six hold `[pcc:unverified]`:

- **P1 (equivalence):** ordered relation identity, pipeline-total
  identity, summary identity, first-nonsingular identity and target-set
  identity on both development cells (p=31 vacuous).
- **P2 (cost dominance):** strictly below on every non-vacuous cell
  (six cells; ratios 0.4137-0.7456). The two vacuous cells (p=31, p=109)
  are equal-cost by the frozen definition.
- **P3 (squareclass localization):** every dependency of the study lies
  on a same-sign arm with both abscissae eligible under that sign; the
  box fallback found no mixed-sign dependency at any held-out cell
  (fallback exercised at p=101).
- **P4 (zero non-alias rank):** rank beyond degree three is zero on all
  six held-out cells; the frozen verdict extends to the larger primes.
- **P5 (target behavior):** identical recovery sets, all candidates
  coordinate-checked; full coverage fails on all four larger primes
  (5/10, 4/6, 4/6, 0/1).
- **P6 (promotion fails):** `held_out_promotion=false` — zero non-alias
  cells, zero cost wins against the direct arm, incomplete coverage.

## 7. Interpretation (labelled separately from measurements)

The selector is a measured stage gain on the enumeration stage: it
removes 26-59% of the charged operations of the box on the same cells,
and the saving tracks the rejection density — cells where the accepted
set is a large fraction of the box (p=101: 246 accepted of 1,848 probes
per representative pair, dense yield) save less than sparse cells
(p=83: 0 accepted, 66 probes). The rational dependency tail (certification
and the `a,b` search on every accepted cell) is unchanged and dominates
the total when yield is dense (p=101: 106,507 rational additions). The
selector therefore lowers the cell-probe cost of the family but does not
change its relation output: the family still produces only line aliases
at these sizes, and the promotion conjunction still fails.

The squareclass structure is robust: across all eight cells (frozen
panel and this panel), every base point abscissa was a quadratic
residue, dependencies occurred only on same-sign arms, and mixed arms
were either ineligible (primes 3 mod 4) or dependency-free (p=101).
This is an observation on the frozen corpus, not a theorem; the
lead-atlas question ("do same-sign squareclasses permit a small exact
dependency outside the signed-square lemma?") remains open at non-alias
rank, now tested at four more primes.

## 8. Limits and retained negatives

- Toy fields only (p <= 109) and small subgroups (r <= 11 at the larger
  primes); no asymptotic rate, no wall-time result, no timing tier, no
  deployed-target claim. Charged API operations only.
- Non-alias rank zero is a bounded negative on this panel, not an
  impossibility theorem.
- The p=31 and p=109 cells are vacuous controls (no eligible pair);
  their equal cost is retained, not dropped.
- Mixed-sign arms are outside the selector's scope by design; the
  fallback is the unchanged box, charged as the box.
- Verification cells (dev-phase brute-force cross-check) are charged
  separately and excluded from production totals.
- The original 32-pair corpus is not replayed; invalid run 3,
  inconclusive run 4 and the build-budget deviations of the frozen
  panel are retained in its own records.
- Budgets: release build 8m56s (frozen budget 45m), panel run 1m36s per
  run (frozen budget 90m), two runs byte-identical — no deviation this
  study.

## 9. Sources checked

- research-kb (`search_knowledge`, 2026-12-14): best hits
  `source:9d6c25a9fa87219860b0bd269ce18095` (RQ-XEDN-3bfe2e,
  crypto-autoresearcher:ledger/questions/RQ-XEDN-3bfe2e.yaml) and
  `source:93777f878ea9578e31b951b83b110fb7` (LEAD-ICP-char0-lifting-
  xedni-smoothness obstruction record); no supersession, no July-December
  2026 prescribed-global-lift construction superseding Cheon (predecessor
  panel's literature review: arXiv:2607.09814, ePrint 2026/137,
  ePrint 2026/3187).
- Lead atlas (`crypto-autoresearcher` knowledge/leads/ecdlp): VLT1
  ciphertext in this checkout; the `--match` tool is not runnable and is
  disclosed as such.
- Frozen predecessor evidence (read-only):
  `research/prime_field_relation_next_20261211/cheon_lifting/`
  (`results.json`, `summary.json`, `PROTOCOL.md`, `REPORT.md`).

## 10. Reproduction

```sh
# frozen driver regression (must stay byte-identical):
CARGO_TARGET_DIR=suite/target cargo build --release --offline \
  --manifest-path research/prime_field_relation_next_20261211/cheon_lifting/Cargo.toml
suite/target/release/cheon-lifting-replay \
  --input research/prime_field_relation_next_20261211/cheon_lifting/input.json \
  --output /tmp/results-regression.json
cmp /tmp/results-regression.json \
  research/prime_field_relation_next_20261211/cheon_lifting/results.json

# selector panel (run twice; byte-identical):
CARGO_TARGET_DIR=suite/target cargo build --release --offline \
  --manifest-path research/prime_field_relation_next_20261211/cheon_silent_selector_20261214/Cargo.toml
suite/target/release/cheon-selector-replay \
  --input research/prime_field_relation_next_20261211/cheon_silent_selector_20261214/input.json \
  --output results.json

# unit controls:
cd suite && cargo test --release --lib cheon_selector
```

Raw outputs: `results.json`, `results-replay.json` (SHA-256
`f59ef8d4a0fc91635330c98c9272ddbcce3a76f7b291136cf6622d5cccf860a8`,
byte-identical), `summary.json`, `validation.json`, `environment.json`.