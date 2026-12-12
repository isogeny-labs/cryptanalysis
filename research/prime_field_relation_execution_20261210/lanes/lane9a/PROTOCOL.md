# Lane 9a frozen protocol v2: natural rank-three Xedni relation harvest

Study id: `LANE9A-XEDNI-RANK3-20261210`. Version 2 is frozen under amendment A3
before any relation outcome rows. Toy/public mathematics only. No PCC claim,
arbitrary-target selector, natural-frequency extrapolation, wall-time speedup or
paid compute is permitted. All results are producer-side `[pcc:unverified]`.

## Question and scope

Does a natural sampler of points on a global plane cubic of Mordell--Weil rank
at least three yield exact source-group relations outside the span of line,
conic and higher-cubic aliases? If so, are those relations cheaper than direct
mod-`p` line/conic enumeration on the same fixed source factor base, and does
the result hold on untouched primes and bases?

The global lift is LMFDB `5077.a1`, rank three, in its published simplified
model

```
Y^2 = X^3 - 112 X + 400.
```

The map from the minimal model `y^2+y=x^3-7x+6` is `X=4x`, `Y=8y+4`.
The 14 public points are the images of the published integral points with
`|x|,|y| <= 3`; indices 0, 1 and 2 are the three displayed Mordell--Weil
generators. Coordinates and coefficient order are frozen in `input.json`.
This is a supplied global curve with a **natural point-subset sampler**, not a
new arbitrary-target lift selector.

## Fixed source bases and held-out cells

The source factor base in a cell is the reduction of its frozen list of global
point indices. Every emitted relation is expanded to that fixed base before
verification and rank accounting.

- **Development:** scan primes increasingly in 1000..1999 and select the first
  two valid primes. Evaluate only `dev14 = [0,1,2,3,4,5,6,7,8,9,10,11,12,13]`.
- **Held out:** scan primes increasingly in 2000..5000 and select the first two
  valid primes. On each, evaluate both untouched bases:
  - `heldout10 = [0,1,2,3,5,7,9,10,12,13]`;
  - `heldout12 = [0,1,2,4,5,6,8,9,10,11,12,13]`.

A valid prime has a nonsingular reduction, prime `ord(G) > 256` for reduced
global point 0, all 14 public points reducing on-curve and lying in `<G>`, and
pairwise-distinct reductions. The whole curve order and cofactor are recorded;
the whole curve need not have prime order. The existing Rust point counter,
exact sequential subgroup replay and deterministic Miller--Rabin test decide
validity. Every candidate
through the selected fields is retained. There is no reroll or post-outcome
substitution. Development and held-out cells run in that order with identical
extractor limits and two lifts per cell.

## Frozen natural-lift sampler

For each base and lift index `j in {0,1}`, derive a 32-byte child seed as

```
SHA256("0x4c414e4539414445|LANE9A-XEDNI-RANK3-20261210|natural-subset-v1|" + base_id + "|" + j).
```

The stream is shared across primes so that compatible cells use the same global
point indices. Initialize `rand_chacha::ChaCha8Rng` (`rand_chacha` 0.3.1,
`rand` 0.8.5, `sha2` 0.10.9) directly from those bytes. Shuffle the base indices,
take the first `min(9, base_size)`, sort them for the canonical selected set,
then draw `first` uniformly in `0..r` and `second` uniformly in `0..(r-1)`,
incrementing `second` by one when `second >= first`, for the chord-origin pair. All cells and all sampled lifts are materialized before any relation
extraction. The complete seeds, selected indices and origin pairs are retained.
A repeated seed is only a cross-prime pairing/replay check, not an independent
sample.

For each sampled lift, run the existing Rust
`find_relations_modular_kernel_lll` with 8 auxiliary primes, coefficient bound
256 and at most 128 exact rational checks. Replay every origin-local relation
with the exact rational chord group and every transported fixed-flex relation
with the infinity-flex group. Any mismatch invalidates the cell.

## Exact source-row verification

Let `G` be reduced global point 0 and `Q` reduced global point 1; both are in
 every frozen base and enter only by coordinates. Since the source group has
