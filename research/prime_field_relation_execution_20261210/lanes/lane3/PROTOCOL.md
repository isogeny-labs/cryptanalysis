# Frozen lane 3 protocol: `Report_T`, translation replay, and a scoped batch lower bound

Frozen before candidate source or experiment execution on 2026-12-10.
Base: `0ec8a6ce0`. Branch: `research/prime-field-relation-lane-3-20261210`.
All scientific statements and checks are `[pcc:unverified]`; no PCC claim is
requested or created.

## 1. Required question and unchanged acceptance boundary

The desired primitive accepts arbitrary coordinate lists `A,B`, including a
common target-dependent translation of one list, and returns every indexed
signed pair with `A_i+B_j in T_K` in `Otilde(n+h)` fully charged work. It may
not enumerate Dickson roots, scan failed predicates, or hide quadratic setup.
The lane either supplies that primitive or a precisely limited lower bound. A
correct explicit scan is a correctness control, **not** the requested
near-linear reporter and not a supply census.

The three questions are:

1. Does the structured addition law or Boolean zero set yield exact
   output-sensitive reporting on the signed-pair rectangle?
2. Does the same interface support translated target descent with exact
   eight-label replay?
3. If the implementation does not meet the cost bound, what exact model is
   closed, and what remains open?

A positive cost result requires a proof and operation receipt covering list
reads, additions/negations, all successful and failed predicates, index and
intersection work, output, and replay. No wall-time or ECDLP speedup claim is
in scope. `[pcc:unverified]`

## 2. Frozen inputs and randomness

- `inputs.json`, SHA-256
  `dfba0e416f790338e2c98c916469aac94b7c60cdfd124b2a19efba1ea4a74dfc`.
- `seed_manifest.json`, SHA-256
  `6ac05bf01ebead2aef5082383768caac9f43b5e452c30a65946641e6dbbdc3f6`.
- Public toy curve `E40/F8191`, `D_512`, the 18 public base coordinates, the
  fixed residual `(2228,404)`, and held coordinate target `(2823,3685)` are
  immutable. The base and targets are replayed from the prior public study;
  no scalar logarithm is used.
- There is no PRNG, random target, resampling, worker-dependent stream, or
  performance replicate. Query masks and point choices are completely
  enumerated in the recorded order.
- The existing compressed census is used only as a frozen expected-row
  reference. Before the Rust run, `gzip -dc` produces a temporary JSON file;
  the runner verifies its decompressed SHA-256 and row count. `[pcc:unverified]` No new relation
  or supply census is run.

## 3. Exact explicit reporter and translated replay control

Implement in Rust, with no Sage/Python arithmetic:

1. Enumerate the curve and filter deterministically from `inputs.json`.
2. Reconstruct the four signed pair lists with sizes `(24,24,16,16)` and full
   `(column,sign)` labels. Use complete affine arithmetic, including inverse,
   doubling, identity, and rational 2-torsion cases.
3. `report_explicit(A,B)` evaluates every cell in row-major order and returns
   `(i,j,A_i,B_j,A_i+B_j)` for every finite Dickson hit. Charge every cell,
   including misses. Apply it to the first pair lists: exactly 576 cells and
   the prior frozen expectation of 50 hits.
4. For each target `Q`, form `C_i=Q-C2_i` and `D_j=-D2_j`, charge all 32
   target-dependent additions/negations, and call the same reporter on
   `(C,D)`: exactly 256 cells per target. Intersect the first-filter hits `F`
   with translated hits `G_Q` by full elliptic point, merge their labels,
   reject overlapping column supports, and replay every eight-label sum to
   `Q` using only public base coordinates.
5. Compare the complete occurrence and canonical row sets against direct
   `F x second-four-sum` enumeration (50 times 256 cells if the frozen first
   count holds). Compare the residual rows with the existing census's
   eight-chunk restriction. The held target is compared only with direct
   truth; no hit count is preselected.
6. Mutation controls must reject a dropped reported cell, a changed witness
   sign or index, an overlapping-support witness, and a false final empty
   result. Record all counts; do not print a supply histogram.

