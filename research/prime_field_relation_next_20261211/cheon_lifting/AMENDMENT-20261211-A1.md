# Pre-outcome amendment A1: retain the degenerate p=31 control

Date: 2026-12-11. Before any relation outcome rows.

The initial protocol required a prime point order of at least 5. The first Rust
unit control found that this rule has no valid generator at p=31. This agrees
with the previously indexed EXP-XEDN-0c0182 warning that the p=31 source group
has order 32 and hence no odd-order point. Dropping or replacing p=31 would
change the frozen corpus.

Amend only the generator floor from 5 to 2. The existing largest-prime-order,
lexicographic generator and `min(6,r-1)` base rules are unchanged. Thus p=31
is retained as an explicit degenerate order-2 cell with a one-point fixed base,
no unordered base pairs and one nonzero target. Its empty pair panel is
vacuous and is not evidence of relation absence. Development/held-out roles,
primes, lift boxes, relation coefficients, cost rules and promotion gates are
unchanged; promotion still depends on the nondegenerate held-out cells.

The initial compile path error, type errors and these unit-selection failures
are implementation/control evidence, not mathematical negative yield. No
relation result existed when this amendment was written.
