---
title: "Shared factor-base membership with CDCL(T)"
date: "2026-12-13"
---

# What changed when we counted verification?

At $B=192$, the selected schedule used **8.7% fewer online field operations**
than direct enumeration on unsatisfiable targets. Checking its proofs brought
the ratio to **3.65 times** the direct baseline. Planted targets cost more
even before verification. Neither class met the preregistered growth threshold.
The decision remains **KILL_MEMBERSHIP_CDCLT**. Evidence [pcc:unverified].

![Membership test and decision](evidence-flow.pdf)

# What the experiment tested

For a target $R$ and one factor base of size $B$, the
[typed predicate](PROTOCOL.md) asks if three signed lifts satisfy

$$
P(i_0,s_0)+P(i_1,s_1)+P(i_2,s_2)=R,\qquad 0\le i_0<i_1<i_2<B.
$$

Two ripple comparators enforce strict order. At $B=192$, the Boolean encoding
used 95 variables and 230 ordering clauses. Listing every forbidden pair would
take 37,056 clauses. The [runner](../../crates/prime-field-m3-cdclt/src/bin/m3-membership-screen.rs)
tested each choice of the first pair and one schedule that tries all pairs.
The direct baseline used strict-pair $2+1$ enumeration.

All [48 tiny cases](results/tiny.json) on $y^2=x^3+3$ over $\mathbf F_7$
agreed across brute force, direct enumeration, filtered one-hot encoding and
all four compact schedules. Witness, proof and comparator mutations were
detected. All 120 development rows passed witness replay or proof checking.

# Which schedules passed?

We used three [paired replicates](SEEDS.json) per class at each of
$B=12,24,48,96,192$. Each slope is the median of the ten pairwise log-log
slopes through the five rung medians. These are descriptive estimates from a
small panel. A field operation counts one addition, multiplication or inversion
with equal weight. No timing or asymptotic claim follows.

| Schedule | Online planted | Online UNSAT | Worst decision slope | Worst slope with verification |
|:--|--:|--:|--:|--:|
| 12-0 | 2.263 | 2.080 | 2.251 | 2.237 |
| 01-2 | 1.729 | 2.331 | 2.302 | 2.374 |
| all-pairs | 1.659 | 2.341 | 2.312 | 2.370 |
| 02-1 | 1.695 | 2.439 | 2.399 | 2.343 |

The [original summary](results/development-summary.json) ranked schedules
using online plus verification work. The protocol specifies online work for
selection. Recomputing from the raw rows selects the same schedule, 12-0,
by the smallest worst-class slope. All four exceed 1.90 on UNSAT targets.

| 12-0 versus direct | Online operations | Online ratio | With verification |
|:--|--:|--:|--:|
| Planted, B96 | 209,581 / 29,670 | 7.064× | 7.006× |
| Planted, B192 | 1,043,341 / 782,591 | 1.333× | 1.333× |
| UNSAT, B96 | 428,653 / 474,325 | 0.904× | 3.389× |
| UNSAT, B192 | 1,741,933 / 1,907,244 | 0.913× | 3.653× |

The [decision correction](DECISION.md) preserves both wins online. Even
zero-cost proof checking would leave the two planted comparisons and the
growth tests below the required standard. The holdout at B384 and B768 and
the B1536 reserve stayed sealed.

# Scope and reproduction

The cold, 64- and 1,024-target entries are projections from medians. They
include setup and verification. [Target generation](../../crates/prime-field-m3-cdclt/src/curve.rs)
counts oracle calls for selecting misses but omits point sampling and planted
sums. Peak RSS and separate extraction costs are unavailable. No full
relation collection, linear algebra, or descent comparison follows.

Run **make check** in this directory to validate the [raw hashes](results/SHA256SUMS)
and recompute the [online](results/development-online.json) and
[verification-inclusive](results/development-audit.json) results with the
[jq audit](audit-development.jq). It checks pairing, class outcomes and
operation totals. Witness replay and proof verification took place in the
original Rust run. See [PR 2749](https://github.com/isogeny-labs/cryptanalysis/pull/2749)
for the implementation and [PR 1847](https://github.com/isogeny-labs/cryptanalysis/pull/1847)
for the disjoint-window predecessor.

This three-slot study leaves the separate eight-slot question open. The
[RR9 bridge](https://github.com/isogeny-labs/crypto/blob/98bb53095a/research/prime31_shared_coefficient_membership_20261118/results/rr9-git-only-20261129/RR9_F4_CAMPAIGN_REPORT.md)
uses common support. The
[weighted selector study](https://github.com/isogeny-labs/crypto/blob/98bb53095a/research/prime31_shared_coefficient_membership_20261118/results/git-only-20261129/SELECTOR_SAT_CAMPAIGN_REPORT.md)
recorded eight timeouts and one out-of-memory stop at B4. Neither supplies
evidence of equivalence between those predicates.

# Why changing pair order cannot remove quadratic work

This post hoc argument concerns UNSAT certificates from the current
[theory emitter](../../crates/prime-field-m3-cdclt/src/cdclt.rs). It does
not enter schedule selection. Assume a shared base of rational lifts, strict
index order, and a target with no signed decomposition. The
[initial clauses](../../crates/prime-field-m3-cdclt/src/selector.rs) admit
every ordered triple with arbitrary signs and consistent comparator wires.
The non-rational prefix test never fires. A pair with no completion produces
a clause whose falsification fixes both indices. A complete-model block
excludes even less and can be charged to its primary pair.

**Why the emitted pairs must cover every triple.** Suppose some increasing
triple avoids every emitted pair in the corresponding slots. Its Boolean
extension satisfies all initial clauses and every theory clause ever added.
Each reverse unit propagation step preserves that assignment because its
clause follows from the active database. Deletion also preserves it. The
[checker](../../crates/prime-field-m3-cdclt/src/proof.rs) could therefore
never verify the empty clause. This contradiction gives the cover hypothesis
used below. This link to the code is a written argument.

**Fixed slots.** For indices $0 \le i<j<k<B$, the possible left pairs are
$i<j<B-1$. Outside pairs map bijectively to those pairs by subtracting one
from $k$. Right pairs do the same by subtracting one from both entries.
Each exclusion covers just one such projection, so any fixed schedule needs
at least $(B-1)(B-2)/2$ emissions. Extra clauses or repeated pairs can only
increase that count.

**Adaptive slots.** Restrict attention to triples $(i,i+d,i+2d)$ for
$d\ge1$. Two values and their slot positions uniquely determine the
progression, so a pair exclusion can cover at most one of these triples.
Writing $m=\lfloor B/2\rfloor$, the number of progressions is

$$
\sum_{d=1}^{m}(B-2d)=m(B-m-1).
$$

| Base size | Fixed minimum | Adaptive minimum | 12-0 in each of three runs |
|--:|--:|--:|--:|
| 12 | 55 | 30 | 55 |
| 24 | 253 | 132 | 253 |
| 48 | 1,081 | 552 | 1,081 |
| 96 | 4,465 | 2,256 | 4,465 |
| 192 | 18,145 | 9,120 | 18,145 |

The [count check](pair-counts.jq) covers all 60 UNSAT rows.
[PairCover.lean](PairCover.lean) proves the two bounds as **fixed** and
**adaptive** from the cover hypothesis. Run **python3 check_pair_cover.py**
with Lean 4.34.1 to rebuild and replay the module. The bounds concern clause
emissions. They leave open other theory rules, planted targets, general SAT
proof systems and the eight-slot predicate.
