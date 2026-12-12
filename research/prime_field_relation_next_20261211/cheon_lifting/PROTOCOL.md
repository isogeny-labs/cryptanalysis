# Frozen protocol: Cheon/two-torsion prescribed lifts on a fixed source base

Study id: `CHEON-H-XEDN-4A5B50-FIXEDBASE-20261211`. Frozen 2026-12-11 before
implementation outcomes or relation rows. Toy/public mathematics only. Every
result is producer-side `[pcc:unverified]`; no PCC claim, asymptotic rate,
wall-time speedup or deployed-target experiment is permitted.

## 1. Question and corpus boundary

Does the Cheon prescribed-lift family generate an unplanted exact rational
dependency whose reduction adds source-group rank beyond every direct line,
conic and cubic alias, and can the same mechanism recover arbitrary targets
from coordinates alone at a lower charged cost than direct enumeration?

This is a successor in the H-XEDN-4a5b50 family, not another lane-9a
`5077.a1` subset panel. The source curve is

```
E0: y^2 = x (x^2 - x + 16),   A0=-1, B0=16.
```

The original H-XEDN-4a5b50 statement names a separate frozen 32-pair corpus.
Its current remote blobs are unavailable as plaintext in this environment.
The corpus below is therefore a new, fully specified successor corpus. A zero
here does not falsify the original corpus and is never reported as doing so.

## 2. Fixed source fields, generator and base

Development primes are 31 and 43. Untouched held-out primes are 59 and 83.
For each prime independently:

1. Enumerate affine `E0(F_p)` points in increasing `(x,y)` order.
2. Use the exact integral change `X=9x-3, Y=27y` to
   `E0': Y^2=X^3+1269X+3834`. The existing Rust `Ec` arithmetic operates on
   this short model. Count the curve with the existing exact small-curve
   counter and determine point orders by repeated `Ec::add`.
3. Let `r` be the largest prime occurring as a point order. Choose as `G` the
   lexicographically first original-model point of order `r`. Under the
   pre-outcome A1 amendment the floor is `r>=2`; p=31 is retained as an
   explicit degenerate order-2 control, not dropped or replaced. Its empty
   pair panel is vacuous and is not evidence of relation absence.
4. The fixed base is `[G,2G,...,kG]`, `k=min(6,r-1)`, in that order. Its
   public coefficients `1,...,k` are known. No target-dependent or
   outcome-dependent base change is allowed.

Every base point is reduced from the prescribed global point constructed
below. The source scalar modulus is `r`, never the coordinate prime `p`.

## 3. Exhaustive Cheon sign-arm lift

For a source point `(x,y)`, sign `sigma` in `{+1,-1}` and representative
`t`, require `sigma*t^2 = x (mod p)`, `1<=t<=64`. Retain the first four
representatives in increasing `t`; an arm with no representative remains an
empty/eligibility row. Set `w0 = y/t (mod p)` in `0..p-1` and enumerate
`w=w0+p*j` for every integer `j` in `[-8,8]`. The lifted point is
`(sigma*t^2,t*w)`. Apply the same rule independently to the second point with
`tau,u,z`.

For source coefficients `A0=-1,B0=16`, define the exact integers

```
U = (w^2 - sigma*t^4 - A0*t^2 - sigma*B0)/p,
V = (z^2 - tau*u^4 - A0*u^2 - tau*B0)/p,
det = tau*t^2 - sigma*u^2.
```

The construction requires `p` to divide both numerators and `det != 0`.
When

```
a_num = tau*U - sigma*V,
b_num = t^2*V - u^2*U
```

are both divisible by `det`, set `a_lift=a_num/det`, `b_lift=b_num/det` and

```
A = A0+p*a_lift,  B = B0+p*b_lift,
E: Y^2=X(X^2+A X+B).
```

Then both constructed points are on `E` and have their prescribed residues.
Reject `B(A^2-4B)=0` as singular. Good reduction at `p` follows from the
unchanged nonsingular source residue and is also checked explicitly.

For every cell, exhaust every unordered fixed-base pair `i<j`, the sign arms
in the order `(+,+),(+,-),(-,+),(-,-)`, every ordered representative pair,
and every `(j,k)` in increasing lexicographic order. No cells are sampled or
discarded because of an outcome. Retain aggregate counts for empty arms,
zero denominators, nonintegral cells, singular curves, torsion rejection and
accepted candidates.

## 4. Exact rational dependency and non-torsion controls

