# Lane 3: translation-stable Boolean `Report_T` and a scoped algebraic-batch lower bound

**Status: `SCOPED_APB_LOWER_BOUND; GENERAL_REPORT_T_OPEN`.** All mathematical,
implementation, and empirical statements in this report are
`[pcc:unverified]`. No PCC claim, ECDLP solve, supply census, performance
claim, or matched-rho comparison is made.

![Lane 3 evidence and model boundary](lane3.svg)

## 1. Result

The lane did **not** build the required general `Otilde(n+h)` reporter. It
produced three narrower results:

1. An exact explicit `Report_T` on the frozen signed-pair toy rectangle. It
   reports indexed points and signed labels, supports a common translated
   list, and charges every successful and failed predicate. Its `n_A*n_B`
   cost is explicitly not output-sensitive near-linear.
2. Exact translated target replay: one residual eight-label row and two held
   target rows, each checked against direct truth and public base-coordinate
   group arithmetic. The residual row also equals the existing frozen census
   restriction.
3. A constructive lower bound in the newly named **algebraic pair-predicate
   batch model APB(w)**: an exact deterministic adaptive reporter needs at
   least `ceil(n^2/w)` operations on a zero-hit transcript. The theorem and
   Lean proof cover arbitrary duplicate-permitting lists over a finite group
   with `2|T|+1 < |G|`; they do not cover cross-cell algebraic predicates,
   distinct-only lists, or the restricted `E2 x E2` rectangle.

The general Dickson question therefore remains open rather than being closed
by either the explicit implementation or the APB(w) bound.

## 2. Prior-art and primary-source boundary

