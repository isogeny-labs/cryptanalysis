# Cone diagnostic amendment after a failed control

The first cone unit/control runs failed before any performance panel was run. The matched F17 nongraph base had exact final witness parity, but its two UNSAT targets were `(0,6)` and `(0,11)`. The generic trainer rejected every candidate pair and every target-independent `beta` translation as `NonGenericTrainingTarget`. Direct coefficient inspection found the target-dependent coefficient `x_R^2`; at either target it is zero for every translation. This is a genuine generic-trace obstruction for this control, not a false-negative certificate and not a proof that cone replay is impossible elsewhere.

The failure is preserved in the test history and in `cone_failure_counts`. The main matched-control arm now records `no-generic-refutation-trace` and uses exact cold/public fallback with zero missing or unexpected witnesses.

A separate thin two-column membership fixture on the same public F17 curve (`V=[5,6]`, ordinate graph `h=[8,2]` through the actual base ordinates, no complete-split graph claim) was added as a **correctness-only diagnostic**. It supplies natural, non-planted SAT and UNSAT targets with a generic two-point trace. It is excluded from natural-yield, growth, performance and baseline-promotion conclusions. The diagnostic passes only if replay certifies at least one miss, invokes exact fallback on SAT targets, reports zero false negatives, and matches the independent witness reference exactly.

This amendment does not change the main panel's systems, seeds, acceptance criteria or target schedule. It adds a diagnostic after observing the failed control, and does not relabel that failure as a success.