The expected explicit cost is quadratic in list length. It cannot be promoted
as `Otilde(n+h)` regardless of the observed hit count.

## 4. Named algebraic pair-predicate batch model

**APB(w), algebraic pair-predicate batch of width `w`.** The oracle stores two
lists over a finite additive group and a fixed nonempty target set `T`. One
charged operation names at most `w` cells `(i,j)` and returns their membership
bits for `A_i+B_j in T`. Outside the oracle, the algorithm may perform only
index arithmetic and output bookkeeping; it cannot inspect coordinates,
evaluate a resultant/product/FFT, or combine several cells into another
algebraic predicate. Lists are arbitrary and may contain repeated group
elements. Translation and negation change the stored lists but do not provide
any additional membership information. Deterministic adaptive algorithms are
in scope.

### Constructive indistinguishability obligation

For `K=|T|`, assume `2K+1 < |G|`. For every proper query set `Q` and omitted
cell `c=(i*,j*)`, construct two list pairs with nonidentity entries such that:

- one has zero hits;
- the other has exactly the single hit `c`;
- both return `false` on every cell in `Q`.

Construction: choose `t in T`; choose `a* notin {0,t}`; choose nonzero `a`
with `t+a-a* notin T`; choose nonzero `b` with `a*+b notin T` and
`a+b notin T`. The excluded-set cardinalities are at most `2`, `K+1`, and
`2K+1`, respectively, so the assumed group size suffices. Set
`A_i*=a*`, every other `A_i=a`, `B_j*=t-a*`, and every other `B_j=b` for the
one-hit instance. Replace only `B_j*` by `b` for the zero-hit instance. The
three nonmembership conditions prove every other cell negative. `[pcc:unverified]`

Consequently an exact APB(w) reporter must cover all `n^2` cells on the
zero-hit transcript, requiring at least `ceil(n^2/w)` operations. For
`w=polylog(n)` this is `Omega-tilde(n^2)`, even when `h=0`. This applies to
arbitrary duplicate-permitting lists, including a Dickson `T` on a
sufficiently large elliptic group. It does **not** bound cross-cell algebraic
batches, SAT/resultant methods, distinct-only lists, or the restricted
`E2 x E2` rectangle.

### Executable model controls

On the actual `E40/F8191` group and `T_512`, exhaust every query mask and
omitted cell for `n=2` and `n=3`. The frozen counts are respectively 32 and
2304 zero/one-instance certificates. For each certificate, independently
check all three properties above and nonidentity list entries. Mutating the
designated hit cell or one nonmembership condition must be rejected.

## 5. Lean proof map obligation

Create a self-contained Lean 4 module under this lane. Formalize the finite
group choice lemma, the zero/one list templates, their exact hit sets, and
indistinguishability on every proper query set. Build it with the pinned
`crypto-lean` toolchain and dependencies, without modifying that checkout.
Run `#print axioms` on every exported theorem and reject `sorry`, `admit`,
`sorryAx`, custom research axioms, or native-decide bypasses. If any part is
unfinished, preserve the written proof and label the formalization partial
with the exact missing obligation.

## 6. Predictions, stop rules, and artifacts

`PREDICTIONS.md` is part of this frozen protocol. Correctness failure is a
negative implementation result, not a mathematical impossibility proof. A
timeout or missing dependency is inconclusive. Do not rerun an unchanged
failed case, enlarge the panel, select favorable targets, or substitute a
supply census.

Planned artifacts in this lane: Rust source and lockfile, compact JSON
receipt, Lean source/build receipt, `REPORT.md`, editable `lane3.svg`, and a
combined `REPORT.pdf` containing the report and visual. Research notes go to
`research_notes/prime_field_relation_execution_20261210/lane3.md`. No benchmark,
performance tier, PCC claim, paid cloud job, `docs/ACTIVE.md` edit, PR, or
branch push is authorized. The required checkpoint transport is separate
from branch publication.