The December 4 incidence report defines the required coordinate-only
`Report_T`, including signs, indices, translation, and the prohibition on root
enumeration and hidden quadratic work. It also separates a fast scalar
addition kernel from the Boolean Dickson filter and explicitly leaves the
oracle unresolved ([crypto report, pinned
`219d02ff`](https://github.com/isogeny-labs/crypto/blob/219d02ffee922fdd334e3108c55b52f02fbe9e0e/research/m61_dickson_m8_incidence_20261204/REPORT.md)).
The Prime31 problem record likewise distinguishes exact representations from
sublinear query algorithms and warns that explicit-state obstructions are not
general circuit lower bounds ([problem record, pinned
`bc84d917`](https://github.com/isogeny-labs/crypto/blob/bc84d917313e28a8f2a32d2d36426716b9db7982/problems/prime31-exact-pair-spectrum-query.md)).

A same-day two-selector SAT implementation is directly relevant prior work,
not something this lane repeated. Its exact QF_BV forms completed development
rungs but had complete-work slopes above two and both timed out on the untouched
`24 x 24`/50-hit holdout; its disposition is only
`KILL_REPORT_T_TWO_SELECTOR_REPRESENTATION`, not a SAT lower bound ([primary
SAT report, pinned
`dc1cea22`](https://github.com/isogeny-labs/crypto/blob/dc1cea2293f93f34cfd23e61e6c63ed88dba574a/research/prime_report_t_selector_sat_20261210/REPORT.md)).

Semaev's primary paper introduces summation polynomials and makes the index
calculus consequence conditional on finding bounded solutions; it does not
supply this reporter ([Semaev
2004/031](https://eprint.iacr.org/2004/031.pdf), reviewed PDF SHA-256
`1cab0ae675996cdba6393b1e369a22113fd2e74bcf1223595743dc140631c7d6`).
Petit--Kosters--Messeng use composed low-degree maps and low-degree systems,
while leaving meaningful complexity analysis and better dedicated algorithms
open ([PKM 2016](https://people.maths.ox.ac.uk/petit/files/16PKC_primeECDLP.pdf),
reviewed PDF SHA-256
`a53030a6cde720c354aebfb65b1eb01e07766ce2d26e543d77f2516c0a49ef5b`).
These sources motivate coordinate-specific algorithms but do not prove or
refute output-sensitive Boolean zero reporting. `[pcc:unverified]`

Finally, a general quadratic algebraic-decision-tree claim would be wrong.
Subquadratic decision trees exist for 3SUM when richer linear queries are
allowed ([Gold--Sharir](https://arxiv.org/html/1512.05279v2)), and polynomial
partitioning results depend on real sign tests and geometric structure not
available verbatim over a finite field ([Aronov--Ezra--Sharir](https://arxiv.org/html/2003.09533v3)).
The lower bound below is therefore deliberately query-model-specific.

## 3. Exact explicit reporter and translated replay

### Frozen input and arithmetic

The public fixture is `E40: y^2=x^3-3x+40` over `F8191`, with 8024 group
points and `D_512`. The 18 base points, chunk rule, residual `(2228,404)`, and
held coordinate target `(2823,3685)` are pinned in `inputs.json` (SHA-256
`dfba0e416f790338e2c98c916469aac94b7c60cdfd124b2a19efba1ea4a74dfc`).
There is no PRNG. The seed manifest records deterministic enumeration only.
The existing census is decompressed solely for expected-row replay and has
SHA-256 `8aaa84d1abc6d8082348c9a62902377468d95e01661f1e0560af022b3d214cd1`;
no new supply census is run.

The Rust implementation uses complete affine addition, including identity,
inverse, doubling, and rational 2-torsion cases. `report_explicit(A,B)` scans
row-major, evaluates `D_512(x(A_i+B_j))` on every cell, and returns each hit's
two indices, full point, and merged signed labels. It never enumerates the
Dickson roots as a reporting mechanism; the deterministic curve/filter
enumeration is only a toy correctness and model-certificate control.

### Measured correctness receipt

All counts in this table are from `evidence.json` and its bitwise-identical
replay, SHA-256
`ae7c4ca4d417ed607dfd5b1dcf1732386431d08142d8f201abcefac0d73181b8`
`[pcc:unverified]`.

| Control | Cells charged | Hits / output | Independent comparison |
| --- | ---: | ---: | --- |
| First signed-pair `Report_T` | 576 | 50 hits, 50 distinct points | Frozen prior expectation: 50 |
| Residual translated call | 256 | 18 translated hits; 1 intersection/row | Direct 12,800-cell control; frozen census restriction: 1 row |
| Held-target translated call | 256 | 17 translated hits; 2 intersections/rows | Direct 12,800-cell control: 2 rows |
| APB model, `n=2` | all query masks | 32 certificates | Zero-hit, unique-hit, and transcript checks |
| APB model, `n=3` | all query masks | 2304 certificates | Zero-hit, unique-hit, and transcript checks |

The residual row is

```text
3:-1,4:-1,5:-1,6:-1,7:+1,14:-1,15:+1,16:-1
```

and the first held-target row is

```text
2:+1,3:-1,4:+1,5:-1,10:+1,11:+1,15:-1,16:-1
```

Every emitted intersection has eight distinct signed column labels. For a
translated hit `g`, the implementation reconstructs the second four-sum
`S=Q-g.point`, checks `g.row=S`, checks `f.point+S=Q`, merges disjoint labels,
and replays the eight-label sum to `Q`. Thus the translated interface supports
target descent **functionally on this toy fixture**, but its 256 predicate
cells per target plus intersection and replay work do not meet the requested
near-linear cost bound.

Mutation controls reject a dropped output row, changed sign, changed column
index, overlapping support, false empty output, a wrong designated APB hit,
and a missing APB hit. `DEVIATIONS.md` preserves an initial incorrect
non-frozen filter-cardinality guess and a vacuous wrong-index assertion found
in review; the final panel uses the corrected source and was rerun bitwise.

## 4. APB(w) lower bound

### Model

An APB(w) oracle stores two length-`n` lists over a finite additive group `G`
and a fixed nonempty target set `T`. One operation names at most `w` cells and
returns the bits `A_i+B_j in T`. Outside the oracle, an algorithm performs only
index arithmetic and output bookkeeping. It cannot inspect coordinates or
evaluate a cross-cell resultant, product, FFT, SAT formula, or other algebraic
predicate. Lists may contain repeated group elements. Translation and
negation do not supply extra membership information. Algorithms are
deterministic and adaptive.

### Constructive theorem

Let `K=|T|` and suppose `2K+1<|G|`. For every proper query set `Q` and omitted
cell `c=(i*,j*)`, there are two list pairs with nonidentity entries such that
one has no hits, the other has exactly hit `c`, and both answer `false` on
every cell of `Q`.

**Proof.** Choose `t in T`. Choose

- `a* notin {0,t}` (an excluded set of size at most 2);
- nonzero `a` with `t+a-a* notin T` (size at most `K+1`, using the image
  `tau mapsto tau-t+a*`);
- nonzero `b` with `a*+b notin T` and `a+b notin T` (size at most `2K+1`,
  using the images `tau mapsto tau-a*` and `tau mapsto tau-a`).

Because `T` is nonempty, `K>=1`, so `2K+1<|G|` makes all three excluded sets
proper. For the one-hit instance set `A_i*=a*`, every other `A_i=a`,
`B_j*=t-a*`, and every other `B_j=b`. The designated sum is `t`. Every other
sum in column `j*` is `t+a-a*`; every other sum is `a*+b` or `a+b`, all outside
`T`. Replacing only `B_j*` by `b` makes every sum `a*+b` or `a+b`, giving the
zero-hit instance. Both instances therefore return the same negative answers
on `Q`, while their complete outputs differ at the omitted cell. ∎

Run an exact reporter on the zero-hit transcript. If fewer than `n^2` cells
have been covered, choose an omitted `c`; the constructed one-hit instance has
the same transcript but requires `c` in its output. Hence every cell must be
covered. Width `w` covers at most `w` cells per operation, proving the
`ceil(n^2/w)` lower bound. In particular, polylogarithmic-width batches need
`Omega-tilde(n^2)` operations even when `h=0`.

For the actual toy group, `|T_512|=548`, so `2*548+1=1097<8024`; the theorem
applies. The 2336 exhaustive certificates instantiate the construction on
every frozen query mask and omitted cell at `n=2,3`.

### Scope that must not be inflated

This is not a lower bound for arbitrary algebraic circuits, cross-cell
resultants or products, SAT/SMT, distinct-only lists, or the structured
`E2 x E2` rectangle. Repetition of list elements is essential to the small
excluded-set construction. The global Boolean support-rank bound in the
December 4 report is a different result and also does not settle this
rectangle. The APB theorem answers the requested model-limitation question;
it does not prove that the actual Dickson reporter is impossible.
`[pcc:unverified]`

## 5. Lean proof map

`Lane3APB.lean` is a complete self-contained Lean 4 formalization of the
finite-group construction and query indistinguishability. No new theorem is
left merely as a handwritten claim except the standard adversary-wrapper
sentence that converts proper-query indistinguishability into the batch count.

| Mathematical component | Lean declaration | Status |
| --- | --- | --- |
| Excluded-set cardinality and parameter existence | `Lane3APB.exists_template_parameters` | Built; standard axioms only |
| Exact zero-hit and unique-hit templates | `Lane3APB.template_zero_and_single` | Built; standard axioms only |
| Proper-query indistinguishability and nonidentity entries | `Lane3APB.exists_zero_one_indistinguishable` | Built; standard axioms only |
| `ceil(n^2/w)` adversary wrapper | Combinatorial premise is the previous declaration; wrapper written in §4 | No separate Lean algorithm type |

The build command is recorded in `lean4_receipt.json`. Toolchain:
`leanprover/lean4:v4.35.0`; crypto-lean revision
`d3eb3b2a661637f7ee708cb247935cafb0fb10e6`; lake manifest SHA-256
`0698b3bab96df3923ba118299043185eefda83072820c13bfe1e6035b9efbb75`.
`#print axioms` reports exactly `[propext, Classical.choice, Quot.sound]` for
all three declarations. A source scan finds no `sorry`, `admit`, `sorryAx`,
`native_decide`, or custom research axiom. `lean4checker` is unavailable, so
no fresh-checker pass is asserted.

## 6. Reproduction and evidence

From this lane directory:

```sh
cargo clippy --offline --all-targets -- -D warnings
cargo test --offline --release
cargo run --offline --release -- inputs.json /tmp/opencode/lane3-census.json evidence.json
cargo run --offline --release -- inputs.json /tmp/opencode/lane3-census.json evidence.replay.json
cmp -s evidence.json evidence.replay.json
```

The Lean command and dependency pins are in `lean4_receipt.json`. Rust
1.100.1 and Cargo 1.100.1 ran on Linux x86-64. This is deterministic local
correctness work, not a benchmark and not an isolation-tier measurement.
`validation.json` records commands and hashes. `evidence.json` and
`evidence.replay.json` are bitwise identical; the replay is a repeatability
check, not an independent sample.

Artifact hashes:

- Rust source:
  `d1c1f6e0298a8de3b22564631d1b9213207551db97782906386095dd978f38a1`.
- Cargo lock:
  `0ef1475f9017ea6bcbb89b5db3aa26bb39e840bbed99195aeee61a3a109c2e0a`.
- Lean source:
  `4fede27d4cb2ccd0cd7e7e2def9c811ed194dee218ed11a71a24a433deb2b4bf`.
- Evidence and replay:
  `ae7c4ca4d417ed607dfd5b1dcf1732386431d08142d8f201abcefac0d73181b8`.

## 7. Sources checked

Research-kb catalog revision `d47bbc4827ae4884b5df841f6110b2f2` was queried
before mechanism selection with positive and negative forms, including
`Dickson incidence output sensitive reporting`, `Boolean zero set Report_T
support selector`, `Dickson translated lists signed pairs`, `Dickson reporter
lower bound impossibility`, `Cartesian product polynomial zero reporting`,
`output sensitive polynomial zero set grid`, and `3SUM indexing algebraic
batch lower bound`. A miss was not treated as proof of absence.

Best internal hits read:

- `source:39b7781121542114934ec23bf61424b9`,
  `crypto-autoresearcher:knowledge/techniques/KN-TECH-010.md`: counting bounds
  are not an output-sensitive reporter.
- `source:e24a04971e52c443377e85cbc399843a`,
  `crypto-autoresearcher:experiments/EXP-INC-001/analysis.md`: a bounded
  finite-field incidence candidate did not avoid quadratic candidate tests.
- `source:703208c6bf5a5d11e00b1310f71bf07f`,
  `crypto-autoresearcher:knowledge/leads/ecdlp/ic-prime/LEAD-ICP-algebraic-membership-factor-base.yaml`:
  the conditional model inequality is not an unconditional lower bound.
- `source:0ff330d6d25e88073404444b4ef3c95a`,
  `crypto-autoresearcher:knowledge/findings/KN-FIND-b7e091.md`: generic-group
  simulability is a different barrier from coordinate-specific reporting.

Primary local files read in full or in their relevant complete sections are
linked in §2. The recent two-selector SAT artifacts were read from their
producer checkout at the pinned commit above.

## 8. Next discriminating action

Do not run another supply census. The next candidate must be a **cross-cell**
algebraic batch: for example, a resultant/product-tree miss certificate with
recoverable child selectors on the actual signed-pair rectangle and its
translated lists. Freeze a growing toy prefix panel and require exact empty
and planted outputs, eight-label replay, and fully charged `o(n^2)` work;
otherwise strengthen the lower bound to a named cross-cell or structured-list
model. APB(w) cannot decide that candidate, and another pointwise or SAT-only
rerun would not address the remaining gap.
