# Prime-field PDP membership CDCL(T) protocol

Status: preregistered; no membership-screen outcomes opened.

Study ID: `prime-pdp-cdclt-membership-20261213`

PR: [#2749](https://github.com/isogeny-labs/cryptanalysis/pull/2749)

Evidence standing: `[pcc:unverified]`. This is a toy/public synthetic
prime-field diagnostic. It is not an ECDLP break or a production-key attack.

## Question and prior

Lead 2B ([#1845](https://github.com/isogeny-labs/cryptanalysis/pull/1845),
[#1847](https://github.com/isogeny-labs/cryptanalysis/pull/1847)) showed that a
compact native `F_p` CDCL(T) solver avoids the one-hot representation blow-up
on three **disjoint** windows, but its UNSAT work approached the projected
two-window enumeration frontier. The remaining SAT-family question is whether
the exact point-decomposition predicate with three slots ranging over one
factor base exposes reusable membership and ordering structure that changes
that scaling.

The null hypothesis is that native CDCL(T) still enumerates a quadratic pair
frontier. The alternative is a held-out, end-to-end counted-work exponent
strictly below that frontier after witness extraction and independent proof
checking are charged.

## Frozen exact predicate and typed IR

For an odd-prime-order short-Weierstrass curve `E/F_p`, target `R`, and sorted
factor base `F = (x_0, ..., x_{B-1})` of distinct rational non-2-torsion
abscissae, decide whether

```text
P(i0,s0) + P(i1,s1) + P(i2,s2) = R,
0 <= i0 < i1 < i2 < B,
s0,s1,s2 in {0,1}.
```

`P(i,s)` is the canonical square-root lift of `x_i`, negated iff `s=1`.
Strict index order makes the three membership disjunctions an exact canonical
set relation and excludes repeated columns. The solver receives only the
public curve, factor base, target, and target class. It never receives planted
indices, signs, pair tables, or a half-table.

The canonical IR is `prime-field-m3-ir/v3` with
`support_semantics=shared-factor-base-strict-indices`. The legacy disjoint IR
remains byte-for-byte v2. All backends consume the same `M3Instance`.

## Candidate and exact competitors

The candidate uses three compact binary indices, three sign bits, and two
Tseitin ripple comparators for `i0 < i1 < i2`. Comparator size must be linear
in `ceil(log2 B)`; a quadratic table of forbidden index pairs is prohibited.
The existing chained-`S_3` native-field theory computes exact signed pair
completions and emits checked clauses.

Development automatically evaluates four mathematically equivalent pair
contraction schedules:

1. `01-2`: decode slots 0 and 1, solve slot 2;
2. `02-1`: decode slots 0 and 2, solve slot 1;
3. `12-0`: decode slots 1 and 2, solve slot 0;
4. `all-pairs`: try all three schedules in the fixed order above.

The development winner is selected by this immutable lexicographic score:
correctness, then the larger planted/UNSAT Theil-Sen exponent of online field
operations, then median online-field-operation ratio to the direct oracle,
then decisions, then the schedule name above. No held-out row participates.

Exact competitors and controls are:

- batched direct `2+1` enumeration over strict pairs, including witness output;
- independent plain-affine brute force on exhaustive tiny cells;
- the legacy disjoint-window Lead 2B tests, unchanged;
- independent SAT witness replay and streaming DRAT(T) UNSAT verification;
- structural comparison with the forbidden-pair ordering CNF (`Theta(B^2)`
  clauses) without running that inferior encoding.

No bit-blasted field-arithmetic result is treated as a relation oracle. Static
CNF is certification-only because prior bit-blast screens already lost to
native arithmetic.

## Frozen public inputs

The curve/window generator is the existing
`generate_rung_curve_and_windows(seed, s)`. Its three disjoint windows of
size `W=2^s` are merged, sorted, and frozen as one shared factor base of size
`B=3W`. Thus `p` remains approximately `B^3`, while the expected number of
strict signed decompositions remains constant order.

- exhaustive tiny: `E/F_7: y^2=x^3+3`, order 13, factor-base prefixes of
  `(1,2,3,4,5,6)` at `B=3,4,5,6`, every finite target;
- development rungs: `s=2,3,4,5,6` (`B=12,24,48,96,192`);
- sealed holdout rungs: `s=7,8` (`B=384,768`);
- reserve rung, opened only after both gates pass: `s=9` (`B=1536`).

Each non-tiny rung has paired replicate IDs `0,1,2` for `planted` and
`exact-unsat`. A planted target is sampled from three distinct indices, sorted
before signs are sampled. An exact-UNSAT target is accepted only after the
direct oracle returns zero models; target-generation oracle work is reported
separately and never credited to the candidate.

The complete seed contract is in `SEEDS.json`. Inputs are paired across all
schedules and the direct oracle. Holdout output must not be generated or read
until the development gate is written to `DECISION.md`.

## Correctness and mutation controls

Before a scaling verdict:

- exhaustive tiny projected model sets must agree among brute force, direct
  enumeration, compact CDCL(T), and the one-hot reference after strict-order
  filtering;
- every SAT witness must pass independent affine replay;
- every UNSAT transcript must pass the independent streaming checker;
- truncating or changing a transcript must be rejected;
- out-of-range index, duplicate index, reversed order, changed abscissa,
  flipped sign, and changed-target witness mutations must all be rejected;
- removing one comparator output unit must produce at least one unordered
  Boolean model and therefore be detected by replay;
- the legacy disjoint-window model counts and proof tests must remain exact.

Any correctness failure invalidates the candidate; it is not a performance
result.

## Frozen measurements and invariants

Every row records the IR hash, curve and target identity, `B`, field bit width,
primary and auxiliary variables, range/comparator clauses and gates,
serialized bytes, schedule, target class and replicate. Dynamic counters are
decisions, propagations, conflicts, restarts, theory calls/clauses, exact field
operation breakdown, proof events, verifier field operations, witness count,
and direct-oracle field operations. Fixed-width exact `u64` arithmetic means
there is no floating precision-growth degree of freedom. Run-level peak RSS is
diagnostic only and cannot decide the result.

All raw JSON/CSV artifacts must be deterministic, smaller than 64 KiB each,
and committed to Git. Per owner direction this study uses no S3. Consequently
it makes no wall-time benchmark claim and adds no `benchmarks/` row; the
primary evidence is deterministic counted work and exact model/proof parity.

## Development kill gate

Compute medians across the three paired replicates at each rung. Fit
Theil-Sen slopes of `log2(work)` against `log2(B)` separately for planted and
exact-UNSAT rows. The selected schedule advances only if all of the following
hold:

1. all correctness and mutation controls pass;
2. both online-field-operation slopes and both decision slopes are `< 1.90`;
3. at `B=96` and `B=192`, candidate online field operations, including SAT
   extraction or UNSAT proof production, are strictly below the direct oracle
   for both classes;
4. cold, 64-target, and 1,024-target accounting includes setup, verifier, and
   target-generation costs, with no hidden table or oracle input;
5. no measured counter has a missing or censored row.

Failure of any item closes this representation/schedule family with verdict
`KILL_MEMBERSHIP_CDCLT`. Passing opens only the frozen holdout.

## Holdout and promotion gate

The development winner is run unchanged at `s=7,8`. It advances to the reserve
rung only if every correctness control still passes, both class ratios to the
direct oracle are non-increasing from `B=384` to `B=768`, and the two-point
class exponents remain `< 1.90`. The reserve rung must satisfy the same tests.

Only then may this code replace the oracle in a complete relation-collection,
linear-algebra, and descent cost model. A successful predicate screen alone
does not establish an index-calculus speedup, and no B31/private target is in
scope.

## Execution order

1. Commit and push this protocol and seed manifest.
2. Implement the v3 semantic mode, comparator, schedules, direct oracle, and
   independent checks; run unit tests only.
3. Fill `.resume/RESUME.md`, push a Git-transport checkpoint, and pass the
   checkpoint gate.
4. Run exhaustive tiny and mutation controls.
5. Run development once; write the immutable decision.
6. Open holdout only on a development pass; otherwise preserve the negative.
7. Produce the source-linked report, editable evidence diagram, inspected PDF,
   and scoped final verdict.

