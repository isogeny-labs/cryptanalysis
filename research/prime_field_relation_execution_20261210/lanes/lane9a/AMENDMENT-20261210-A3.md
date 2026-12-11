# Amendment A3: required natural-lift, alias and held-out controls

Date: 2026-12-10, after the run-1 selection failure and before any relation
outcome rows or A2 diagnostic execution.

The parent inventory confirmed that the supplied-lift construction alone was not
the full requested discriminator. A3 replaces the pre-relation panel with a
protocol that additionally freezes:

- a fixed source factor base in every cell;
- a seeded natural-lift sampler over subsets of the rank-three global curve's
  public integral points, with all lift indices materialized before evaluation;
- exact source-row and scalar-certificate replay;
- exhaustive line, conic and degree-three-cubic alias spans, including
  multiplicities and the point at infinity;
- a direct mod-`p` line/conic enumeration control with a declared charged-API
  operation boundary and exact cross-multiplied cost comparisons; and
- two development cells on `dev14`, plus two held-out primes crossed with two
  untouched held-out bases (`heldout10` and `heldout12`).

Promotion now requires a nonzero independent non-alias (through degree three)
source relation on every held-out base, all replay controls passing, and both
lift total cost and cost per independent relation strictly below the direct
line/conic enumeration control on each held-out cell. Otherwise no promotion is
made. A bounded zero yield is a negative result for this panel, never a proof of
impossibility.

The initial 1000..5000 single-field selection failure is retained in `run1.log`.
A2's candidate-table diagnostic was superseded before execution by this wider
freeze; no A2 output is claimed. The new development range is 1000..1999 and the
held-out range is 2000..5000, with the first two valid primes selected in each.
Validity uses the exact prime order of reduced point 0 and membership of every
base point in its subgroup; the whole reduced curve need not have prime order.
The curve, 14 public points, exact arithmetic and no-PCC boundary are unchanged.