prime order `q=ord(G)` and `G` is nonidentity, one pass through its multiples
certifies each base point's logarithm to `G`. These public toy logs are computed after
relation extraction solely for replay; they are not selector inputs and reveal
no secret challenge scalar.

Expand each fixed-flex relation to the fixed source base. Replay it with the
existing Rust `Ec` addition/scalar-multiplication implementation and check its
scalar identity modulo `q=ord(G)`. Also check `[q]G=O` and `[q]Q=O`.
Changing one nonzero coefficient of the first relation by `+1` must make its
source-group sum nonidentity; changing one source ordinate by `+1` must fail
the on-curve test. No failure is discarded.

## Exhaustive alias classification

The geometric points are the fixed base's affine points plus infinity; infinity
has no factor-base column. Work over the prime source-group order `q`.

- **Line:** every three-multiset whose source-group sum is infinity. This
  includes tangents, vertical-line negations and repeated points.
- **Conic:** every six-multiset whose source-group sum is infinity. On a smooth
  plane cubic this is the exact divisor-linear-equivalence criterion for a
  conic, allowing multiplicities and reducible conics.
- **Higher cubic:** every nine-multiset whose source-group sum is infinity,
  the corresponding exact degree-three divisor criterion.

Insert affine rows into the existing prime-modulus `RelationSystem`. The conic
reference contains line+conic rows; the higher-cubic reference contains all
line+conic+cubic rows. For each emitted relation, test whether insertion
increases each reference rank. A relation is **non-alias** only when it increases
the full degree-through-three system. Report rank beyond line/conic and beyond
all aliases separately. Bounded zero non-alias yield is negative for this panel,
not an impossibility theorem or evidence that another lift family cannot work.

## Direct enumeration control and cost boundary

The direct alternative exhausts the same line and conic multisets on the same
fixed base. Its charged cost is exactly:

```
one Ec::add call for every point after the first in every enumerated multiset
+ one RelationSystem::insert call for every zero-sum nonzero affine row.
```

The lift's charged cost uses the same deterministic **API-operation** model,
not wall time or field-operation counts:

```
extractor aux_curve_group_ops + extractor rational_cert_checks
+ one relation-LLL call per lift
+ two independent rational replay calls per returned relation
+ all source log-certificate Ec::add calls
+ all source-row Ec::{mul,add,neg} calls
+ one source-rank insertion per returned relation.
```

Alias classification itself is evaluation overhead and is reported separately;
it is not hidden inside either production cost. Consequently a cost result is
only a deterministic model comparison, never a timing claim. For each cell,
report both raw totals and the exact cross-multiplied comparison of
`lift_cost/non_alias_rank` against `direct_cost/direct_rank` (undefined when a
rank is zero).

**Promotion requires, on every held-out cell:** all correctness controls pass;
at least one non-alias source relation; lift total cost strictly below direct
total cost; and lift cost per non-alias relation strictly below direct cost per
independent line/conic relation. Otherwise there is no promotion. A positive
development cell without every held-out condition is exploratory only.

## Predictions and decision rules

Frozen before relation outcomes:

1. At least one development lift will yield an exact relation outside the
   line/conic span.
2. The degree-three span will absorb all emitted relations in this small panel,
   so non-alias rank will be zero; any contrary row must reproduce on held-out
   cells before it is called a construction result.
3. The lift API-operation total will not be below direct line/conic enumeration,
   so no promotion is expected.

A cell is **geometrically positive** only with a fully replayed relation beyond
all degree-through-three aliases. It is **negative** when the complete bounded
panel has no such row, and **inconclusive** if extraction/resource limits leave
the panel incomplete. Neither outcome addresses other lift families or proves
an arbitrary-target algorithm. `[pcc:unverified]`

## Resources and artifacts

One local CPU process, no GPU/cloud. Build and each execution are capped at 10
minutes; no timing ratio is reported. The driver is Rust and calls the existing
Xedni, point-counting, finite-field and modular relation-rank implementations.
Outputs are `results.json`, `results-replay.json`, `REPORT.md`, `diagram.svg` and
`lane9a.pdf` in this lane, plus
`research_notes/prime_field_relation_execution_20261210/lane9a.md`. The second complete run must be byte-identical to the first;
this is repeatability, not independent replication.