On every integral nonsingular candidate, use exact rational affine
Weierstrass arithmetic. Certify both points non-torsion by checking that they
are nonidentity and that `[n]P` is nonidentity for every possible rational
torsion order `n` in `{2,...,10,12}` (Mazur's finite list). This is a
non-torsion certificate, not a rank or saturation computation.

Enumerate canonical primitive pairs `a=1..8`, `b=-8..8` with `b != 0` and
`gcd(a,|b|)=1`. Test `aP+bQ+T=O`, where `T` ranges over the identity and the
complete rational 2-torsion list: `(0,0)` plus the other two roots when
`A^2-4B` is an integer square. An **exact** dependency has `T=O`; a nonzero
`T` row is labelled as a 2-torsion shift. No other torsion-shift completeness
is claimed. Every accepted tuple is replayed by exact rational group law.
Changing `a` to `a+1` in the first dependency must fail. All global points
are unplanted: no relation is used to construct a candidate.

## 5. Exact source replay and degree-through-three aliases

For a dependency between fixed-base positions `i,j`, expand `(a,b)` to a row
on the full fixed base. Replay `aP_i+bP_j` with the existing finite-field
`Ec::{mul,add,neg}` implementation and independently check
`a*i+b*j=0 (mod r)` from the public fixed-base coefficients. A nonzero
2-torsion shift is not silently treated as a free relation: on this odd-order
subgroup it is accepted only if the actual source replay is identity.
Changing one source ordinate by `+1` must fail the on-curve test.

The geometric universe is the fixed base plus infinity. Work over `F_r` and
insert rows into the existing prime-modulus `RelationSystem`:

- **Lines:** every three-multiset with source sum infinity.
- **Conics:** every six-multiset with source sum infinity, starting from the
  line system.
- **Degree three:** every nine-multiset with source sum infinity, starting
  from the line/conic system.

Multiplicities, reducible curves and infinity are included. A lifted row is
non-alias only if it increases the degree-through-three rank. Report rank
beyond line/conic and beyond degree three separately. Zero on this finite
panel is a bounded negative, not an impossibility theorem.

## 6. Coordinate-only arbitrary-target interface

The public solver entry point accepts only `(p,G_x,G_y,Q_x,Q_y)` plus the
frozen algorithm configuration. It receives no fixture scalar, global lift,
dependency, endomorphism or target log. It computes `r=ord(G)` from public
point arithmetic, constructs the same fixed base from `G`, and searches pairs
`(Q,P_i)` with the frozen lift rule. A relation `aQ+bP_i=O` gives
`a*d+b*i=0 (mod r)`; when `a` is invertible, the candidate is
`-b*i/a (mod r)`. Return it only after the coordinate-only check
`[candidate]G=Q`.

The outer evaluator, separately from the solver, forms `Q=[d]G` for every
`d=1,...,r-1` in increasing order and compares any returned value with `d`.
Every failure is retained. The solver may stop at its first coordinate-checked relation
for that target; its attempted work is charged. This is an exhaustive finite
control, not a cryptographic-scale arbitrary-target algorithm.

## 7. Direct-cost control and promotion

The direct alternative exhausts the same fixed-base line and conic
multisets. Its charged cost is one `Ec::add` for every point after the first
in each multiset plus one `RelationSystem::insert` for every nonzero zero-sum
row. Degree-three classification is evaluation overhead and is excluded from
both production totals.

The lift charged-API total includes all generator/order/base setup `Ec`
operations, every sign-residue probe and representative inversion, every
ordinate candidate cell (including nonintegral, singular and torsion
rejections), every exact rational scalar multiplication/addition used for
non-torsion and dependency checks, every source replay operation and every
source-rank insertion. Alias classification is excluded from both arms.
These are deterministic API operations, not field-operation counts or wall
time. No benchmark is run and no timing tier is claimed.

For each cell report raw totals and the exact cross-multiplied comparison of
`lift_cost/non_alias_rank` with `direct_cost/direct_rank`; it is undefined
when non-alias rank is zero. **Promotion requires all of the following:**

1. every global/source replay and mutation control passes;
2. every held-out cell has at least one independent non-alias source row;
3. on every held-out cell, lift total is strictly below direct total and lift
   cost per independent non-alias row is strictly below direct cost per
   independent line/conic row;
4. the coordinate-only interface recovers and coordinate-checks every nonzero target
   on every held-out cell.

Otherwise `held_out_promotion=false`. A development-only positive is
exploratory. Any crash, timeout, incomplete enumeration or invalid control is
inconclusive/failed infrastructure, never a mathematical zero.

## 8. Predictions, resources and replay

The separately frozen `PREDICTIONS.json` predicts nonsingular two-non-torsion
lifts but zero held-out non-alias rank, incomplete held-out target coverage,
and no uniform direct-cost win. H-XEDN-4a5b50's original positive conjecture
is the mechanism under test, not an assumed outcome.

Use one local CPU process, no GPU/cloud, at most 10 minutes per build or
execution and 1 GiB memory. The implementation is Rust in
`suite/src/cryptanalysis/cheon_lift.rs`, driven by this directory's
`replay.rs`. Run the complete panel twice and require byte-identical pretty
JSON. This is repeatability, not independent replication. Retain
`results.json`, `results-replay.json`, compact `summary.json`, environment
and source/binary hashes, `REPORT.md`, `diagram.svg` and `REPORT.pdf`, plus
`research_notes/prime_field_relation_next_20261211/cheon_lifting.md`.
