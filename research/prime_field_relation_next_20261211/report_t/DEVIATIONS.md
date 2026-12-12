# Deviations and failed attempts

All entries are `[pcc:unverified]` implementation/proof-development records, not
mathematical lower bounds.

## Rust signed-coefficient defect

The first full `cargo run --offline --release -- inputs.json seed_manifest.json
evidence.json` failed at the frozen signed-pair prefix assertion. At `n=12`, RPT
returned no occurrences while explicit truth returned ten (the first was local
cell `(8,3)`). The cause was a concrete instantiation defect: `semaev_q` used
`inputs.curve.a.unsigned_abs()`, putting `+3` rather than `-3` into `S_3` for
`E40: y^2=x^3-3x+40`. The correction uses `a.rem_euclid(p)`. The regression test
`resultant_covers_a_frozen_later_row_hit` now checks that cell against both the
bivariate evaluation and the independent scalar Euclidean-remainder resultant.
The complete corrected panel and bitwise replay pass. The failed attempt is not
counted as a mathematical negative result.

## Lean zero-polynomial and specialization corrections

The first Lean common-root attempt omitted nonzero-polynomial hypotheses. Lean
correctly left zero-degree resultant goals unresolved; the final declaration
requires `D ≠ 0` and `q ≠ 0`. A later direct gcd certificate mistakenly treated
`D.resultant q` over `K[X]` as though it were itself a polynomial in the tree
variable. The final `gcd_resultant_miss_certificate` instead takes the bivariate
resultant polynomial `R : K[X]` and an explicit `hspecialize` premise connecting
`R.eval x` to the scalar resultant. That premise and the concrete quotient
recurrence remain unproved; no `sorry` or custom axiom is used.

## Scope and resource deviations

No frozen prefix, target, control shape or mutation was removed. No timeout,
OOM, paid cloud run, benchmark, supply census, PR, research-branch push or PCC
claim occurred. The checkpoint Git ref is not research-branch publication. The
Conductor conflict check returned `allow`; two T-173 `coord_start_work`
attachment attempts returned internal 500 errors, so no lease is claimed.
