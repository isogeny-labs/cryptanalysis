# Frozen predictions — fixed-m tensor successor

All predicted and eventual outcomes are `[pcc:unverified]`.

## P1 — nondegeneracy interfaces

The committed `KaarelsonSemaevTorsionRepairBridge.lean` is expected to compile against fast-ecdlp `d1deb5abe…` with only `propext`, `Classical.choice` and `Quot.sound`. It should discharge the elementary inverse-square fibre and root-counting implication from an explicitly supplied nonzero bounded-degree dilation polynomial to `DilationNondeg`.

It is not expected to construct the required Semaev polynomials or dilation witnesses. General `SemaevNondeg` and general `DilationNondeg` therefore remain open external mathematical inputs even if F1 passes.

Falsifier: a build failure, an extra axiom, or a declaration whose actual type differs from the claimed interface.

## P2 — Weil-dependent factor-base variance

The committed `KaarelsonFactorBaseVarianceBridge.lean` is expected to compile with the same three standard axioms. Its `factorBaseVar_iff_characterVariance` should exactly replace factor-base cardinality deviation by a quadratic-character sum under odd characteristic and nonsingularity; the remaining theorems should expand the second moment and charge diagonal/exceptional/ordinary pairs.

This discharges a real algebraic bridge, not the Weil bound. The ordinary-pair correlation bound and final numerical budget are predicted to remain explicit hypotheses, so unconditional `FactorBaseVar` is not expected.

Falsifier: a build/axiom failure or any need to strengthen the printed theorem to make the equivalence true.

## P3 — Schoof, factorization and sparse linear algebra

The source audit is expected to find no new unconditional Schoof point-counting or priced sparse-Wiedemann theorem in the pinned fixed-m artifact. Native `factor_integer` and exact primality/certificate code provide executable finite correctness controls, not a Lean proof of the paper's factoring complexity. Existing `L114` declarations prove relation-lattice/CRT implications, not the existence, success probability or operation price of a sparse solver.

A complete every-curve expected-cost theorem is therefore not a predicted outcome. Any stronger conclusion requires separately named evidence.

## P4 — reachable BTN regime

No genuinely reachable new public `root_u>0` regime is predicted from the inspected representation: `lambda <= usize::BITS`, while the source schedule divides by `131072`. Changing that schedule or supplying small alternative parameters is not a proof of the source asymptotic regime. The successor therefore chooses the explicitly permitted forced, non-source-admitted native-source cell rather than claiming a new regime.

## P5 — forced native-source cell

The forced root is expected to execute the actual packet/mode/Hermite path with `u=1`, `a=2`, `length=4`, `radix=2`, `array=16`, direct exact children, and no functional leaf/witness shortcut. On the frozen `F_5` order-seven fixture, native source and exact `rho.negation_v2` are expected either both to return the evaluator's scalar `3` with independent verification, or the native arm to retain a explicit resource/integrity failure. No fallback-only rerun is permitted.

The native source arm is expected to cost more native-meter/v1 steps than same-target rho, but the one-cell ratio is exploratory and supports neither a scaling nor a speedup claim. A completed cell would establish only bounded forced-backend correctness and fully itemized abstract-meter accounting on this toy target.

Falsifier for completion: `recursive_calls != contractions`, any functional assignment, a non-Recursive final backend, a certificate/replay mismatch, a rho mismatch, missing meter labels, or unequal deterministic counters on replay.

Native-width is not predicted, substituted or executed.
